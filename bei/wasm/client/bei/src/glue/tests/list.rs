//! The list and bookmarks: clicks, cheat mode, edit mode, drags, buttons and highlights.

use super::*;
use crate::list::toggles::Toggles;

fn release(region: Option<u32>, (x, y): (f32, f32), button: MouseButton) -> Event {
    Event::Release(Release {
        region,
        x,
        y,
        button,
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

fn first_slot(bei: &Bei) -> (f32, f32) {
    let (x, y) = bei.list.cell(0);
    (x + 2.0, y + 2.0)
}

fn middle(area: Area) -> (f32, f32) {
    (area.x + area.w / 2.0, area.y + area.h / 2.0)
}

#[test]
fn list_clicks_act_on_release() {
    let host = host();
    let mut bei = bei("clicks");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let first = first_slot(&bei);
    bei.handle(click(LIST, first, MouseButton::Left, None), &host);
    assert!(bei.screen.is_none(), "nothing on the press");
    bei.handle(release(None, (0.0, 0.0), MouseButton::Left), &host);
    assert!(bei.screen.is_none(), "let go elsewhere: nothing");
    tap(
        &mut bei,
        &host,
        (LIST, first),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert_eq!(
        bei.screen.as_ref().map(|s| s.view.stack.id.as_str()),
        Some("minecraft:stick")
    );
}

#[test]
fn cheat_mode_from_the_config_button() {
    let mut host = host();
    let mut bei = bei("cheat");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let first = first_slot(&bei);
    let config = (CONFIG, middle(bei.config_rect));
    let actions = tap(
        &mut bei,
        &host,
        config,
        MouseButton::Left,
        Modifiers::empty(),
    );
    let cheating = |bei: &Bei| bei.on(Toggles::CHEATING);
    assert!(matches!(actions.as_slice(), [Action::Sound(_)]) && !cheating(&bei));
    tap(
        &mut bei,
        &host,
        config,
        MouseButton::Left,
        Modifiers::CONTROL,
    );
    assert!(cheating(&bei), "Control+click toggles cheat mode");
    host.give = true;
    let actions = tap(
        &mut bei,
        &host,
        (LIST, first),
        MouseButton::Right,
        Modifiers::empty(),
    );
    assert!(
        matches!(&actions[0], Action::Give(Give::Command(c)) if c == "give @s minecraft:stick 1")
    );
    host.creative = true;
    bei.entries[0].max_stack = 16;
    let actions = tap(
        &mut bei,
        &host,
        (LIST, first),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(matches!(
        &actions[0],
        Action::Give(Give::CreativeSlot { slot: 36, stack }) if stack.count == 1
    ));
    for (button, modifiers) in [
        (MouseButton::Left, Modifiers::SHIFT),
        (MouseButton::Middle, Modifiers::empty()),
    ] {
        let actions = tap(&mut bei, &host, (LIST, first), button, modifiers);
        assert!(
            matches!(&actions[0], Action::Give(Give::CreativeSlot { stack, .. }) if stack.count == 16),
            "a stack with {button:?}"
        );
    }
    let mut settings = bei.settings.clone();
    settings.cheat = CheatMode::Give;
    bei.set_settings(settings.clone());
    assert!(cheating(&bei));
    settings.columns = 5;
    bei.toggles.set(Toggles::CHEATING, false);
    bei.set_settings(settings);
    assert!(!cheating(&bei), "other options leave the toggle alone");
}

#[test]
fn edit_mode_hides_with_control() {
    let host = host();
    let mut bei = bei("edit");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let first = first_slot(&bei);
    let mut settings = bei.settings.clone();
    settings.start = Toggles::EDIT_MODE;
    bei.set_settings(settings);
    assert!(bei.hidden.editing);
    tap(
        &mut bei,
        &host,
        (LIST, first),
        MouseButton::Left,
        Modifiers::CONTROL,
    );
    assert!(bei.hidden.modes(&stack("stick", 1)).single);
    assert!(bei.screen.is_none());
    tap(
        &mut bei,
        &host,
        (LIST, first),
        MouseButton::Right,
        Modifiers::CONTROL,
    );
    assert!(bei.hidden.modes(&stack("stick", 1)).wildcard);
    assert_eq!(bei.found.len(), 4, "edit mode still lists it");
    let Some(content) = bei.beside(&host) else {
        unreachable!("the list shows")
    };
    let washes: Vec<u32> = content
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Fill(f) if Area::of(&f.rect).h < 9.0 && Area::of(&f.rect).w < 17.0 => Some(f.color),
            _ => None,
        })
        .collect();
    assert_eq!(washes, [0xDDFF_A500, 0xDDFF_0000], "wildcard over single");
    let Some(Op::Item(item)) = content.ops.iter().find(|op| matches!(op, Op::Item(_))) else {
        unreachable!("items are listed")
    };
    assert_eq!(
        item.extra.len(),
        5,
        "mod name, a gap and the edit mode lines"
    );
    tap(
        &mut bei,
        &host,
        (LIST, first),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(bei.screen.is_some(), "a plain click still shows recipes");
    bei.screen = None;
    let mut settings = bei.settings.clone();
    settings.start = Toggles::NONE;
    bei.set_settings(settings);
    bei.handle(Event::Tick, &host);
    assert_eq!(bei.found.len(), 3, "hidden now");
}

#[test]
fn page_buttons_wheel_and_anchor() {
    let host = host();
    let mut bei = bei("pages");
    let many: Vec<Entry> = (0..40).map(|i| entry(&format!("item_{i}"))).collect();
    bei.set_entries(many);
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    assert_eq!(
        (bei.list.per_page(), bei.list.pages(40)),
        (42, 1),
        "shrunk to 7 rows"
    );
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    let disabled = content
        .ops
        .iter()
        .filter(|op| matches!(op, Op::Sprite(s) if s.sprite == "bei:button_disabled_v2"))
        .count();
    assert_eq!(disabled, 2, "one page: both buttons inactive");
    let text = content.ops.iter().find_map(|op| match op {
        Op::Text(t) => Some(t.text.clone()),
        _ => None,
    });
    assert_eq!(text.as_deref(), Some("1/1"));
    let many: Vec<Entry> = (0..130).map(|i| entry(&format!("item_{i}"))).collect();
    bei.set_entries(many);
    bei.handle(Event::Tick, &host);
    assert_eq!(bei.list.pages(130), 3);
    let [back, next] = bei.list.buttons();
    let actions = tap(
        &mut bei,
        &host,
        (LIST, middle(next)),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert_eq!(
        (bei.list.page, actions.len()),
        (1, 1),
        "turned, with a click"
    );
    tap(
        &mut bei,
        &host,
        (LIST, middle(back)),
        MouseButton::Left,
        Modifiers::empty(),
    );
    tap(
        &mut bei,
        &host,
        (LIST, middle(back)),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert_eq!(bei.list.page, 2, "wraps");
    bei.handle(
        Event::Scroll(Scroll {
            region: LIST,
            x: 0.0,
            y: 0.0,
            lines: -1.0,
        }),
        &host,
    );
    assert_eq!(bei.list.page, 0);
    // Page 2 starts with item_60: a search that keeps it keeps its page.
    bei.list.page = 1;
    bei.field = Some(5);
    let search = |bei: &mut Bei, value: &str| {
        bei.handle(
            Event::FieldChanged(FieldChanged {
                field: 5,
                value: value.into(),
            }),
            &host,
        );
    };
    search(&mut bei, "item");
    assert_eq!(bei.list.page, 1);
    search(&mut bei, "item 1");
    assert_eq!(bei.list.page, 0, "item_60 is gone");
    bei.list.page = 1;
    search(&mut bei, "");
    assert_eq!(bei.list.page, 0, "a cleared search starts over");
}

#[test]
fn nothing_found_or_waiting_hides_the_list_not_the_search() {
    let host = host();
    let mut bei = bei("empty");
    bei.field = Some(5);
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    bei.handle(
        Event::FieldChanged(FieldChanged {
            field: 5,
            value: "zzz".into(),
        }),
        &host,
    );
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    assert!(!content.regions.iter().any(|r| r.id == LIST));
    assert!(content.ops.iter().any(|op| matches!(op, Op::Field(_))));
    let config = (CONFIG, middle(bei.config_rect));
    bei.handle(
        Event::FieldChanged(FieldChanged {
            field: 5,
            value: String::new(),
        }),
        &host,
    );
    tap(
        &mut bei,
        &host,
        config,
        MouseButton::Right,
        Modifiers::CONTROL,
    );
    assert!(
        bei.waiting() && !bei.list_shown(),
        "Control+right-click: wait for a search"
    );
}

#[test]
fn bookmarks_append_and_the_button_hides_them() {
    let host = host();
    let mut bei = bei("marks");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let button = (BOOKMARK_BUTTON, middle(bei.marks_button));
    tap(
        &mut bei,
        &host,
        button,
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(!bei.on(Toggles::BOOKMARKS), "nothing to show");
    for id in ["stone", "stick"] {
        bei.handle(
            key("key.keyboard.a", Modifiers::empty(), Some(stack(id, 1))),
            &host,
        );
    }
    assert_eq!(
        bei.marks.stacks[1].id, "minecraft:stick",
        "added at the end"
    );
    assert!(bei.marks_displayed());
    tap(
        &mut bei,
        &host,
        button,
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(!bei.marks_displayed());
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    assert!(
        content.ops.iter().any(
            |op| matches!(op, Op::Sprite(s) if s.sprite == "bei:icons/bookmark_button_disabled")
        )
    );
    bei.handle(key("key.keyboard.o", Modifiers::CONTROL, None), &host);
    let Some(hidden) = bei.beside(&host) else {
        unreachable!("the toggle key and the buttons stay")
    };
    assert!(
        !hidden
            .ops
            .iter()
            .any(|op| matches!(op, Op::Item(_) | Op::Field(_)))
    );
    assert_eq!(hidden.keys.len(), 1);
    let config_lines = hidden.ops.iter().find_map(|op| match op {
        Op::Tooltip(t) if Area::of(&t.rect) == bei.config_rect => Some(t.lines.len()),
        _ => None,
    });
    assert_eq!(config_lines, Some(3), "title, hidden, how to show");
}

#[test]
fn bookmarks_drag_or_show_on_release() {
    let host = host();
    let mut bei = bei("drag");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    for id in ["stone", "stick", "oak_planks"] {
        bei.handle(
            key("key.keyboard.a", Modifiers::empty(), Some(stack(id, 1))),
            &host,
        );
    }
    let ids = |bei: &Bei| {
        bei.marks
            .stacks
            .iter()
            .map(|s| s.id.clone())
            .collect::<Vec<_>>()
    };
    let cell = |bei: &Bei, i: usize| {
        let (x, y) = bei.marks_grid.cell(i);
        (x + 2.0, y + 2.0)
    };
    // Dragged from the first slot onto the third.
    bei.handle(click(MARKS, cell(&bei, 0), MouseButton::Left, None), &host);
    assert!(bei.screen.is_none(), "nothing shows on the press");
    bei.handle(
        release(Some(MARKS), cell(&bei, 2), MouseButton::Left),
        &host,
    );
    assert_eq!(
        ids(&bei),
        ["minecraft:stick", "minecraft:oak_planks", "minecraft:stone"]
    );
    assert_eq!(
        Bookmarks::load(bei_dir("drag").join("bookmarks.json"))
            .stacks
            .len(),
        3
    );
    // Let go outside: nothing moves.
    bei.handle(click(MARKS, cell(&bei, 0), MouseButton::Left, None), &host);
    bei.handle(release(None, (400.0, 10.0), MouseButton::Left), &host);
    assert_eq!(ids(&bei)[0], "minecraft:stick");
    // A click in place shows the uses on a right click.
    let planks = cell(&bei, 1);
    tap(
        &mut bei,
        &host,
        (MARKS, planks),
        MouseButton::Right,
        Modifiers::empty(),
    );
    let Some(screen) = &bei.screen else {
        unreachable!("planks have uses")
    };
    assert_eq!(screen.view.mode, Mode::Using);
}

#[test]
fn hover_regions_mod_names_and_stock() {
    let host = host();
    let mut bei = bei("hover");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let Some(content) = bei.beside(&host) else {
        unreachable!("the list shows")
    };
    let slots: Vec<&pumpkin_mod_client::panel::Region> = content
        .regions
        .iter()
        .filter(|r| r.id == LIST && r.hover == Some(SLOT_HIGHLIGHT))
        .collect();
    assert_eq!(slots.len(), 4, "one highlight per listed stack");
    assert_eq!(slots[0].rect.width, 18.0, "the whole slot, as JEI's");
    assert_eq!(
        content.regions[0].hover, None,
        "the area itself, first: slots win"
    );
    let Some(Op::Item(item)) = content.ops.iter().find(|op| matches!(op, Op::Item(_))) else {
        unreachable!("items are listed")
    };
    assert_eq!(item.extra, ["§9§oMinecraft"]);
    // The grid's planks count for the recipe; the result slot doesn't.
    let mut slots = vec![stack("air", 0); 46];
    slots[0] = stack("stick", 64);
    slots[5] = stack("oak_planks", 2);
    let stock = bei.stock(Vec::new(), &slots);
    assert_eq!(stock.iter().filter(|s| s.count > 0).count(), 1);
    bei.handle(
        key(
            "key.keyboard.r",
            Modifiers::empty(),
            Some(stack("stick", 1)),
        ),
        &host,
    );
    let Some(over) = bei.over(&host, &stock) else {
        unreachable!("sticks have a recipe")
    };
    let washed = over
        .ops
        .iter()
        .any(|op| matches!(op, Op::Fill(f) if f.color == 0x66FF_0000));
    assert!(!washed, "two planks in the grid make sticks");
    let Some(over) = bei.over(&host, &[]) else {
        unreachable!()
    };
    assert!(
        over.ops
            .iter()
            .any(|op| matches!(op, Op::Fill(f) if f.color == 0x66FF_0000))
    );
    assert!(
        over.regions
            .iter()
            .any(|r| r.id == SCREEN && r.hover == Some(BUTTON_HOVER))
    );
}
