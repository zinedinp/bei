//! The recipes screen drawn as panel ops, in the order of JEI's
//! `RecipesGui.extractRenderState`: window, header, recipes, sort options,
//! catalysts, tabs.

use pumpkin_mod_client::panel::{ItemOp, Op, TextOp};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::types::{self, Align};

use super::buttons::{Buttons, Context, icon_button, key_usage, left_click};
use super::category_view::{self, Lacking, RecipeView, Tips};
use super::index::RecipeIndex;
use super::layout::{self, LINE, Rect, SIDE_SLOT, SMALL_BUTTON};
use super::order::{self, Missing, Sort};
use super::screen::{Hit, Mode, RecipesScreen};
use crate::categories::{Categories, Category};
use crate::list::Arrow;
use crate::list::button::{ARROW_NEXT, ARROW_PREVIOUS, BOOKMARKS_FIRST, CRAFTABLE_FIRST};
use crate::stacks::{split_id, stack};
use crate::text::Lang;
use crate::ui::{Panel, nav};

/// `GuiColor.PAGE_NAVIGATION_BACKGROUND`.
const NAVIGATION: u32 = 0x3000_0000;
/// `GuiColor.PAGE_NAVIGATION_TEXT` and `RECIPE_CATEGORY_TITLE_TEXT`.
const WHITE: u32 = 0xFFFF_FFFF;

/// What the screen is drawn from besides itself.
pub struct Data<'a> {
    pub index: &'a RecipeIndex,
    pub categories: &'a Categories,
    pub context: Context<'a>,
    pub sort: Sort,
    /// A namespace's mod name, for the tabs' tooltips.
    pub mod_name: &'a dyn Fn(&str) -> Option<String>,
    /// The part held down: its button shows pressed.
    pub held: Option<Hit>,
    /// Advanced tooltips (F3+H): recipe ids show.
    pub advanced: bool,
}

impl Data<'_> {
    /// The shown category.
    #[must_use]
    pub fn category(&self, screen: &RecipesScreen) -> Option<&Category> {
        self.categories.get(screen.view.group().category)
    }

    /// Sorts the shown category's recipes unless they are (`LazyRecipeLayoutList`).
    pub fn sort(&self, screen: &RecipesScreen) {
        if screen.is_sorted() {
            return;
        }
        let group = screen.view.group();
        let makes = self.category(screen).is_some_and(|c| self.context.makes(c));
        let bookmarked = |r: usize| {
            self.index
                .get(r)
                .is_some_and(|r| self.context.bookmarked(r))
        };
        let missing = |r: usize| -> Missing { self.context.missing(self.index.get(r)?) };
        let missing: Option<&dyn Fn(usize) -> Missing> = makes.then_some(&missing);
        screen.set_order(order::sort(&group.recipes, self.sort, bookmarked, missing));
    }

    /// The buttons of the page's recipes, in page order.
    #[must_use]
    pub fn buttons(&self, screen: &RecipesScreen) -> Vec<Buttons> {
        self.sort(screen);
        screen
            .shown()
            .into_iter()
            .filter_map(|(_, r)| self.index.get(r))
            .map(|r| self.context.buttons(r))
            .collect()
    }
}

/// The title as shown and its tooltip (`RecipeCategoryTitle`, with the
/// hint `RecipesGui` adds unless every category shows).
#[must_use]
pub fn title(
    lang: &dyn Lang,
    screen: &RecipesScreen,
    category: &Category,
) -> (String, Vec<String>) {
    let title = lang.tr(&category.title, &[]);
    let mut tooltip = Vec::new();
    if lang.width(&title) > screen.title()[2] {
        tooltip.push(title.clone());
    }
    if screen.view.mode != Mode::All {
        tooltip.push(key_usage(
            lang,
            "bei.tooltip.show_all_recipes",
            &left_click(lang),
        ));
    }
    (title, tooltip)
}

fn text(text: String, [x, y, w, _]: Rect, shadow: bool) -> Op {
    Op::Text(TextOp {
        text,
        x,
        y,
        color: WHITE,
        shadow,
        align: Align::Left,
        max_width: Some(w),
    })
}

fn icon(stack: ItemStack, (x, y): (f32, f32), tooltip: bool) -> Op {
    Op::Item(ItemOp {
        stack,
        x,
        y,
        decorations: false,
        tooltip,
        extra: Vec::new(),
    })
}

