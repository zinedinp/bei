//! A recipe's side buttons (`RecipeLayoutWithButtons`): move items
//! (`RecipeTransferButtonController`) and bookmark
//! (`RecipeBookmarkButtonController`), drawn as JEI's icon buttons.

use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;

use super::Recipe;
use super::layout::{RecipeBox, Rect};
use super::order::Missing;
use super::transfer::{self, Transfer};
use crate::bookmarks::{Bookmarks, RecipeMark};
use crate::categories::Category;
use crate::layouts::CraftingLayout;
use crate::list::Area;
use crate::list::button::{self, BOOKMARK, Icon, Look, TRANSFER};
use crate::text::Lang;
use crate::ui::{Panel, nav};

/// `GuiColor.BOOKMARKED_RECIPE_OVERLAY`.
const BOOKMARKED: u32 = 0x1100_FF00;

/// `InternalIconButton` over `rect` as region `id`: inactive, enabled or
/// pressed, lit under the mouse while active.
pub fn icon_button(
    out: &mut Panel,
    id: u32,
    [x, y, w, h]: Rect,
    icon: Icon,
    active: bool,
    pressed: bool,
) {
    button::draw(
        out,
        id,
        Area::new(x, y, w, h),
        Look::of(active, pressed),
        icon,
    );
}

/// `JeiTooltip.createKeyUsageComponent`: grey italics with the key in bold.
#[must_use]
pub fn key_usage(lang: &dyn Lang, key: &str, binding: &str) -> String {
    format!("§7§o{}", lang.tr(key, &[format!("§l{binding}§r§7§o")]))
}

/// The left mouse button's name in key usages.
#[must_use]
pub fn left_click(lang: &dyn Lang) -> String {
    lang.tr("bei.key.mouse.left", &[])
}

/// What the buttons of a page's recipes work with.
pub struct Context<'a> {
    pub layout: Option<&'a CraftingLayout>,
    pub container: u32,
    /// What the player has for recipes.
    pub stock: &'a [ItemStack],
    pub marks: &'a Bookmarks,
    /// Bookmarks are on: recipes get a bookmark button.
    pub bookmarks: bool,
}

/// A side button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Transfer,
    Bookmark,
}

/// One recipe's buttons.
#[derive(Clone, Debug)]
pub struct Buttons {
    pub transfer: Transfer,
    /// The inputs the player lacks, for a recipe the menu takes.
    pub missing: Vec<usize>,
    /// What the bookmark button bookmarks: the recipe.
    pub mark: Option<RecipeMark>,
    pub bookmarked: bool,
}

impl Context<'_> {
    #[must_use]
    pub fn buttons(&self, recipe: &Recipe) -> Buttons {
        let transfer = Transfer::decide(recipe, self.layout, self.container);
        let missing = match transfer {
            Transfer::Place { .. } | Transfer::Ghost { .. } => {
                transfer::missing(recipe, self.stock)
            }
            _ => Vec::new(),
        };
        let mark = self.bookmarks.then(|| RecipeMark::of(recipe)).flatten();
        let bookmarked = mark.is_some() && self.bookmarked(recipe);
        Buttons {
            transfer,
            missing,
            mark,
            bookmarked,
        }
    }

    /// The recipe is bookmarked while bookmarks are on.
    #[must_use]
    pub fn bookmarked(&self, recipe: &Recipe) -> bool {
        self.bookmarks && self.marks.has_recipe(recipe)
    }

    /// The open menu takes the category's recipes (`hasRecipeTransferHandler`).
    #[must_use]
    pub fn makes(&self, category: &Category) -> bool {
        self.layout
            .is_some_and(|l| category.recipe_types.iter().any(|t| l.makes(t)))
    }

    /// `getMissingCountHint` with the inputs, for sorting.
    #[must_use]
    pub fn missing(&self, recipe: &Recipe) -> Missing {
        let transfer = Transfer::decide(recipe, self.layout, self.container);
        matches!(transfer, Transfer::Place { .. } | Transfer::Ghost { .. }).then(|| {
            let inputs = recipe.inputs.iter().filter(|s| !s.is_empty()).count();
            (transfer::missing(recipe, self.stock).len(), inputs)
        })
    }
}

