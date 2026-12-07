//! Screen presses, recipe bookmarks, the lookup history and keyboard selection.

use super::*;
use crate::bookmarks::Mark;
use crate::glue::events::{HISTORY, HISTORY_BUTTON};
use crate::list::Side;
use crate::list::toggles::Toggles;
use crate::settings::Settings;

fn sprites(bei: &Bei, host: &Fake, name: &str) -> usize {
    let over = bei.over(host, &host.main_inventory());
    let beside = bei.beside(host);
    over.into_iter()
        .chain(beside)
        .flat_map(|c| c.ops)
        .filter(|op| matches!(op, Op::Sprite(s) if s.sprite == name))
        .count()
}

#[test]
fn screen_buttons_act_when_let_go_over_them() {
    let host = host();
    let mut bei = bei("screen-press");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "stick", Mode::Making);
    let pressed = sprites(&bei, &host, "bei:button_pressed_v2");
    let Some(screen) = &bei.screen else {
        unreachable!("sticks have a recipe")
    };
    let plus = button(screen, 0, 0);
    let actions = bei.handle(click(SCREEN, plus, MouseButton::Left, None), &host);
    assert!(actions.is_empty(), "nothing on the press");
    assert_eq!(
        sprites(&bei, &host, "bei:button_pressed_v2"),
        pressed + 1,
        "held down"
    );
    let actions = bei.handle(release(Some(SCREEN), (1.0, 1.0), MouseButton::Left), &host);
    assert!(
        actions.is_empty() && bei.screen.is_some(),
        "let go elsewhere"
    );
    assert_eq!(sprites(&bei, &host, "bei:button_pressed_v2"), pressed);
    bei.handle(click(SCREEN, plus, MouseButton::Left, None), &host);
    let actions = bei.handle(release(Some(SCREEN), plus, MouseButton::Left), &host);
    assert!(
        matches!(actions.first(), Some(Action::Ghost { .. })),
        "{actions:?}"
    );
    // An item in a slot acts when let go on that slot only.
    open(&mut bei, &host, "stick", Mode::Making);
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    let (ox, oy) = screen.recipe_at(0);
    let planks = (ox + 20.0, oy + 2.0);
    bei.handle(
        click(
            SCREEN,
            planks,
            MouseButton::Right,
            Some(stack("oak_planks", 1)),
        ),
        &host,
    );
    bei.handle(
        release(Some(SCREEN), (ox + 60.0, oy + 2.0), MouseButton::Right),
        &host,
    );
    assert_eq!(bei.screen.as_ref().map(|s| s.view.mode), Some(Mode::Making));
    press(
        &mut bei,
        &host,
        (planks, MouseButton::Right, Some(stack("oak_planks", 1))),
    );
    assert_eq!(bei.screen.as_ref().map(|s| s.view.mode), Some(Mode::Using));
}

#[test]
fn recipe_bookmarks_open_their_recipe() {
    let host = host();
    let mut bei = bei("recipe-mark");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "oak_planks", Mode::Using);
    let _ = bei.over(&host, &host.main_inventory());
    let Some(screen) = &bei.screen else {
        unreachable!("planks have uses")
    };
    let at = button(screen, 1, 1);
    press(&mut bei, &host, (at, MouseButton::Left, None));
    assert!(
        matches!(&bei.marks.marks[..], [Mark::Recipe(m)] if m.stack.id == "minecraft:crafting_table")
    );
    let buttons = bei
        .recipe_data(&[])
        .buttons(bei.screen.as_ref().unwrap_or_else(|| unreachable!()));
    assert_eq!(
        buttons.iter().map(|b| b.bookmarked).collect::<Vec<_>>(),
        [false, true],
        "the table's is; the order stays until the view changes"
    );
    bei.handle(Event::Escape, &host);
    // The table itself is a bookmark of its own.
    let table = Some(stack("crafting_table", 1));
    bei.handle(key("key.keyboard.a", Modifiers::empty(), table), &host);
    assert_eq!(bei.marks.len(), 2);
    assert_eq!(
        sprites(&bei, &host, "bei:icons/recipe_bookmark"),
        1,
        "one marked"
    );
    let (x, y) = bei.marks_grid.cell(0);
    for button in [MouseButton::Left, MouseButton::Right] {
        bei.screen = None;
        tap(
            &mut bei,
            &host,
            (MARKS, (x + 2.0, y + 2.0)),
            button,
            Modifiers::empty(),
        );
        let Some(screen) = &bei.screen else {
            unreachable!("the recipe shows")
        };
        assert_eq!(screen.view.mode, Mode::Recipe(1));
        assert_eq!(screen.view.group().recipes, [1]);
    }
    let again = Bookmarks::load(bei_dir("recipe-mark").join("bookmarks.json"));
    assert!(matches!(&again.marks[..], [Mark::Recipe(_), Mark::Item(_)]));
}

