//! The recipes screen drawn as panel ops: the panel, tabs, title, page,
//! arrows, catalysts and the page's recipes with their `+` buttons.

use pumpkin_mod_client::panel::{ItemOp, Op, TextOp};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::types::Align;

use super::category_view;
use super::index::RecipeIndex;
use super::screen::{ARROW, BUTTON, RecipesScreen, TAB};
use super::transfer::{self, Transfer};
use crate::categories::Categories;
use crate::layouts::CraftingLayout;
use crate::list::{Arrow, PAGE_BACK, PAGE_FORWARD};
use crate::stacks::stack;
use crate::text::Lang;
use crate::ui::{BUTTON_HOVER, Panel, SLOT_HOVER};
use crate::units::px;

const TITLE: u32 = 0xFF40_4040;

/// What a recipe's `+` works with.
pub struct TransferContext<'a> {
    pub layout: Option<&'a CraftingLayout>,
    pub container: u32,
    /// The player's main inventory.
    pub stock: &'a [ItemStack],
}

impl TransferContext<'_> {
    /// The `+` of each recipe on the screen's page.
    #[must_use]
    pub fn decisions(&self, screen: &RecipesScreen, index: &RecipeIndex) -> Vec<Transfer> {
        screen
            .shown()
            .into_iter()
            .map(|(_, r)| {
                index.get(r).map_or(Transfer::Never, |r| {
                    Transfer::decide(r, self.layout, self.container)
                })
            })
            .collect()
    }
}

/// A vanilla panel: light gray, a black outline with cut corners, white
/// light on the top left and gray shade on the bottom right.
pub fn panel(out: &mut Panel, [x, y, w, h]: [f32; 4]) {
    out.fill(rect(x + 1.0, y, w - 2.0, h), 0xFF00_0000);
    out.fill(rect(x, y + 1.0, w, h - 2.0), 0xFF00_0000);
    out.fill(rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0), 0xFFFF_FFFF);
    out.fill(rect(x + 3.0, y + 3.0, w - 4.0, h - 4.0), 0xFF55_5555);
    out.fill(rect(x + 3.0, y + 3.0, w - 6.0, h - 6.0), 0xFFC6_C6C6);
}

fn centered(text: String, x: f32, y: f32) -> Op {
    Op::Text(TextOp {
        text,
        x,
        y,
        color: TITLE,
        shadow: false,
        align: Align::Center,
        max_width: None,
    })
}

fn item(stack: ItemStack, x: f32, y: f32) -> Op {
    Op::Item(ItemOp {
        stack,
        x,
        y,
        decorations: false,
        tooltip: true,
        extra: Vec::new(),
    })
}

/// Everything on the screen.
pub fn draw(
    b: &mut Panel,
    id: u32,
    lang: &dyn Lang,
    screen: &RecipesScreen,
    index: &RecipeIndex,
    categories: &Categories,
    transfer: &TransferContext,
) {
    draw_tabs(b, lang, screen, categories);
    let group = screen.view.group();
    let Some(category) = categories.get(group.category) else {
        return;
    };
    let [x, y, w, _] = screen.rect;
    let middle = x + w / 2.0;
    b.op(centered(lang.tr(&category.title, &[]), middle, y + 8.0));
    b.op(centered(
        format!("{}/{}", screen.view.page + 1, screen.pages()),
        middle,
        y + 25.0,
    ));
    for (at, arrow, _) in screen.arrows() {
        let sprite = if arrow == Arrow::Back {
            PAGE_BACK
        } else {
            PAGE_FORWARD
        };
        b.sprite(sprite, rect(at.0, at.1, ARROW.0, ARROW.1));
        b.region(
            id,
            rect(at.0, at.1, ARROW.0, ARROW.1),
            true,
            Some(BUTTON_HOVER),
        );
    }
    if !category.catalysts.is_empty() {
        let (cx, cy) = screen.catalyst_at(0);
        panel(
            b,
            [
                cx - 3.0,
                cy - 3.0,
                24.0,
                18.0 * px(category.catalysts.len()) + 6.0,
            ],
        );
        for (i, catalyst) in category.catalysts.iter().enumerate() {
            let (sx, sy) = screen.catalyst_at(i);
            b.op(item(stack(catalyst, 1), sx + 1.0, sy + 1.0));
            b.region(
                id,
                rect(sx + 1.0, sy + 1.0, 16.0, 16.0),
                true,
                Some(SLOT_HOVER),
            );
        }
    }
    let decisions = transfer.decisions(screen, index);
    for ((i, r), decision) in screen.shown().into_iter().zip(&decisions) {
        let Some(recipe) = index.get(r) else {
            continue;
        };
        let missing = if decision.shown() {
            transfer::missing(recipe, transfer.stock)
        } else {
            Vec::new()
        };
        category_view::draw(b, id, lang, category, recipe, screen.recipe_at(i), &missing);
        draw_button(
            b,
            id,
            lang,
            screen.button_at(i),
            decision,
            !missing.is_empty(),
        );
    }
}

/// The tabs behind the panel, the selected one in front (`RecipeBookTabButton`).
fn draw_tabs(b: &mut Panel, lang: &dyn Lang, screen: &RecipesScreen, categories: &Categories) {
    let tabs = screen.tabs_shown();
    let selected = screen.view.category;
    for i in (0..tabs).filter(|&i| i != selected) {
        let (tx, ty) = screen.tab_at(i);
        b.sprite("minecraft:recipe_book/tab", rect(tx, ty, TAB.0, TAB.1));
    }
    panel(b, screen.rect);
    for (i, group) in screen.view.groups.iter().enumerate().take(tabs) {
        let (tx, ty) = screen.tab_at(i);
        let offset = if i == selected {
            b.sprite(
                "minecraft:recipe_book/tab_selected",
                rect(tx - 2.0, ty, TAB.0, TAB.1),
            );
            -2.0
        } else {
            0.0
        };
        if let Some(category) = categories.get(group.category) {
            b.op(Op::Item(ItemOp {
                stack: stack(&category.icon, 1),
                x: tx + 9.0 + offset,
                y: ty + 5.0,
                decorations: false,
                tooltip: false,
                extra: Vec::new(),
            }));
            b.tooltip(
                rect(tx, ty, TAB.0 - 5.0, TAB.1),
                vec![lang.tr(&category.title, &[])],
            );
        }
    }
}

/// The `+`: red with something missing, dark when only the ghost can show.
fn draw_button(
    b: &mut Panel,
    id: u32,
    lang: &dyn Lang,
    (bx, by): (f32, f32),
    decision: &Transfer,
    missing: bool,
) {
    let (key, fill) = match decision {
        Transfer::Place { .. } if missing => ("bei.tooltip.transfer.missing", 0xFFAA_3333),
        Transfer::Place { .. } => ("bei.tooltip.transfer", 0xFF8B_8B8B),
        Transfer::Ghost { .. } => ("bei.tooltip.transfer.ghost", 0xFF60_6060),
        Transfer::NotHere | Transfer::Never => return,
    };
    let at = rect(bx, by, BUTTON, BUTTON);
    b.fill(at, 0xFF00_0000);
    b.fill(rect(bx + 1.0, by + 1.0, BUTTON - 2.0, BUTTON - 2.0), fill);
    b.op(Op::Text(TextOp {
        text: "+".to_owned(),
        x: bx + BUTTON / 2.0,
        y: by + 2.0,
        color: 0xFFFF_FFFF,
        shadow: false,
        align: Align::Center,
        max_width: None,
    }));
    b.tooltip(at, vec![lang.tr(key, &[])]);
    b.region(id, at, true, Some(BUTTON_HOVER));
}
