//! The panels' state, kept across menus: settings, the catalog and its
//! search, the grids, bookmarks, hidden items and the recipe data.

use std::path::Path;

use pumpkin_mod_client::catalog::Entry;
use pumpkin_mod_client::menu::MenuInfo;
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::types::Rect;

use crate::bookmarks::Bookmarks;
use crate::categories::Categories;
use crate::edit_mode::Hidden;
use crate::layouts::{CraftingLayout, Layouts};
use crate::list::ItemGrid;
use crate::recipes::index::RecipeIndex;
use crate::recipes::screen::RecipesScreen;
use crate::search::Query;
use crate::search::history::History;
use crate::settings::{SearchModes, Settings};

/// Space between the menu and the panels, and to the screen's edge.
const MARGIN: f32 = 4.0;
/// The edit mode's toggle, left of the search field.
pub const EDIT_BUTTON: f32 = 14.0;
pub const SEARCH_HEIGHT: f32 = 14.0;
/// Search text when nothing matches (JEI's red).
pub const NOTHING_FOUND: u32 = 0xFFFF_5555;
pub const FOUND: u32 = 0xFFFF_FFFF;

/// What the list was filtered for: query, modes, hidden revision, edit mode, catalog revision.
type FoundFor = (String, SearchModes, u64, bool, u64);

pub struct Bei {
    pub settings: Settings,
    /// Control+O hides everything.
    pub hidden_by_key: bool,
    pub entries: Vec<Entry>,
    entries_revision: u64,
    /// The list: indices into `entries`.
    pub found: Vec<usize>,
    found_for: Option<FoundFor>,
    pub query: String,
    pub history: History,
    /// The text Alt+Up/Down put in, so its change event doesn't reset the history.
    pub recalled: Option<String>,
    /// The search field, once the host made it.
    pub field: Option<u32>,
    /// The search text colour last set.
    pub search_color: u32,
    pub list: ItemGrid,
    pub marks_grid: ItemGrid,
    pub marks: Bookmarks,
    pub hidden: Hidden,
    pub index: RecipeIndex,
    pub categories: Categories,
    pub layouts: Layouts,
    pub screen: Option<RecipesScreen>,
    pub menu: Option<MenuInfo>,
    /// The open menu's crafting layout.
    pub layout: Option<CraftingLayout>,
    pub search_rect: [f32; 4],
    pub edit_rect: [f32; 4],
    /// The bookmark pressed and where: a drag moves it, a click shows it.
    pub dragging: Option<(usize, (f32, f32))>,
}

fn rect4(r: &Rect) -> [f32; 4] {
    [r.x, r.y, r.width, r.height]
}

