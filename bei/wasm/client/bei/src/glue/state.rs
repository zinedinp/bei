//! The panels' state, kept across menus: settings, the catalog and its
//! search, the grids, bookmarks, hidden items and the recipe data.

use std::path::Path;

use pumpkin_mod_client::catalog::Entry;
use pumpkin_mod_client::events::{Modifiers, MouseButton};
use pumpkin_mod_client::menu::MenuInfo;
use pumpkin_mod_client::stack::ItemStack;

use crate::bookmarks::Bookmarks;
use crate::categories::Categories;
use crate::edit_mode::Hidden;
use crate::layouts::{CraftingLayout, Layouts};
use crate::list::toggles::Toggles;
use crate::list::{Area, Arrow, ItemGrid, Side, layout};
use crate::recipes::index::RecipeIndex;
use crate::recipes::order::Sort;
use crate::recipes::screen::RecipesScreen;
use crate::search::Query;
use crate::search::history::History;
use crate::settings::{CheatMode, SearchModes, Settings};

/// Search text when nothing matches (`SEARCH_FIELD_ERROR_TEXT`).
pub const NOTHING_FOUND: u32 = 0xFFFF_0000;
/// `SEARCH_FIELD_TEXT`.
pub const FOUND: u32 = 0xFFFF_FFFF;

/// What the list was filtered for: query, modes, hidden revision, edit mode, catalog revision.
type FoundFor = (String, SearchModes, u64, bool, u64);

/// What a mouse press started; it acts on release over the same thing
/// (JEI's `InputAction.within`, `IconButton.ButtonPress`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    /// A page button of the list or, with `marks`, of the bookmarks.
    Arrow {
        marks: bool,
        arrow: Arrow,
    },
    /// A list stack.
    Stack {
        index: usize,
        button: MouseButton,
        modifiers: Modifiers,
    },
    /// A bookmark, pressed at `at`: a drag moves it, a click acts as on the list.
    Bookmark {
        index: usize,
        at: (f32, f32),
        button: MouseButton,
        modifiers: Modifiers,
    },
    Config {
        button: MouseButton,
        modifiers: Modifiers,
    },
    BookmarkButton,
}

pub struct Bei {
    pub settings: Settings,
    /// The session's switches; `BOOKMARKS` turns on whenever there are any.
    pub toggles: Toggles,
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
    /// The recipe screen's sort options, for the session.
    pub recipe_sort: Sort,
    pub menu: Option<MenuInfo>,
    /// The open menu's crafting layout.
    pub layout: Option<CraftingLayout>,
    pub search_rect: Area,
    pub config_rect: Area,
    pub marks_button: Area,
    pub press: Option<Press>,
}

