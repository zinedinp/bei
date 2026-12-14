//! The list and bookmarks: clicks, pages, drags, buttons and highlights.

use super::*;
use crate::list::toggles::Toggles;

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
            modifiers: Modifiers::empty(),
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
        bei.marks.stack(1).map(|s| s.id.as_str()),
        Some("minecraft:stick"),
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
            .marks
            .iter()
            .map(|m| m.stack().id.clone())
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
        Bookmarks::load(bei_dir("drag").join("bookmarks.json")).len(),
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
        .filter(|r| group(r.id) == LIST && r.id != LIST && Area::of(&r.rect).w < 19.0)
        .collect();
    assert_eq!(
        slots.len(),
        4,
        "a region per listed stack, the whole slot as JEI's"
    );
    assert!(
        content.regions.iter().all(|r| r.hover.is_none()),
        "hover ops, no washes"
    );
    assert_eq!(
        content.regions[0].id, LIST,
        "the area itself first: slots win"
    );
    let backs: Vec<u32> = content
        .ops
        .windows(2)
        .filter_map(|w| match w {
            [Op::Hover(h), Op::Sprite(s)] if s.sprite == HIGHLIGHT_BACK => Some(h.region),
            _ => None,
        })
        .collect();
    assert_eq!(
        backs,
        slots.iter().map(|r| r.id).collect::<Vec<_>>(),
        "each lit by its own slot"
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
    let lit = over
        .ops
        .iter()
        .any(|op| matches!(op, Op::Sprite(s) if s.sprite == "bei:button_highlight_v2"));
    assert!(lit, "active buttons light up under the mouse");
}

#[test]
fn the_keys_find_the_slots_and_pass_the_gaps() {
    let host = host();
    let mut bei = bei("nav");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let Some(content) = bei.beside(&host) else {
        unreachable!("the list shows")
    };
    let area = content.regions.iter().find(|r| r.id == LIST);
    assert!(
        area.is_some_and(|r| r.nav_skip && r.nav.is_none()),
        "the wheel's area is no stop for the keys"
    );
    let slots: Vec<_> = content
        .regions
        .iter()
        .filter(|r| group(r.id) == LIST && r.id != LIST)
        .collect();
    assert!(!slots.is_empty());
    assert!(
        slots
            .iter()
            .all(|r| !r.nav_skip && nav(r) == Some(crate::ui::nav::LIST)),
        "slots and page arrows are one group"
    );
    let config = content.regions.iter().find(|r| r.id == CONFIG);
    assert!(config.is_some_and(|r| nav(r) == Some(crate::ui::nav::BUTTONS)));
}

/// A region's navigation group and order.
fn nav(region: &pumpkin_mod_client::panel::Region) -> Option<(&str, i32)> {
    region.nav.as_ref().map(|n| (n.name.as_str(), n.order))
}
