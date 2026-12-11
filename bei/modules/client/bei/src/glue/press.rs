//! What a mouse press on BEI's panels started, kept until it is let go.

use pumpkin_mod_client::events::{Modifiers, MouseButton};

use crate::ingredient::Ingredient;
use crate::list::Arrow;
use crate::recipes::layout::Rect;
use crate::recipes::screen::Hit;

/// A grid beside the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    List,
    Marks,
    Lookups,
}

/// What a mouse press started; it acts on release over the same thing
/// (JEI's `InputAction.within`, `IconButton.ButtonPress`).
#[derive(Clone, Debug)]
pub enum Press {
    /// A page button of a grid.
    Arrow {
        grid: Grid,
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
    /// A lookup history entry.
    Lookup {
        index: usize,
        button: MouseButton,
        modifiers: Modifiers,
    },
    Config {
        button: MouseButton,
        modifiers: Modifiers,
    },
    BookmarkButton,
    HistoryButton,
    /// A "show recipes" area of the menu, by index.
    ClickArea(usize),
    /// A part of the recipes screen.
    Screen {
        hit: Hit,
        modifiers: Modifiers,
    },
    /// An item or fluid on the recipes screen, in the slot `rect` (else anywhere in the window).
    ScreenStack {
        ingredient: Ingredient,
        rect: Option<Rect>,
        button: MouseButton,
    },
    /// A catalyst of category `category`, in the slot `rect`.
    Catalyst {
        category: usize,
        rect: Rect,
    },
}
