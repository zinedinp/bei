//! The list and bookmarks: clicks, cheat mode, edit mode, drags and highlights.

use super::*;

#[test]
fn list_clicks_cheat_edit_and_bookmark() {
    let mut host = host();
    let mut bei = bei("clicks");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let (x, y) = bei.list.cell(0);
    let first = (x + 2.0, y + 2.0);
    bei.handle(click(LIST, first, MouseButton::Left, None), &host);
    assert_eq!(
        bei.screen.as_ref().map(|s| s.view.stack.id.as_str()),
        Some("minecraft:stick")
    );
    bei.screen = None;
    bei.settings.cheat = CheatMode::Give;
    host.give = true;
    let actions = bei.handle(click(LIST, first, MouseButton::Right, None), &host);
    assert!(
        matches!(&actions[0], Action::Give(Give::Command(c)) if c == "give @s minecraft:stick 1")
    );
    host.creative = true;
    bei.entries[0].max_stack = 16;
    let actions = bei.handle(click(LIST, first, MouseButton::Left, None), &host);
    assert!(
        matches!(
            &actions[0],
            Action::Give(Give::CreativeSlot { slot: 36, stack }) if stack.count == 16
        ),
        "a left click gives a full stack"
    );
    bei.handle(click(EDIT, (0.0, 0.0), MouseButton::Left, None), &host);
    assert!(bei.hidden.editing);
    bei.handle(click(LIST, first, MouseButton::Left, None), &host);
    assert!(bei.hidden.hides(&stack("stick", 1)));
    assert_eq!(bei.found.len(), 4, "edit mode still lists it");
    bei.handle(click(EDIT, (0.0, 0.0), MouseButton::Left, None), &host);
    assert_eq!(bei.found.len(), 3, "hidden now");
    bei.handle(
        key(
            "key.keyboard.a",
            Modifiers::empty(),
            Some(stack("stone", 1)),
        ),
        &host,
    );
    assert_eq!(bei.marks.stacks.len(), 1);
    bei.handle(key("key.keyboard.o", Modifiers::CONTROL, None), &host);
    let Some(hidden) = bei.beside(&host) else {
        unreachable!("the toggle key stays")
    };
    assert!(hidden.ops.is_empty() && hidden.keys.len() == 1);
}

fn release(region: Option<u32>, (x, y): (f32, f32), button: MouseButton) -> Event {
    Event::Release(Release {
        region,
        x,
        y,
        button,
    })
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
    assert_eq!(
        ids(&bei),
        ["minecraft:oak_planks", "minecraft:stick", "minecraft:stone"]
    );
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
        ["minecraft:stick", "minecraft:stone", "minecraft:oak_planks"]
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
    bei.handle(click(MARKS, cell(&bei, 2), MouseButton::Right, None), &host);
    bei.handle(
        release(Some(MARKS), cell(&bei, 2), MouseButton::Right),
        &host,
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
    let slots = content
        .regions
        .iter()
        .filter(|r| r.id == LIST && r.hover == Some(SLOT_HOVER))
        .count();
    assert_eq!(slots, 4, "one highlight per listed stack");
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