impl Buttons {
    /// The shown buttons, in order.
    #[must_use]
    pub fn visible(&self) -> Vec<Kind> {
        let mut out = Vec::new();
        if self.transfer.shown() {
            out.push(Kind::Transfer);
        }
        if self.mark.is_some() {
            out.push(Kind::Bookmark);
        }
        out
    }

    /// The `+` can be pressed (`IRecipeTransferError.Type.allowsTransfer`):
    /// JEI refuses a recipe with missing items; a ghost only shows them.
    #[must_use]
    pub fn can_transfer(&self) -> bool {
        match self.transfer {
            Transfer::Place { .. } => self.missing.is_empty(),
            Transfer::Ghost { .. } => true,
            _ => false,
        }
    }

    /// Where button `kind` is for a recipe `recipe` at `origin`.
    #[must_use]
    pub fn rect(&self, kind: Kind, recipe: RecipeBox, (ox, oy): (f32, f32)) -> Option<Rect> {
        let i = self.visible().iter().position(|&k| k == kind)?;
        let [left, top, width, height] = recipe.button(i);
        Some([ox + left, oy + top, width, height])
    }

    /// Draws the buttons of a recipe `recipe` at `origin`: the `+` as region
    /// `plus`, the bookmark as a new part of `group`; `held` shows pressed.
    pub fn draw(
        &self,
        out: &mut Panel,
        (group, plus): (u32, u32),
        lang: &dyn Lang,
        (recipe, origin): (RecipeBox, (f32, f32)),
        held: Option<Kind>,
    ) {
        if let Some(at) = self.rect(Kind::Transfer, recipe, origin) {
            let active = self.can_transfer();
            let pressed = active && held == Some(Kind::Transfer);
            icon_button(out, plus, at, TRANSFER, active, pressed);
            out.nav(nav::RECIPES);
            out.tooltip(rect(at[0], at[1], at[2], at[3]), self.transfer_lines(lang));
        }
        if let Some(at) = self.rect(Kind::Bookmark, recipe, origin) {
            let pressed = self.bookmarked || held == Some(Kind::Bookmark);
            let id = out.part(group);
            icon_button(out, id, at, BOOKMARK, true, pressed);
            out.nav(nav::RECIPES);
            let r = rect(at[0], at[1], at[2], at[3]);
            if self.bookmarked {
                out.fill(r, BOOKMARKED);
            }
            let key = if self.bookmarked {
                "bei.tooltip.bookmarks.recipe.remove"
            } else {
                "bei.tooltip.bookmarks.recipe.add"
            };
            out.tooltip(r, vec![lang.tr(key, &[])]);
        }
    }

    /// `RecipeTransferButtonController.getTooltips`.
    fn transfer_lines(&self, lang: &dyn Lang) -> Vec<String> {
        let mut lines = vec![lang.tr("bei.tooltip.transfer", &[])];
        let error = match self.transfer {
            Transfer::TooLarge => Some("bei.tooltip.transfer.too_large"),
            Transfer::Place { .. } if !self.missing.is_empty() => {
                Some("bei.tooltip.transfer.missing")
            }
            _ => None,
        };
        if let Some(error) = error {
            lines.push(format!("§c{}", lang.tr(error, &[])));
            return lines;
        }
        let click = left_click(lang);
        if matches!(self.transfer, Transfer::Ghost { .. }) {
            // BEI's own: a recipe the server didn't send only shows as a ghost.
            lines.push(format!("§7{}", lang.tr("bei.tooltip.transfer.ghost", &[])));
            lines.push(key_usage(lang, "bei.tooltip.transfer.usage", &click));
            return lines;
        }
        lines.push(key_usage(lang, "bei.tooltip.transfer.usage", &click));
        let shift = lang.tr("bei.key.combo.shift", &[click]);
        lines.push(key_usage(lang, "bei.tooltip.transfer.max.usage", &shift));
        lines
    }
}
