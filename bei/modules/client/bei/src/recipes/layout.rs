//! Where JEI's `RecipesGui` puts things with its default config (paged,
//! 198 wide, at most 350 high, at most two columns): the window, its
//! header, the recipe grid, the tabs, the catalysts and the sort options.

/// `[x, y, width, height]` in GUI pixels.
pub type Rect = [f32; 4];

/// `RecipesGui.borderPadding`.
pub const BORDER: f32 = 6.0;
/// `RecipesGui.navBarPadding`.
pub const NAV_PADDING: f32 = 2.0;
/// `RecipesGui.titleInnerPadding`.
const TITLE_PADDING: f32 = 14.0;
/// `RecipesGui.smallButtonWidth` and `smallButtonHeight`.
pub const SMALL_BUTTON: f32 = 13.0;
/// The font's line height.
pub const LINE: f32 = 9.0;
/// `IClientConfig.minRecipeGuiWidth`, also the default `recipeGuiWidth`.
pub const WIDTH: f32 = 198.0;
/// `IClientConfig.minRecipeGuiHeight`.
pub const MIN_HEIGHT: f32 = 175.0;
/// `IClientConfig.defaultRecipeGuiHeight`.
pub const MAX_HEIGHT: f32 = 350.0;
/// The default `maxRecipeGuiColumns`.
pub const MAX_COLUMNS: usize = 2;
/// `RecipeGuiTab.TAB_WIDTH` and `TAB_HEIGHT`.
pub const TAB: f32 = 24.0;
/// `RecipeLayoutBackground.Style.bordered`.
pub const RECIPE_BORDER: f32 = 4.0;
/// `RecipeLayout.RECIPE_BUTTON_SIZE`.
pub const RECIPE_BUTTON: f32 = 13.0;
/// `RecipeLayout.RECIPE_BUTTON_SPACING`.
const RECIPE_BUTTON_SPACING: f32 = 2.0;
/// `RecipeGuiGrid.MIN_RECIPE_PADDING`.
const RECIPE_PADDING: f32 = 4.0;
/// `RecipeGuiTabs.NAVIGATION_HEIGHT`.
const TAB_NAVIGATION: f32 = 20.0;
/// `CraftingStations` and `RecipeOptionButtons`: border, slot border, overlap.
const SIDE_BORDER: f32 = 5.0;
const SIDE_SLOT_BORDER: f32 = 1.0;
const SIDE_OVERLAP: f32 = 6.0;
/// The size of a catalyst or sort option.
pub const SIDE_SLOT: f32 = 16.0;
/// `RecipeOptionButtons`: bookmarks first, craftable first.
pub const OPTIONS: usize = 2;

/// Java's `int / int`: rounds toward zero.
#[must_use]
pub fn div(a: f32, b: f32) -> f32 {
    (a / b).trunc()
}

#[must_use]
pub fn contains([x, y, w, h]: Rect, (mx, my): (f32, f32)) -> bool {
    mx >= x && mx < x + w && my >= y && my < y + h
}

/// `RecipeGuiSizing.calculateInitialSize` and `RecipesGui.updateSize`: the
/// ideal area on a `screen` sized GUI.
#[must_use]
pub fn ideal_area((sw, sh): (f32, f32)) -> Rect {
    let (sw, sh) = (sw.floor(), sh.floor());
    let height = (sh - 58.0).max(MIN_HEIGHT);
    let extra = (height - MAX_HEIGHT).max(0.0);
    [
        div(sw - WIDTH, 2.0),
        TAB + 21.0 + div(extra, 2.0),
        WIDTH,
        height.min(MAX_HEIGHT),
    ]
}

/// `RecipesGui.updateNavigation`: the category arrows, then the page arrows, back first.
#[must_use]
pub fn arrows([x, y, w, _]: Rect) -> [Rect; 4] {
    let left = x + BORDER;
    let right = x + w - BORDER - SMALL_BUTTON;
    let category = y + LINE + BORDER - SMALL_BUTTON + NAV_PADDING;
    let page = category + SMALL_BUTTON + NAV_PADDING;
    let button = |x, y| [x, y, SMALL_BUTTON, SMALL_BUTTON];
    [
        button(left, category),
        button(right, category),
        button(left, page),
        button(right, page),
    ]
}

/// `RecipesGui.headerHeight` in paged mode.
#[must_use]
pub fn header(ideal: Rect) -> f32 {
    let [.., page_back, _] = arrows(ideal);
    page_back[1] + SMALL_BUTTON - ideal[1]
}

