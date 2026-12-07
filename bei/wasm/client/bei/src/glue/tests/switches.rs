//! The overlay's switches: cheat mode, edit mode and how they are saved.

use super::*;
use crate::list::toggles::Toggles;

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
    let opens = matches!(actions.as_slice(), [Action::Sound(_), Action::OpenConfig]);
    assert!(
        opens && !cheating(&bei),
        "a plain click opens the config: {actions:?}"
    );
    let actions = tap(
        &mut bei,
        &host,
        config,
        MouseButton::Left,
        Modifiers::CONTROL,
    );
    assert!(cheating(&bei), "Control+click toggles cheat mode");
    let saved = actions
        .iter()
        .any(|a| matches!(a, Action::SetConfig("cheat", Value::Text(t)) if t == "give"));
    assert!(saved, "and saves it: {actions:?}");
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
    // In the creative inventory the stack goes on the mouse (`GiveMode.MOUSE_PICKUP`).
    bei.handle(Event::Menu(menu("minecraft:creative")), &host);
    let first = first_slot(&bei);
    let actions = tap(
        &mut bei,
        &host,
        (LIST, first),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(
        matches!(&actions[..], [Action::Give(Give::Carry(stack))] if stack.count == 1),
        "{actions:?}"
    );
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
    // The edit mode key flips it and saves it.
    let mut settings = bei.settings.clone();
    settings.keys.toggle_edit_mode = "key.keyboard.k".to_owned();
    bei.set_settings(settings);
    let actions = bei.handle(key("key.keyboard.k", Modifiers::empty(), None), &host);
    assert!(bei.hidden.editing && bei.settings.start.contains(Toggles::EDIT_MODE));
    let saved = actions
        .iter()
        .any(|a| matches!(a, Action::SetConfig("edit_mode", Value::Boolean(true))));
    assert!(saved, "{actions:?}");
}
