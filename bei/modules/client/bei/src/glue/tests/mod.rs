use std::cell::RefCell;

use pumpkin_mod_client::catalog::Entry;
use pumpkin_mod_client::config::Value;
use pumpkin_mod_client::events::{
    Click, Event, FieldChanged, FieldKey, Key, Modifiers, MouseButton, Release, Scroll,
};
use pumpkin_mod_client::menu::MenuInfo;
use pumpkin_mod_client::panel::{KeyWhen, Op};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::types::Size;

use super::events::{BOOKMARK_BUTTON, CONFIG, LIST, MARKS, SCREEN};
use super::state::{Bei, NOTHING_FOUND};
use super::{Action, Host};
use crate::bookmarks::Bookmarks;
use crate::categories::Categories;
use crate::cheat::Give;
use crate::layouts::Layouts;
use crate::list::Area;
use crate::recipes::index::RecipeIndex;
use crate::recipes::screen::{Mode, RecipesScreen};
use crate::recipes::{Recipe, Slot};
use crate::settings::CheatMode;
use crate::stacks::stack;
use crate::text::Lang;
use crate::ui::{HIGHLIGHT_BACK, group};

struct Fake {
    creative: bool,
    give: bool,
    main: RefCell<Vec<ItemStack>>,
    /// What `key.inventory` is bound to.
    inventory: &'static str,
    /// The open menu's slots.
    slots: RefCell<Vec<ItemStack>>,
    carried: RefCell<Option<ItemStack>>,
}

impl Lang for Fake {
    fn tr(&self, key: &str, _: &[String]) -> String {
        key.to_owned()
    }
}

impl Host for Fake {
    fn main_inventory(&self) -> Vec<ItemStack> {
        self.main.borrow().clone()
    }
    fn creative(&self) -> bool {
        self.creative
    }
    fn has_command(&self, name: &str) -> bool {
        self.give && name == "give"
    }
    fn bound_key(&self, name: &str) -> Option<String> {
        (name == "key.inventory").then(|| self.inventory.to_owned())
    }
    fn menu_slots(&self) -> Vec<ItemStack> {
        self.slots.borrow().clone()
    }
    fn carried(&self) -> Option<ItemStack> {
        self.carried.borrow().clone()
    }
}

fn host() -> Fake {
    Fake {
        creative: false,
        give: false,
        main: RefCell::new(vec![stack("air", 0); 36]),
        inventory: "key.keyboard.e",
        slots: RefCell::new(Vec::new()),
        carried: RefCell::new(None),
    }
}

fn entry(id: &str) -> Entry {
    let s = stack(id, 1);
    let (namespace, path) = crate::stacks::split_id(&s.id);
    Entry {
        name: path.replace('_', " "),
        tooltip: Vec::new(),
        namespace: namespace.to_owned(),
        path: path.to_owned(),
        mod_name: "Minecraft".to_owned(),
        max_stack: 64,
        tags: Vec::new(),
        tabs: Vec::new(),
        creative: true,
        colors: Vec::new(),
        stack: s,
    }
}

fn menu(kind: &str) -> MenuInfo {
    MenuInfo {
        kind: kind.to_owned(),
        title: "Crafting".to_owned(),
        container: 3,
        slot_count: 46,
        rect: rect(125.0, 37.0, 176.0, 166.0),
        screen: Size {
            width: 427.0,
            height: 240.0,
        },
        gui_scale: 2,
        left: rect(0.0, 0.0, 125.0, 240.0),
        right: rect(301.0, 0.0, 126.0, 240.0),
        typing: false,
    }
}

fn bei_dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("bei-glue-{name}-{}", std::process::id()))
}

