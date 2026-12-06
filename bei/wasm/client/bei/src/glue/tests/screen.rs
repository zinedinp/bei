//! The recipes screen: opening, turning, placing and going back.

use super::*;

#[test]
fn recipes_screen_opens_turns_and_places() {
    let host = host();
    let mut bei = bei("screen");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    // U on planks over the menu: both recipes.
    bei.handle(
        key(
            "key.keyboard.u",
            Modifiers::empty(),
            Some(stack("oak_planks", 1)),
        ),
        &host,
    );
    let Some(screen) = &bei.screen else {
        unreachable!("planks have uses")
    };
    assert_eq!(screen.view.group().recipes, [0, 1]);
    assert!(bei.beside(&host).is_none(), "the list steps back");
    let Some(over) = bei.over(&host, &host.main_inventory()) else {
        unreachable!()
    };
    assert!(over.modal);
    assert!(over.regions.iter().any(|r| r.id == SCREEN));
    // The table's recipe is in the book: its `+` places it.
    let (bx, by) = screen.button_at(1);
    let actions = bei.handle(
        click(SCREEN, (bx + 1.0, by + 1.0), MouseButton::Left, None),
        &host,
    );
    assert!(matches!(
        actions.first(),
        Some(Action::Place {
            container: 3,
            recipe: 7,
            max: false
        })
    ));
    assert!(bei.screen.is_none(), "back to the menu");
    // Sticks aren't: a ghost in the middle column.
    bei.handle(
        key(
            "key.keyboard.r",
            Modifiers::empty(),
            Some(stack("stick", 1)),
        ),
        &host,
    );
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    let (bx, by) = screen.button_at(0);
    let actions = bei.handle(
        click(SCREEN, (bx + 1.0, by + 1.0), MouseButton::Left, None),
        &host,
    );
    let Some(Action::Ghost {
        container: 3,
        slots,
    }) = actions.first()
    else {
        unreachable!("{actions:?}")
    };
    assert_eq!(slots.iter().map(|s| s.slot).collect::<Vec<_>>(), [2, 5]);
}

#[test]
fn screen_follows_items_back_and_escape() {
    let host = host();
    let mut bei = bei("history");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    // Clicking an item in the screen follows it; Backspace goes back, then closes.
    bei.handle(
        key(
            "key.keyboard.r",
            Modifiers::empty(),
            Some(stack("stick", 1)),
        ),
        &host,
    );
    bei.handle(
        click(
            SCREEN,
            (1.0, 1.0),
            MouseButton::Right,
            Some(stack("oak_planks", 1)),
        ),
        &host,
    );
    bei.handle(
        Event::Scroll(Scroll {
            region: SCREEN,
            x: 1.0,
            y: 1.0,
            lines: -1.0,
        }),
        &host,
    );
    bei.handle(
        key("key.keyboard.backspace", Modifiers::empty(), None),
        &host,
    );
    assert_eq!(
        bei.screen.as_ref().map(|s| s.view.stack.id.as_str()),
        Some("minecraft:stick")
    );
    bei.handle(
        key("key.keyboard.backspace", Modifiers::empty(), None),
        &host,
    );
    assert!(bei.screen.is_none());
    bei.handle(
        key(
            "key.keyboard.r",
            Modifiers::empty(),
            Some(stack("stick", 1)),
        ),
        &host,
    );
    bei.handle(Event::Escape, &host);
    assert!(bei.screen.is_none());
}