/// `MathUtil.centerTextArea`: where `width` wide text sits centred in `area`.
fn centred(lang: &dyn Lang, line: &str, [x, y, w, h]: Rect) -> Rect {
    let width = lang.width(line).min(w);
    [
        x + layout::div(w - width, 2.0),
        y + layout::div(h - LINE, 2.0),
        width,
        LINE,
    ]
}

/// A layout rect as the panel takes it.
const fn area([x, y, w, h]: Rect) -> types::Rect {
    rect(x, y, w, h)
}

/// The darkened bar between two navigation buttons.
fn bar(out: &mut Panel, [back, forward]: [Rect; 2]) {
    let left = back[0] + back[2];
    out.fill(rect(left, back[1], forward[0] - left, back[3]), NAVIGATION);
}

/// Everything on the screen; clicks come as `id`.
pub fn draw(b: &mut Panel, id: u32, lang: &dyn Lang, screen: &RecipesScreen, data: &Data) {
    let Some(category) = data.category(screen) else {
        return;
    };
    b.sprite("bei:gui_background_v2", area(screen.rect));
    header(b, id, lang, screen, category, data.held);
    let recipe = screen.recipe_box();
    let (bw, bh) = recipe.bordered();
    let buttons = data.buttons(screen);
    for ((i, r), buttons) in screen.shown().into_iter().zip(&buttons) {
        let Some(found) = data.index.get(r) else {
            continue;
        };
        let (ox, oy) = screen.recipe_at(i);
        let border = layout::RECIPE_BORDER;
        b.sprite(
            "bei:single_recipe_background_v2",
            rect(ox - border, oy - border, bw, bh),
        );
        let plus = b.part(id);
        let view = RecipeView {
            category,
            recipe: found,
            index: data.index,
            at: (ox, oy),
            tips: Tips {
                mod_name: Some(data.mod_name),
                advanced: data.advanced,
            },
        };
        let lacking = Lacking {
            inputs: &buttons.missing,
            plus,
        };
        category_view::draw(b, id, lang, &view, Some(lacking));
        let held = match data.held {
            Some(Hit::Button { recipe, kind }) if recipe == i => Some(kind),
            _ => None,
        };
        buttons.draw(b, (id, plus), lang, (recipe, (ox, oy)), held);
    }
    options(b, id, lang, screen, (data.sort, data.held));
    catalysts(b, id, screen, category);
    tabs(b, id, lang, screen, data);
}

/// The category and page bars with their arrows (`RecipesGui.updateNavigation`).
fn header(
    b: &mut Panel,
    id: u32,
    lang: &dyn Lang,
    screen: &RecipesScreen,
    category: &Category,
    held: Option<Hit>,
) {
    let [category_back, category_forward, page_back, page_forward] = screen.arrows();
    bar(b, [category_back, category_forward]);
    bar(b, [page_back, page_forward]);
    let (title, tooltip) = title(lang, screen, category);
    let at = screen.title_text(lang.width(&title));
    b.op(text(title, at, true));
    if !tooltip.is_empty() {
        b.tooltip(area(at), tooltip);
        let part = b.part(id);
        // Only its tooltip: the keys pass it by.
        b.region(part, area(at), true).nav_skip();
    }
    let page = format!("{}/{}", screen.page() + 1, screen.pages());
    let pages = [
        page_back[0],
        page_back[1],
        page_forward[0] + page_forward[2] - page_back[0],
        SMALL_BUTTON,
    ];
    b.op(text(page.clone(), centred(lang, &page, pages), true));
    let categories = screen.has_categories();
    let pages = screen.has_pages();
    for (at, icon, active, (arrow, category)) in [
        (
            category_forward,
            ARROW_NEXT,
            categories,
            (Arrow::Forward, true),
        ),
        (
            category_back,
            ARROW_PREVIOUS,
            categories,
            (Arrow::Back, true),
        ),
        (page_forward, ARROW_NEXT, pages, (Arrow::Forward, false)),
        (page_back, ARROW_PREVIOUS, pages, (Arrow::Back, false)),
    ] {
        let pressed = active && held == Some(Hit::Arrow { arrow, category });
        let part = b.part(id);
        icon_button(b, part, at, icon, active, pressed);
        b.nav(nav::ARROWS);
    }
}

