//! What each event does to BEI's state, and what it asks the host to do.

use pumpkin_mod_client::events::{
    Click, Event, FieldKey, Key, Modifiers, MouseButton, Release, Scroll,
};
use pumpkin_mod_client::stack::ItemStack;

use super::state::Bei;
use super::{Action, CLICK, Host};
use crate::cheat::{self, Player};
use crate::list::{Arrow, Hit};
use crate::recipes::screen::{self, Mode, RecipesScreen, View};
use crate::recipes::screen_view::TransferContext;
use crate::recipes::transfer::Transfer;
use crate::settings::CheatMode;

/// Panel regions.
pub const LIST: u32 = 1;
pub const MARKS: u32 = 2;
pub const EDIT: u32 = 3;
pub const SCREEN: u32 = 10;

/// Moved further than this, a press on a bookmark is a drag.
const DRAG: f32 = 3.0;

impl Bei {
    /// Applies `event`; what the host should do. Data events (`config`,
    /// `language`, `recipes`) are the host side's.
    pub fn handle(&mut self, event: Event, host: &dyn Host) -> Vec<Action> {
        let mut actions = Vec::new();
        match event {
            Event::Menu(info) => {
                let translate = |key: &str| host.tr(key, &[]);
                self.layout = self
                    .layouts
                    .for_menu(&info.kind, &info.title, &translate)
                    .cloned();
                self.menu = Some(info);
                self.place();
            }
            Event::MenuClosed => {
                self.menu = None;
                self.layout = None;
                self.screen = None;
                self.dragging = None;
            }
            Event::Resized(size) => {
                if let Some(menu) = &mut self.menu {
                    menu.screen = size;
                }
                self.place();
            }
            Event::Click(click) => self.click(&click, host, &mut actions),
            Event::Release(release) => self.release(&release),
            Event::Scroll(scroll) => self.scroll(&scroll),
            Event::Key(key) => self.key(&key, &mut actions),
            Event::Escape => self.screen = None,
            Event::FieldChanged(change) if Some(change.field) == self.field => {
                if self.recalled.take().as_deref() != Some(change.value.as_str()) {
                    self.history.reset();
                }
                self.query = change.value;
                self.list.page = 0;
            }
            Event::FieldKey(key) if Some(key.field) == self.field => {
                self.field_key(&key, &mut actions);
            }
            _ => {}
        }
        if self.settings.enabled {
            self.filter();
            actions.extend(self.search_color_change().map(Action::SearchColor));
        }
        actions
    }