impl Bei {
    /// Bookmarks and hidden items live in `dir`.
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        Self {
            settings: Settings::default(),
            hidden_by_key: false,
            entries: Vec::new(),
            entries_revision: 0,
            found: Vec::new(),
            found_for: None,
            query: String::new(),
            history: History::default(),
            recalled: None,
            field: None,
            search_color: FOUND,
            list: ItemGrid::default(),
            marks_grid: ItemGrid::default(),
            marks: Bookmarks::load(dir.join("bookmarks.json")),
            hidden: Hidden::load(dir.join("hidden.json")),
            index: RecipeIndex::default(),
            categories: Categories::default(),
            layouts: Layouts::default(),
            screen: None,
            menu: None,
            layout: None,
            search_rect: [0.0; 4],
            edit_rect: [0.0; 4],
            dragging: None,
        }
    }

    pub fn set_entries(&mut self, entries: Vec<Entry>) {
        self.entries = entries;
        self.entries_revision += 1;
    }

    pub fn set_settings(&mut self, settings: Settings) {
        self.settings = settings;
        if !self.settings.enabled {
            self.screen = None;
        }
        self.place();
    }

    /// The list and its panels show.
    #[must_use]
    pub const fn shown(&self) -> bool {
        self.settings.enabled && !self.hidden_by_key && self.menu.is_some()
    }

    /// The GUI's size.
    #[must_use]
    pub fn screen_size(&self) -> (f32, f32) {
        self.menu
            .as_ref()
            .map_or((0.0, 0.0), |m| (m.screen.width, m.screen.height))
    }

    /// Lays the panels out beside the open menu.
    pub fn place(&mut self) {
        let Some(menu) = &self.menu else {
            return;
        };
        let inset = |r: &Rect| {
            let [x, y, w, h] = rect4(r);
            [x + MARGIN, y + MARGIN, w - 2.0 * MARGIN, h - 2.0 * MARGIN]
        };
        self.list.place(inset(&menu.right), self.settings.columns);
        self.marks_grid
            .place(inset(&menu.left), self.settings.columns);
        // The search field under the menu, as wide as it (JEI's default).
        let [left, top, width, height] = rect4(&menu.rect);
        let field = width.min(176.0);
        let x = (left + width / 2.0 - field / 2.0).floor() + EDIT_BUTTON / 2.0;
        let y = (top + height + 4.0).min(menu.screen.height - SEARCH_HEIGHT - 2.0);
        self.search_rect = [x, y, field - EDIT_BUTTON, SEARCH_HEIGHT];
        self.edit_rect = [x - EDIT_BUTTON - 1.0, y, EDIT_BUTTON, SEARCH_HEIGHT];
        let size = (menu.screen.width, menu.screen.height);
        if let Some(screen) = &mut self.screen {
            screen.layout(size);
        }
        self.list.clamp(self.found.len());
        self.marks_grid.clamp(self.marks.stacks.len());
    }

    /// Filters the list again when the query, settings, hidden items or catalog changed.
    pub fn filter(&mut self) {
        let key = (
            self.query.clone(),
            self.settings.search,
            self.hidden.revision,
            self.hidden.editing,
            self.entries_revision,
        );
        if self.found_for.as_ref() == Some(&key) {
            return;
        }
        let query = Query::parse(&self.query, self.settings.search);
        let hidden = &self.hidden;
        self.found = query.filter(&self.entries, |e| hidden.editing || !hidden.hides(&e.stack));
        self.found_for = Some(key);
        self.list.clamp(self.found.len());
    }

    /// The colour the search text should have now; `Some` when it changes.
    pub fn search_color_change(&mut self) -> Option<u32> {
        let color = if self.found.is_empty() {
            NOTHING_FOUND
        } else {
            FOUND
        };
        (color != self.search_color).then(|| {
            self.search_color = color;
            color
        })
    }

    /// The stack of list entry `i`.
    #[must_use]
    pub fn listed(&self, i: usize) -> Option<&ItemStack> {
        self.listed_entry(i).map(|e| &e.stack)
    }

    /// The catalog entry of list entry `i`.
    #[must_use]
    pub fn listed_entry(&self, i: usize) -> Option<&Entry> {
        self.found.get(i).and_then(|&e| self.entries.get(e))
    }

    /// The shown name of the mod `stack` comes from.
    #[must_use]
    pub fn mod_name(&self, stack: &ItemStack) -> Option<&str> {
        self.entries
            .iter()
            .find(|e| e.stack.id == stack.id)
            .map(|e| e.mod_name.as_str())
    }

    /// What the player has for recipes: `main` and the open menu's input slots of `slots`.
    #[must_use]
    pub fn stock(&self, mut main: Vec<ItemStack>, slots: &[ItemStack]) -> Vec<ItemStack> {
        if let Some(layout) = &self.layout {
            let inputs = layout.inputs.iter().filter_map(|&i| {
                let i = usize::try_from(i).ok()?;
                slots.get(i).cloned()
            });
            main.extend(inputs);
        }
        main
    }

    /// The stacks on the shown pages, for warming their icons.
    #[must_use]
    pub fn page_stacks(&self) -> Vec<ItemStack> {
        if let Some(screen) = &self.screen {
            return screen
                .shown()
                .into_iter()
                .filter_map(|(_, r)| self.index.get(r))
                .flat_map(|r| r.inputs.iter().chain(&r.outputs))
                .flat_map(|s| s.stacks.iter().cloned())
                .collect();
        }
        if !self.shown() {
            return Vec::new();
        }
        let mut stacks =
            crate::list::page_stacks(&self.list, self.found.len(), |i| self.listed(i).cloned());
        if self.settings.bookmarks {
            stacks.extend(crate::list::page_stacks(
                &self.marks_grid,
                self.marks.stacks.len(),
                |i| self.marks.stacks.get(i).cloned(),
            ));
        }
        stacks
    }
}