fn bei(name: &str) -> Bei {
    let dir = bei_dir(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut bei = Bei::new(&dir);
    bei.set_entries(
        ["stick", "oak_planks", "crafting_table", "stone"]
            .map(entry)
            .to_vec(),
    );
    let crafting = r#"{"title": "c", "icon": "crafting_table", "recipe_types": ["crafting"], "width": 116, "height": 54,
        "slots": [{"role": "input", "x": 1, "y": 1, "grid": [3, 3]}, {"role": "output", "x": 95, "y": 19}]}"#;
    bei.categories = Categories::parse([("bei:crafting", crafting)], []).0;
    let layout = r#"{"menu": "crafting", "grid": {"width": 3, "height": 3, "first_slot": 1}, "result": 0, "inventory": {"first_slot": 10}, "recipe_types": ["crafting"]}"#;
    bei.layouts = Layouts::parse([("bei", "bei:crafting", layout)]).0;
    let mut sticks = Recipe::new(
        "minecraft:crafting",
        vec![Slot::of(vec![stack("oak_planks", 1)]); 2],
        vec![Slot::of(vec![stack("stick", 4)])],
    );
    sticks.shape = Some((1, 2));
    sticks.placeable = true;
    let mut table = Recipe::new(
        "minecraft:crafting",
        vec![Slot::of(vec![stack("oak_planks", 1)]); 4],
        vec![Slot::of(vec![stack("crafting_table", 1)])],
    );
    table.shape = Some((2, 2));
    table.placeable = true;
    table.book_id = Some(7);
    bei.index = RecipeIndex::new(vec![sticks, table]);
    bei
}

fn click(
    region: u32,
    (x, y): (f32, f32),
    button: MouseButton,
    hovered: Option<ItemStack>,
) -> Event {
    Event::Click(Click {
        region,
        x,
        y,
        button,
        modifiers: Modifiers::empty(),
        hovered,
    })
}

fn release(region: Option<u32>, (x, y): (f32, f32), button: MouseButton) -> Event {
    Event::Release(Release {
        region,
        x,
        y,
        button,
    })
}

fn key(name: &str, modifiers: Modifiers, hovered: Option<ItemStack>) -> Event {
    Event::Key(Key {
        key: name.to_owned(),
        modifiers,
        hovered,
    })
}

/// A press and its release at the same spot; the actions of the release.
fn tap(
    bei: &mut Bei,
    host: &Fake,
    (region, at): (u32, (f32, f32)),
    button: MouseButton,
    modifiers: Modifiers,
) -> Vec<Action> {
    bei.handle(
        Event::Click(Click {
            region,
            x: at.0,
            y: at.1,
            button,
            modifiers,
            hovered: None,
        }),
        host,
    );
    bei.handle(release(Some(region), at, button), host)
}

/// A point inside the list's first slot.
fn first_slot(bei: &Bei) -> (f32, f32) {
    let (x, y) = bei.list.cell(0);
    (x + 2.0, y + 2.0)
}

fn middle(area: Area) -> (f32, f32) {
    (area.x + area.w / 2.0, area.y + area.h / 2.0)
}

/// Where the side button `button` (0 the `+`) of the page's recipe `index` is.
fn button(screen: &RecipesScreen, index: usize, button: usize) -> (f32, f32) {
    let Some((i, _)) = screen.shown().into_iter().find(|&(_, r)| r == index) else {
        unreachable!("recipe {index} is on the page")
    };
    let (ox, oy) = screen.recipe_at(i);
    let [x, y, ..] = screen.recipe_box().button(button);
    (ox + x + 1.0, oy + y + 1.0)
}

/// A press on the screen and its release at the same spot; the actions of both.
fn press(
    bei: &mut Bei,
    host: &Fake,
    (at, button, hovered): ((f32, f32), MouseButton, Option<ItemStack>),
) -> Vec<Action> {
    let mut actions = bei.handle(click(SCREEN, at, button, hovered), host);
    actions.extend(bei.handle(release(Some(SCREEN), at, button), host));
    actions
}

fn open(bei: &mut Bei, host: &Fake, name: &str, mode: Mode) {
    let key_name = if mode == Mode::Making {
        "key.keyboard.r"
    } else {
        "key.keyboard.u"
    };
    bei.handle(
        key(key_name, Modifiers::empty(), Some(stack(name, 1))),
        host,
    );
}