impl Bei {
    /// Bookmarks and hidden items live in `dir`.
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        let marks = Bookmarks::load(dir.join("bookmarks.json"));
        Self {
            settings: Settings::default(),
            toggles: if marks.stacks.is_empty() {
                Toggles::NONE
            } else {
                Toggles::BOOKMARKS
            },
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
            marks,
            hidden: Hidden::load(dir.join("hidden.json")),
            index: RecipeIndex::default(),
            categories: Categories::default(),
            layouts: Layouts::default(),
            screen: None,
            recipe_sort: Sort::default(),
            menu: None,
            layout: None,
            search_rect: Area::EMPTY,
            config_rect: Area::EMPTY,
            marks_button: Area::EMPTY,
            press: None,
        }
    }

    pub fn set_entries(&mut self, entries: Vec<Entry>) {
        self.entries = entries;
        self.entries_revision += 1;
    }

    /// New settings; the session toggles follow options that changed.
    pub fn set_settings(&mut self, settings: Settings) {
        let before = std::mem::replace(&mut self.settings, settings);
        let now = &self.settings;
        if before.cheat != now.cheat {
            self.toggles
                .set(Toggles::CHEATING, now.cheat == CheatMode::Give);
        }
        let started = |flag| before.start.contains(flag) != now.start.contains(flag);
        if started(Toggles::EDIT_MODE) {
            self.hidden.editing = now.start.contains(Toggles::EDIT_MODE);
        }
        if started(Toggles::HIDE_UNTIL_SEARCH) {
            let on = now.start.contains(Toggles::HIDE_UNTIL_SEARCH);
            self.toggles.set(Toggles::HIDE_UNTIL_SEARCH, on);
        }
        if !self.settings.enabled {
            self.screen = None;
        }
        self.place();
    }

    #[must_use]
    pub const fn on(&self, flag: Toggles) -> bool {
        self.toggles.contains(flag)
    }

    /// The overlay shows beside a menu (JEI's `isOverlayEnabled` with a valid screen).
    #[must_use]
    pub const fn shown(&self) -> bool {
        self.settings.enabled && !self.on(Toggles::OVERLAY_HIDDEN) && self.menu.is_some()
    }

    /// `isSearchDisplayed`.
    #[must_use]
    pub fn search_shown(&self) -> bool {
        self.shown() && self.screen.is_none() && self.list.has_room()
    }

    /// The list waits for a search (`isListHiddenWhenNotSearching`).
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.on(Toggles::HIDE_UNTIL_SEARCH) && self.query.trim().is_empty()
    }

    /// `isListDisplayed`.
    #[must_use]
    pub fn list_shown(&self) -> bool {
        self.search_shown() && !self.waiting() && !self.found.is_empty()
    }

    /// `BookmarkOverlay.isListDisplayed`.
    #[must_use]
    pub fn marks_displayed(&self) -> bool {
        self.shown()
            && self.screen.is_none()
            && self.settings.bookmarks
            && self.on(Toggles::BOOKMARKS)
            && self.marks_grid.has_room()
            && !self.marks.stacks.is_empty()
    }

    /// The GUI's size.
    #[must_use]
    pub fn screen_size(&self) -> (f32, f32) {
        self.menu
            .as_ref()
            .map_or((0.0, 0.0), |m| (m.screen.width, m.screen.height))
    }

    /// Lays the overlay out beside the open menu (`updateBounds`), keeping
    /// the first shown stack on the page.
    pub fn place(&mut self) {
        let Some(menu) = &self.menu else {
            return;
        };
        let (right, left) = (Area::of(&menu.right), Area::of(&menu.left));
        let size = (menu.screen.width, menu.screen.height);
        let anchor = self.list.first();
        self.list.place(
            layout::grid_space(right),
            self.settings.columns,
            Side::Right,
            self.found.len(),
        );
        self.list.show_index(anchor, self.found.len());
        let list = self.list.has_room().then(|| self.list.background());
        (self.search_rect, self.config_rect) = layout::search_and_config(right, list);
        self.marks_grid.place(
            layout::grid_space(left),
            self.settings.columns,
            Side::Left,
            self.marks.stacks.len(),
        );
        let marks = self
            .marks_grid
            .has_room()
            .then(|| self.marks_grid.background());
        self.marks_button = layout::bookmark_button(left, marks);
        if let Some(screen) = &mut self.screen {
            screen.layout(size);
        }
    }

    /// After the bookmarks changed: they show when there are any (JEI's listener).
    pub fn marks_changed(&mut self) {
        self.toggles
            .set(Toggles::BOOKMARKS, !self.marks.stacks.is_empty());
        self.marks_grid.fit(self.marks.stacks.len());
    }

    /// Filters the list again when the query, settings, hidden items or
    /// catalog changed, keeping the first shown stack on the page if it stays.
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
        let anchor = self.found.get(self.list.first()).copied();
        let query = Query::parse(&self.query, self.settings.search);
        let hidden = &self.hidden;
        self.found = query.filter(&self.entries, |e| hidden.editing || !hidden.hides(&e.stack));
        self.found_for = Some(key);
        let count = self.found.len();
        self.list.fit(count);
        match anchor.and_then(|a| self.found.iter().position(|&e| e == a)) {
            Some(i) => self.list.show_index(i, count),
            None => self.list.page = 0,
        }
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

    /// The catalog entry of `stack`'s item.
    #[must_use]
    pub fn entry_of(&self, stack: &ItemStack) -> Option<&Entry> {
        self.entries.iter().find(|e| e.stack.id == stack.id)
    }

    /// The shown name of the mod `stack` comes from.
    #[must_use]
    pub fn mod_name(&self, stack: &ItemStack) -> Option<&str> {
        self.entry_of(stack).map(|e| e.mod_name.as_str())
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
        let mut stacks = Vec::new();
        if self.list_shown() {
            stacks =
                crate::list::page_stacks(&self.list, self.found.len(), |i| self.listed(i).cloned());
        }
        if self.marks_displayed() {
            stacks.extend(crate::list::page_stacks(
                &self.marks_grid,
                self.marks.stacks.len(),
                |i| self.marks.stacks.get(i).cloned(),
            ));
        }
        stacks
    }
}