/// The space between two arrows of a row (`MathUtil.union(...).crop...`):
/// with `padding`, the title's area.
#[must_use]
pub fn between([back, forward]: [Rect; 2], padding: f32) -> Rect {
    let left = back[0] + back[2] + padding;
    [left, back[1], forward[0] - padding - left, back[3]]
}

/// The category title's area (`RecipesGui.updateLayout`).
#[must_use]
pub fn title_area(ideal: Rect) -> Rect {
    let [back, forward, ..] = arrows(ideal);
    between([back, forward], TITLE_PADDING)
}

/// `RecipesGui.getRecipeLayoutsArea`.
#[must_use]
pub fn layouts_area([x, y, w, h]: Rect, header: f32) -> Rect {
    [
        x + BORDER,
        y + header + NAV_PADDING,
        w - 2.0 * BORDER,
        h - (header + BORDER + NAV_PADDING),
    ]
}

/// `RecipesGui.calculateAreaToFitLayouts`: `ideal`, widened and centred for recipes `recipe_width` wide.
#[must_use]
pub fn fit_area(ideal: Rect, screen_width: f32, recipe_width: f32) -> Rect {
    let width = (ideal[2] - 2.0 * BORDER).max(recipe_width) + 2.0 * BORDER;
    [
        div(screen_width.floor() - width, 2.0),
        ideal[1],
        width,
        ideal[3],
    ]
}

/// A category's recipe as `RecipeLayoutWithButtons` frames it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecipeBox {
    pub width: f32,
    pub height: f32,
}

impl RecipeBox {
    /// `RecipeLayout.getRectWithBorder`'s size.
    #[must_use]
    pub fn bordered(self) -> (f32, f32) {
        (
            self.width + 2.0 * RECIPE_BORDER,
            self.height + 2.0 * RECIPE_BORDER,
        )
    }

    /// `RecipeLayout.getSideButtonArea`: visible button `i`, from the recipe's corner.
    #[must_use]
    pub fn button(self, i: usize) -> Rect {
        let step = RECIPE_BUTTON + RECIPE_BUTTON_SPACING;
        let x = self.width + RECIPE_BORDER + RECIPE_BUTTON_SPACING;
        let y = self.height + RECIPE_BORDER - RECIPE_BUTTON;
        if i == 0 {
            return [x, y, RECIPE_BUTTON, RECIPE_BUTTON];
        }
        let rows = crate::units::count(div(self.bordered().1 + RECIPE_BUTTON_SPACING, step)).max(1);
        let (column, row) = (i / rows, i % rows);
        [
            x + crate::units::px(column) * step,
            y - crate::units::px(row) * step,
            RECIPE_BUTTON,
            RECIPE_BUTTON,
        ]
    }

    /// `RecipeLayoutWithButtons.totalWidth` with `buttons` visible.
    #[must_use]
    pub fn total_width(self, buttons: usize) -> f32 {
        let right = (0..buttons)
            .map(|i| {
                let [x, _, w, _] = self.button(i);
                x + w
            })
            .fold(self.width + RECIPE_BORDER, f32::max);
        RECIPE_BORDER + right
    }
}

/// `RecipeGuiGrid`: rows and columns of a page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    pub rows: usize,
    pub columns: usize,
}

impl Grid {
    /// `RecipeGuiGrid.calculate` for recipes `(width with buttons, bordered height)` in `(w, h)`.
    #[must_use]
    pub fn calculate((w, h): (f32, f32), (rw, rh): (f32, f32)) -> Self {
        let rows = crate::units::count(div(h + RECIPE_PADDING, rh + RECIPE_PADDING)).max(1);
        let columns =
            crate::units::count(div(w + RECIPE_PADDING, rw + RECIPE_PADDING)).clamp(1, MAX_COLUMNS);
        Self { rows, columns }
    }

    #[must_use]
    pub const fn per_page(self) -> usize {
        self.rows * self.columns
    }

    /// `RecipeGuiGrid.getRecipeArea`: the top-left of recipe `i`'s bordered rect in `area`.
    #[must_use]
    pub fn recipe_at(
        self,
        i: usize,
        area: Rect,
        recipe: RecipeBox,
        total_width: f32,
    ) -> (f32, f32) {
        let [ax, ay, aw, ah] = area;
        let (bw, bh) = recipe.bordered();
        let columns = crate::units::px(self.columns.max(1));
        let rows = crate::units::px(self.rows.max(1));
        let column_width = div(aw - (columns - 1.0) * RECIPE_PADDING, columns);
        let column = crate::units::px(i % self.columns.max(1));
        let row = crate::units::px(i / self.columns.max(1));
        let column_x = ax + column * (column_width + RECIPE_PADDING);
        let button_space = total_width - bw;
        let x = if column_width > bw + 2.0 * button_space {
            column_x + div(column_width - bw, 2.0)
        } else {
            column_x + div(column_width - total_width, 2.0)
        };
        let spacing = div(ah.max(bh) - rows * bh, rows + 1.0);
        (x, ay + spacing + row * (bh + spacing))
    }
}