#[test]
fn menus_lay_out_and_find_their_layout() {
    let host = host();
    let mut bei = bei("layout");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    assert_eq!(
        bei.layout.as_ref().map(|l| l.id.as_str()),
        Some("bei:crafting")
    );
    // 427x240 GUI: 6 columns fit right of the menu, kept right; 4 stacks need one row.
    assert_eq!(bei.list.slots, Area::new(313.0, 28.0, 108.0, 18.0));
    assert_eq!(bei.list.nav, Area::new(313.0, 6.0, 108.0, 20.0));
    assert_eq!(
        bei.search_rect,
        Area::new(313.0, 214.0, 88.0, 20.0),
        "under the list"
    );
    assert_eq!(bei.config_rect, Area::new(401.0, 214.0, 20.0, 20.0));
    assert_eq!(bei.marks_button, Area::new(6.0, 214.0, 20.0, 20.0));
    assert_eq!(bei.marks_grid.slots.x, 6.0, "bookmarks kept left");
    bei.field = Some(5);
    let Some(content) = bei.beside(&host) else {
        unreachable!("the list shows")
    };
    assert!(content.regions.iter().any(|r| r.id == LIST && r.scroll));
    assert!(
        content
            .regions
            .iter()
            .filter(|r| group(r.id) == LIST)
            .count()
            > 4,
        "the grid, its slots and its page buttons"
    );
    assert!(
        content
            .keys
            .iter()
            .any(|k| k.key == "key.keyboard.r" && k.when == KeyWhen::OverItem)
    );
    assert!(
        content
            .keys
            .iter()
            .any(|k| k.key == "key.keyboard.o" && k.control)
    );
    assert_eq!(
        content
            .ops
            .iter()
            .filter(|op| matches!(op, Op::Item(_)))
            .count(),
        4
    );
    assert!(
        content
            .ops
            .iter()
            .any(|op| matches!(op, Op::Field(f) if Area::of(&f.rect) == bei.search_rect))
    );
    let ids: Vec<u32> = content.regions.iter().map(|r| group(r.id)).collect();
    assert!(ids.contains(&CONFIG) && ids.contains(&BOOKMARK_BUTTON));
    assert!(!ids.contains(&MARKS), "no bookmarks yet");
    bei.handle(Event::MenuClosed, &host);
    assert!(bei.beside(&host).is_none());
}

#[test]
fn search_field_filters_turns_red_and_recalls() {
    let host = host();
    let mut bei = bei("search");
    bei.field = Some(5);
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    bei.handle(
        Event::FieldChanged(FieldChanged {
            field: 5,
            value: "st".into(),
        }),
        &host,
    );
    assert_eq!(bei.found.len(), 2);
    bei.handle(
        Event::FieldKey(FieldKey {
            field: 5,
            key: "key.keyboard.enter".into(),
            modifiers: Modifiers::empty(),
        }),
        &host,
    );
    let actions = bei.handle(
        Event::FieldChanged(FieldChanged {
            field: 5,
            value: "zzz".into(),
        }),
        &host,
    );
    assert!(matches!(
        actions.as_slice(),
        [Action::SearchColor(NOTHING_FOUND)]
    ));
    let actions = bei.handle(
        Event::FieldKey(FieldKey {
            field: 5,
            key: "key.keyboard.up".into(),
            modifiers: Modifiers::ALT,
        }),
        &host,
    );
    assert!(matches!(&actions[0], Action::SetSearch(text) if text == "st"));
    assert!(
        matches!(&actions[1], Action::SearchColor(_)),
        "found again: white"
    );
    assert_eq!(bei.found.len(), 2);
    let ctrl_f = bei.handle(key("key.keyboard.f", Modifiers::CONTROL, None), &host);
    assert!(matches!(ctrl_f.as_slice(), [Action::FocusSearch]));
}

mod gaps;
mod list;
mod marks;
mod screen;
mod switches;