#[test]
fn lookup_history_records_and_its_button_shows_it() {
    let host = host();
    let mut bei = bei("lookups");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    assert!(!bei.lookups_displayed(), "off as in JEI");
    assert_eq!(bei.history_button, Area::new(28.0, 214.0, 20.0, 20.0));
    assert_eq!(sprites(&bei, &host, "bei:icons/history_button_disabled"), 1);
    open(&mut bei, &host, "stick", Mode::Making);
    open(&mut bei, &host, "oak_planks", Mode::Using);
    bei.handle(Event::Escape, &host);
    let ids = |bei: &Bei| {
        bei.lookups
            .marks
            .iter()
            .map(|m| m.stack().id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&bei), ["minecraft:oak_planks", "minecraft:stick"]);
    let marks_bottom = bei.marks_grid.slots.bottom();
    let history_button = (HISTORY_BUTTON, middle(bei.history_button));
    tap(
        &mut bei,
        &host,
        history_button,
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(bei.on(Toggles::HISTORY) && bei.lookups_displayed());
    assert!(
        bei.settings.start.contains(Toggles::HISTORY),
        "saved as the option"
    );
    assert!(bei.lookups_grid.nav.y >= bei.marks_grid.background().bottom());
    assert!(bei.marks_grid.slots.bottom() <= marks_bottom);
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    assert!(content.regions.iter().any(|r| r.id == HISTORY));
    assert_eq!(sprites(&bei, &host, "bei:icons/history_button_enabled"), 1);
    // A click on the stick's entry shows its recipes and puts it first again.
    let (x, y) = bei.lookups_grid.cell(1);
    tap(
        &mut bei,
        &host,
        (HISTORY, (x + 2.0, y + 2.0)),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(bei.screen.is_some());
    assert_eq!(ids(&bei)[0], "minecraft:stick");
    // The option starts it; the button saves it there.
    let mut fresh = Bei::new(&bei_dir("lookups"));
    assert_eq!(fresh.lookups.len(), 2, "kept in lookup_history.json");
    fresh.set_settings(Settings {
        start: Toggles::HISTORY,
        ..Settings::default()
    });
    assert!(fresh.on(Toggles::HISTORY));
}

#[test]
fn tabs_name_mods_without_items() {
    let bei = bei("mod-names");
    assert_eq!(bei.namespace_mod_name("minecraft"), "Minecraft");
    assert_eq!(
        bei.namespace_mod_name("melon"),
        "Melon",
        "ModHelper's fallback"
    );
    assert_eq!(bei.namespace_mod_name(""), "");
}

#[test]
fn enter_selects_and_the_arrows_move_over_pages() {
    let host = host();
    let mut bei = bei("keyboard");
    bei.field = Some(5);
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let enter = || {
        Event::FieldKey(FieldKey {
            field: 5,
            key: "key.keyboard.enter".into(),
            modifiers: Modifiers::empty(),
        })
    };
    let actions = bei.handle(enter(), &host);
    assert!(
        matches!(actions.as_slice(), [Action::BlurSearch]),
        "{actions:?}"
    );
    assert_eq!(bei.focused(), Some(0));
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    assert!(
        content
            .keys
            .iter()
            .any(|k| k.key == "key.keyboard.up" && k.when == KeyWhen::Always)
    );
    let lit = content
        .ops
        .iter()
        .position(|op| matches!(op, Op::Sprite(s) if s.sprite == HIGHLIGHT_BACK));
    let hovered = lit
        .and_then(|i| i.checked_sub(1))
        .is_some_and(|i| matches!(content.ops[i], Op::Hover(_)));
    assert!(
        lit.is_some() && !hovered,
        "the selected slot lit without the mouse"
    );
    let press = |bei: &mut Bei, name: &str, modifiers| {
        bei.handle(key(&format!("key.keyboard.{name}"), modifiers, None), &host)
    };
    press(&mut bei, "right", Modifiers::empty());
    assert_eq!(bei.focused(), Some(1));
    press(&mut bei, "left", Modifiers::empty());
    press(&mut bei, "left", Modifiers::empty());
    assert_eq!(bei.focused(), Some(0), "left stops at the row's start");
    for _ in 0..3 {
        press(&mut bei, "tab", Modifiers::empty());
    }
    assert_eq!(bei.focused(), Some(3));
    let actions = press(&mut bei, "tab", Modifiers::empty());
    assert!(
        matches!(actions.as_slice(), [Action::FocusSearch]),
        "past the end: the search"
    );
    assert_eq!(bei.focused(), None);
    // R and Enter look up the selection, not what the mouse is over.
    bei.handle(enter(), &host);
    press(&mut bei, "enter", Modifiers::empty());
    assert_eq!(
        bei.screen.as_ref().map(|s| s.view.stack.id.as_str()),
        Some("minecraft:stick")
    );
    bei.handle(Event::Escape, &host);
    // Two columns of one row: down turns the page, keeping the column.
    bei.list
        .place(Area::new(0.0, 0.0, 48.0, 52.0), 9, Side::Right, 4);
    bei.selected = Some(bei.found[1]);
    press(&mut bei, "down", Modifiers::empty());
    assert_eq!((bei.list.page, bei.focused()), (1, Some(3)));
    press(&mut bei, "down", Modifiers::empty());
    assert_eq!(bei.list.page, 1, "no wrapping");
    press(&mut bei, "up", Modifiers::empty());
    assert_eq!((bei.list.page, bei.focused()), (0, Some(1)));
    let click = click(LIST, (1.0, 1.0), MouseButton::Left, None);
    bei.handle(click, &host);
    assert_eq!(bei.selected, None, "a click ends it");
}