/// `RecipeGuiTabs.initLayout`: the row of tabs over `ideal`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tabs {
    /// The first tab's corner.
    pub x: f32,
    pub y: f32,
    pub per_page: usize,
    pub pages: usize,
    /// The page arrows' row above the tabs (`PageNavigation`), shown with more than one page.
    pub navigation: Rect,
}

impl Tabs {
    #[must_use]
    pub fn new(ideal: Rect, count: usize) -> Self {
        const OVERLAP: f32 = 3.0;
        const INSET: f32 = 2.0;
        let [x, y, w, _] = ideal;
        let (x, y, w) = (x + INSET, y - (TAB - OVERLAP), w - 2.0 * INSET);
        let per_page = crate::units::count(div(w, TAB)).min(count).max(1);
        Self {
            x,
            y,
            per_page,
            pages: count.div_ceil(per_page).max(1),
            navigation: [x, y - (2.0 + TAB_NAVIGATION), w, TAB_NAVIGATION],
        }
    }

    /// The `i`th tab of the page.
    #[must_use]
    pub fn tab(&self, i: usize) -> Rect {
        [self.x + crate::units::px(i) * TAB, self.y, TAB, TAB]
    }

    /// `PageNavigation.updateBounds`: the back and forward buttons.
    #[must_use]
    pub fn arrows(&self) -> [Rect; 2] {
        let [x, y, w, h] = self.navigation;
        let size = h.min(div(w, 2.0));
        [[x, y, size, size], [x + w - size, y, size, size]]
    }
}

/// `CraftingStations.calculateLayout`: the catalysts' tab left of `area`
/// and how many fit in a column; `None` without catalysts.
#[must_use]
pub fn catalysts(count: usize, area: Rect) -> Option<(Rect, usize)> {
    if count == 0 {
        return None;
    }
    let [x, y, _, h] = area;
    let border = 2.0 * SIDE_BORDER + 2.0 * SIDE_SLOT_BORDER;
    let available = h - options(area)[3] - 8.0;
    let per_column = crate::units::count(div(available - border, SIDE_SLOT)).max(1);
    let columns = count.div_ceil(per_column);
    let per_column = count.div_ceil(columns);
    let width = border + crate::units::px(columns) * SIDE_SLOT;
    let height = border + crate::units::px(per_column) * SIDE_SLOT;
    Some(([x - width + SIDE_OVERLAP, y, width, height], per_column))
}

/// The `i`th catalyst's item in the tab `rect` with `per_column` rows (`CraftingStations.setPosition`).
#[must_use]
pub fn catalyst(rect: Rect, per_column: usize, i: usize) -> (f32, f32) {
    let per_column = per_column.max(1);
    let (column, row) = (i / per_column, i % per_column);
    (
        rect[0] + SIDE_BORDER + crate::units::px(column) * SIDE_SLOT + SIDE_SLOT_BORDER,
        rect[1] + SIDE_BORDER + crate::units::px(row) * SIDE_SLOT + SIDE_SLOT_BORDER,
    )
}

/// `RecipeOptionButtons.updateLayout`: the sort options' tab at the bottom left of `area`.
#[must_use]
pub fn options([x, y, _, h]: Rect) -> Rect {
    let border = 2.0 * SIDE_BORDER + 2.0 * SIDE_SLOT_BORDER;
    let (width, height) = (
        border + SIDE_SLOT,
        border + crate::units::px(OPTIONS) * SIDE_SLOT,
    );
    [x - width + SIDE_OVERLAP, y + h - height, width, height]
}

/// Sort option `i`'s button in the tab `rect`.
#[must_use]
pub fn option(rect: Rect, i: usize) -> Rect {
    [
        rect[0] + SIDE_BORDER + SIDE_SLOT_BORDER,
        rect[1] + SIDE_BORDER + crate::units::px(i) * SIDE_SLOT + SIDE_SLOT_BORDER,
        SIDE_SLOT,
        SIDE_SLOT,
    ]
}

#[cfg(test)]
mod tests;
