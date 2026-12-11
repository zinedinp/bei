//! What a point of the recipes screen is, in the order JEI's input
//! handlers ask (`RecipesGui.inputHandler`).

use super::RecipesScreen;
use crate::list::Arrow;
use crate::recipes::buttons::{Buttons, Kind};
use crate::recipes::layout::{self, LINE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A page arrow; of the categories with `category`.
    Arrow { arrow: Arrow, category: bool },
    /// A group's tab.
    Tab(usize),
    /// The tabs' page arrows.
    TabArrow(Arrow),
    /// A side button of the page's recipe `recipe`.
    Button { recipe: usize, kind: Kind },
    /// Sort option `i`.
    Sort(usize),
    /// The category's title.
    Title,
    /// Anything else: an item there is shown.
    Other,
}

impl RecipesScreen {
    /// The title text's area, `width` wide (`MathUtil.centerTextArea`).
    #[must_use]
    pub fn title_text(&self, width: f32) -> layout::Rect {
        let [x, y, w, h] = self.title();
        let width = width.min(w);
        [
            x + layout::div(w - width, 2.0),
            y + layout::div(h - LINE, 2.0),
            width,
            LINE,
        ]
    }

    /// What is at `at`; `buttons` are the page's recipes' buttons, `title`
    /// the title's width.
    #[must_use]
    pub fn hit(&self, at: (f32, f32), buttons: &[Buttons], title: f32) -> Hit {
        let recipe = self.recipe_box();
        for (i, b) in buttons.iter().enumerate() {
            let origin = self.recipe_at(i);
            for kind in b.visible() {
                if b.rect(kind, recipe, origin)
                    .is_some_and(|r| layout::contains(r, at))
                {
                    return Hit::Button { recipe: i, kind };
                }
            }
        }
        if layout::contains(self.title_text(title), at) {
            return Hit::Title;
        }
        for i in 0..layout::OPTIONS {
            if layout::contains(layout::option(self.options(), i), at) {
                return Hit::Sort(i);
            }
        }
        for group in self.tabs_shown() {
            if self
                .tab_rect(group)
                .is_some_and(|r| layout::contains(r, at))
            {
                return Hit::Tab(group);
            }
        }
        if self.tabs.pages > 1 {
            let [back, forward] = self.tabs.arrows();
            for (r, arrow) in [(back, Arrow::Back), (forward, Arrow::Forward)] {
                if layout::contains(r, at) {
                    return Hit::TabArrow(arrow);
                }
            }
        }
        let [category_back, category_forward, page_back, page_forward] = self.arrows();
        for (r, arrow, category) in [
            (category_forward, Arrow::Forward, true),
            (category_back, Arrow::Back, true),
            (page_forward, Arrow::Forward, false),
            (page_back, Arrow::Back, false),
        ] {
            if layout::contains(r, at) {
                return Hit::Arrow { arrow, category };
            }
        }
        Hit::Other
    }
}
