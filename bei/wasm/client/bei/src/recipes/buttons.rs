//! A recipe's side buttons (`RecipeLayoutWithButtons`): move items
//! (`RecipeTransferButtonController`) and bookmark
//! (`RecipeBookmarkButtonController`), drawn as JEI's icon buttons.

use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;

use super::Recipe;
use super::layout::{Rect, RecipeBox};
use super::order::Missing;
use super::transfer::{self, Transfer};
use crate::categories::Category;
use crate::layouts::CraftingLayout;
use crate::stacks::same;
use crate::text::Lang;
use crate::ui::{BUTTON_HOVER, Panel};

/// A sprite drawn at its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub sprite: &'static str,
    pub width: f32,
    pub height: f32,
}

const fn icon(sprite: &'static str, width: f32, height: f32) -> Icon {
    Icon {
        sprite,
        width,
        height,
    }
}

/// `Textures`: the icons JEI's buttons show.
pub const ARROW_NEXT: Icon = icon("bei:icons/arrow_next_v2", 9.0, 7.0);
pub const ARROW_PREVIOUS: Icon = icon("bei:icons/arrow_previous_v2", 9.0, 7.0);
pub const TRANSFER: Icon = icon("bei:icons/recipe_transfer", 7.0, 7.0);
pub const BOOKMARK: Icon = icon("bei:icons/recipe_bookmark", 9.0, 9.0);
pub const BOOKMARKS_FIRST: Icon = icon("bei:icons/bookmarks_first", 16.0, 16.0);
pub const CRAFTABLE_FIRST: Icon = icon("bei:icons/craftable_first", 16.0, 16.0);

/// `GuiColor.BOOKMARKED_RECIPE_OVERLAY`.
const BOOKMARKED: u32 = 0x1100_FF00;

/// `InternalIconButton`: the background for the state (`Textures.getButtonBackground`)
/// and the icon centred, half a pixel lower right while pressed. Under the mouse an
/// active button lightens: the host can't swap to `button_highlight_v2` on hover.
pub fn icon_button(
    out: &mut Panel,
    region: u32,
    [x, y, w, h]: Rect,
    icon: Icon,
    active: bool,
    pressed: bool,
) {
    let background = if pressed {
        "bei:button_pressed_v2"
    } else if active {
        "bei:button_enabled_v2"
    } else {
        "bei:button_disabled_v2"
    };
    out.sprite(background, rect(x, y, w, h));
    let shift = if pressed { 0.5 } else { 0.0 };
    out.sprite(
        icon.sprite,
        rect(
            x + (w - icon.width) / 2.0 + shift,
            y + (h - icon.height) / 2.0 + shift,
            icon.width,
            icon.height,
        ),
    );
    if active {
        out.region(region, rect(x, y, w, h), true, Some(BUTTON_HOVER));
    }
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
    pub marks: &'a [ItemStack],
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
    /// What the bookmark button bookmarks: the first output.
    pub output: Option<ItemStack>,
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
        let output = recipe
            .outputs
            .iter()
            .find_map(|s| s.stacks.first())
            .filter(|_| self.bookmarks)
            .cloned();
        let bookmarked = output
            .as_ref()
            .is_some_and(|o| self.marks.iter().any(|m| same(m, o)));
        Buttons {
            transfer,
            missing,
            output,
            bookmarked,
        }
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
        let buttons = self.buttons(recipe);
        matches!(
            buttons.transfer,
            Transfer::Place { .. } | Transfer::Ghost { .. }
        )
        .then(|| {
            let inputs = recipe.inputs.iter().filter(|s| !s.is_empty()).count();
            (buttons.missing.len(), inputs)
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
        if self.output.is_some() {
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

    /// Draws the buttons of a recipe `recipe` at `origin`.
    pub fn draw(
        &self,
        out: &mut Panel,
        region: u32,
        lang: &dyn Lang,
        recipe: RecipeBox,
        origin: (f32, f32),
    ) {
        if let Some(at) = self.rect(Kind::Transfer, recipe, origin) {
            icon_button(out, region, at, TRANSFER, self.can_transfer(), false);
            out.tooltip(rect(at[0], at[1], at[2], at[3]), self.transfer_lines(lang));
        }
        if let Some(at) = self.rect(Kind::Bookmark, recipe, origin) {
            icon_button(out, region, at, BOOKMARK, true, self.bookmarked);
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