    fn field_key(&mut self, key: &FieldKey, actions: &mut Vec<Action>) {
        let alt = key.modifiers.contains(Modifiers::ALT);
        let by = match key.key.as_str() {
            "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                self.history.remember(&self.query);
                return;
            }
            "key.keyboard.up" if alt => 1,
            "key.keyboard.down" if alt => -1,
            _ => return,
        };
        if let Some(text) = self.history.recall(by) {
            self.recalled = Some(text.clone());
            self.query.clone_from(&text);
            self.list.page = 0;
            actions.push(Action::SetSearch(text));
        }
    }

    /// Opens or turns the recipes screen to `stack`'s recipes or uses.
    pub fn show(&mut self, stack: &ItemStack, mode: Mode) -> bool {
        let Some(view) = View::new(stack, mode, &self.index, &self.categories) else {
            return false;
        };
        let size = self.screen_size();
        match &mut self.screen {
            Some(screen) => screen.show(view, size),
            None => self.screen = Some(RecipesScreen::new(view, size)),
        }
        true
    }

    fn click(&mut self, click: &Click, host: &dyn Host, actions: &mut Vec<Action>) {
        let at = (click.x, click.y);
        let right = click.button == MouseButton::Right;
        if click.region == SCREEN {
            self.screen_click(click, actions);
            return;
        }
        if !self.shown() || self.screen.is_some() {
            return;
        }
        match click.region {
            EDIT => {
                self.hidden.editing = !self.hidden.editing;
                actions.push(Action::Sound(CLICK));
            }
            LIST => match self.list.hit(at, self.found.len()) {
                Some(Hit::Arrow(arrow)) => {
                    self.list.turn(arrow, self.found.len());
                    actions.push(Action::Sound(CLICK));
                }
                Some(Hit::Stack(i)) => {
                    if let Some(entry) = self.listed_entry(i) {
                        let (stack, max) = (entry.stack.clone(), entry.max_stack);
                        self.click_stack(&stack, max, right, click.modifiers, host, actions);
                    }
                }
                _ => {}
            },
            MARKS => match self.marks_grid.hit(at, self.marks.stacks.len()) {
                Some(Hit::Arrow(arrow)) => {
                    self.marks_grid.turn(arrow, self.marks.stacks.len());
                    actions.push(Action::Sound(CLICK));
                }
                Some(Hit::Stack(i)) if click.button != MouseButton::Middle => {
                    self.dragging = Some((i, at));
                }
                _ => {}
            },
            _ => {}
        }
    }

    /// Letting go of a bookmark: dropped elsewhere it moves there, else
    /// its recipes (left) or uses (right) show.
    fn release(&mut self, release: &Release) {
        let Some((from, start)) = self.dragging.take() else {
            return;
        };
        let at = (release.x, release.y);
        if (at.0 - start.0).abs() + (at.1 - start.1).abs() > DRAG {
            let count = self.marks.stacks.len();
            let to = (release.region == Some(MARKS))
                .then(|| self.marks_grid.index_at(at, count))
                .flatten();
            if let Some(to) = to
                && let Err(e) = self.marks.move_to(from, to)
            {
                eprintln!("BEI: {e}");
            }
            return;
        }
        if let Some(stack) = self.marks.stacks.get(from).cloned() {
            let right = release.button == MouseButton::Right;
            self.show(&stack, if right { Mode::Using } else { Mode::Making });
        }
    }

    /// A list item: hide it in edit mode, give it in cheat mode (left a
    /// stack of `max`, right one), else its recipes (left) or uses (right).
    fn click_stack(
        &mut self,
        stack: &ItemStack,
        max: u32,
        right: bool,
        modifiers: Modifiers,
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) {
        if self.hidden.editing {
            if let Err(e) = self
                .hidden
                .toggle(stack, modifiers.contains(Modifiers::CONTROL))
            {
                eprintln!("BEI: {e}");
            }
            actions.push(Action::Sound(CLICK));
            return;
        }
        if self.settings.cheat == CheatMode::Give {
            let main = host.main_inventory();
            let player = Player {
                creative: host.creative(),
                has_give: host.has_command("give"),
                main: &main,
            };
            if let Some(give) = cheat::give(stack, if right { 1 } else { max }, &player) {
                actions.push(Action::Give(give));
                return;
            }
        }
        self.show(stack, if right { Mode::Using } else { Mode::Making });
    }

    fn screen_click(&mut self, click: &Click, actions: &mut Vec<Action>) {
        let Some(screen) = &mut self.screen else {
            return;
        };
        // The buttons don't depend on what the player has.
        let transfer = TransferContext {
            layout: self.layout.as_ref(),
            container: self.menu.as_ref().map_or(0, |m| m.container),
            stock: &[],
        };
        let decisions = transfer.decisions(screen, &self.index);
        let buttons: Vec<bool> = decisions.iter().map(Transfer::shown).collect();
        match screen.hit((click.x, click.y), &buttons) {
            screen::Hit::Arrow { arrow, category } => {
                screen.turn(arrow, category);
                actions.push(Action::Sound(CLICK));
            }
            screen::Hit::Tab(i) => {
                screen.select(i);
                actions.push(Action::Sound(CLICK));
            }
            screen::Hit::Button(i) => {
                let max = click.modifiers.contains(Modifiers::SHIFT);
                match decisions.into_iter().nth(i) {
                    Some(Transfer::Place { container, recipe }) => actions.push(Action::Place {
                        container,
                        recipe,
                        max,
                    }),
                    Some(Transfer::Ghost { container, slots }) => {
                        actions.push(Action::Ghost { container, slots });
                    }
                    _ => return,
                }
                actions.push(Action::Sound(CLICK));
                // Back to the menu, as JEI does.
                self.screen = None;
            }
            screen::Hit::Other => {
                if let Some(stack) = &click.hovered {
                    let mode = if click.button == MouseButton::Right {
                        Mode::Using
                    } else {
                        Mode::Making
                    };
                    self.show(stack, mode);
                }
            }
        }
    }

    fn scroll(&mut self, scroll: &Scroll) {
        let arrow = Arrow::of_scroll(scroll.lines);
        match scroll.region {
            SCREEN => {
                if let Some(screen) = &mut self.screen {
                    screen.turn(arrow, false);
                }
            }
            LIST => self.list.turn(arrow, self.found.len()),
            MARKS => self.marks_grid.turn(arrow, self.marks.stacks.len()),
            _ => {}
        }
    }

    fn key(&mut self, key: &Key, actions: &mut Vec<Action>) {
        let keys = self.settings.keys.clone();
        let is = |name: &str| key.key == name;
        let control = key.modifiers.contains(Modifiers::CONTROL);
        if !self.settings.enabled
            || (self.screen.is_none() && self.menu.as_ref().is_some_and(|m| m.typing))
        {
            return;
        }
        if self.screen.is_none() && control && is(&keys.toggle) {
            self.hidden_by_key = !self.hidden_by_key;
            return;
        }
        if self.screen.is_none() && self.shown() && control && is(&keys.focus_search) {
            actions.push(Action::FocusSearch);
            return;
        }
        let page = if is(&keys.next_page) {
            Some(Arrow::Forward)
        } else if is(&keys.previous_page) {
            Some(Arrow::Back)
        } else {
            None
        };
        let size = self.screen_size();
        if let Some(screen) = &mut self.screen {
            if is(&keys.back) {
                if !screen.back(size) {
                    self.screen = None;
                }
                return;
            }
            if let Some(arrow) = page {
                screen.turn(arrow, key.modifiers.contains(Modifiers::SHIFT));
                return;
            }
        } else if let Some(arrow) = page.filter(|_| self.shown()) {
            self.list.turn(arrow, self.found.len());
            return;
        }
        let Some(stack) = &key.hovered else {
            return;
        };
        if is(&keys.recipes) {
            self.show(stack, Mode::Making);
        } else if is(&keys.uses) {
            self.show(stack, Mode::Using);
        } else if is(&keys.bookmark) && self.settings.bookmarks {
            if let Err(e) = self.marks.toggle(stack) {
                eprintln!("BEI: {e}");
            }
            self.marks_grid.clamp(self.marks.stacks.len());
        }
    }
}