/// `RecipeOptionButtons`: a tab left of the window's bottom with the sort toggles.
fn options(
    b: &mut Panel,
    id: u32,
    lang: &dyn Lang,
    screen: &RecipesScreen,
    (sort, held): (Sort, Option<Hit>),
) {
    b.sprite("bei:recipe_options_tab_v2", area(screen.options()));
    for (i, (icon, key)) in [
        (BOOKMARKS_FIRST, "bei.tooltip.recipe.sort.bookmarks.first"),
        (CRAFTABLE_FIRST, "bei.tooltip.recipe.sort.craftable.first"),
    ]
    .into_iter()
    .enumerate()
    {
        let at = layout::option(screen.options(), i);
        let on = sort.get(i);
        let part = b.part(id);
        icon_button(b, part, at, icon, true, on || held == Some(Hit::Sort(i)));
        b.nav(nav::OPTIONS);
        let state = if on { "enabled" } else { "disabled" };
        b.tooltip(area(at), vec![lang.tr(&format!("{key}.{state}"), &[])]);
    }
}

/// `CraftingStations`: the catalysts in a tab left of the window's top.
fn catalysts(b: &mut Panel, id: u32, screen: &RecipesScreen, category: &Category) {
    let Some((tab, per_column)) = screen.catalysts(category.catalysts.len()) else {
        return;
    };
    b.sprite("bei:catalyst_tab_v2", area(tab));
    for (i, catalyst) in category.catalysts.iter().enumerate() {
        let (sx, sy) = layout::catalyst(tab, per_column, i);
        b.sprite(
            "bei:recipe_catalyst_slot_background_v2",
            rect(sx - 1.0, sy - 1.0, SIDE_SLOT + 2.0, SIDE_SLOT + 2.0),
        );
        let part = b.part(id);
        let slot = [sx, sy, SIDE_SLOT, SIDE_SLOT];
        b.highlight(Some(part), slot, false);
        b.op(icon(stack(catalyst, 1), (sx, sy), true));
        b.highlight(Some(part), slot, true);
        b.region(part, area(slot), true);
        b.nav(nav::CATALYSTS);
    }
}

/// `RecipeGuiTabs`: a tab per category above the window, paged when they don't fit.
fn tabs(b: &mut Panel, id: u32, lang: &dyn Lang, screen: &RecipesScreen, data: &Data) {
    for group in screen.tabs_shown() {
        let (Some(tab), Some(category)) = (
            screen.tab_rect(group),
            data.categories.get(screen.view.groups[group].category),
        ) else {
            continue;
        };
        let sprite = if group == screen.view.category {
            "bei:tab_selected"
        } else {
            "bei:tab_unselected"
        };
        b.sprite(sprite, area(tab));
        let inset = (layout::TAB - SIDE_SLOT) / 2.0;
        b.op(icon(
            stack(&category.icon, 1),
            (tab[0] + inset, tab[1] + inset),
            false,
        ));
        let mut tooltip = vec![lang.tr(&category.title, &[])];
        // JEI names the mod of the recipe type.
        let kind = category.recipe_types.first().unwrap_or(&category.id);
        let (namespace, _) = split_id(kind);
        tooltip.extend((data.mod_name)(namespace).map(|m| format!("§9§o{m}")));
        b.tooltip(area(tab), tooltip);
        let part = b.part(id);
        b.region(part, area(tab), true);
        b.nav(nav::TABS);
    }
    if screen.tabs.pages <= 1 {
        return;
    }
    let [back, forward] = screen.tabs.arrows();
    bar(b, [back, forward]);
    let page = format!("{}/{}", screen.tab_page + 1, screen.tabs.pages);
    let at = centred(lang, &page, screen.tabs.navigation);
    if at[2] <= screen.tabs.navigation[2] - back[2] - forward[2] {
        b.op(text(page, at, false));
    }
    for (at, icon, arrow) in [
        (forward, ARROW_NEXT, Arrow::Forward),
        (back, ARROW_PREVIOUS, Arrow::Back),
    ] {
        let part = b.part(id);
        icon_button(
            b,
            part,
            at,
            icon,
            true,
            data.held == Some(Hit::TabArrow(arrow)),
        );
        b.nav(nav::TABS);
    }
}
