//! The recipes screen: opening, turning, placing, sorting and going back.

use super::*;
use crate::recipes::screen::RecipesScreen;

/// Where the side button `button` (0 the `+`) of the page's recipe `index` is.
fn button(screen: &RecipesScreen, index: usize, button: usize) -> (f32, f32) {
    let Some((i, _)) = screen.shown().into_iter().find(|&(_, r)| r == index) else {
        unreachable!("recipe {index} is on the page")
    };
    let (ox, oy) = screen.recipe_at(i);
    let [x, y, ..] = screen.recipe_box().button(button);
    (ox + x + 1.0, oy + y + 1.0)
}

fn open(bei: &mut Bei, host: &Fake, name: &str, mode: Mode) {
    let key_name = if mode == Mode::Making {
        "key.keyboard.r"
    } else {
        "key.keyboard.u"
    };
    bei.handle(key(key_name, Modifiers::empty(), Some(stack(name, 1))), host);
}

#[test]
fn recipes_screen_opens_turns_and_places() {
    let host = host();
    host.main.borrow_mut()[0] = stack("oak_planks", 64);
    let mut bei = bei("screen");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "oak_planks", Mode::Using);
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
    assert!(
        over.keys.iter().any(|k| k.key == "key.keyboard.e"),
        "the inventory key closes it"
    );
    let sprites: Vec<&str> = over
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Sprite(s) => Some(s.sprite.as_str()),
            _ => None,
        })
        .collect();
    for sprite in [
        "bei:gui_background_v2",
        "bei:single_recipe_background_v2",
        "bei:recipe_options_tab_v2",
        "bei:tab_selected",
        "bei:icons/recipe_transfer",
        "bei:icons/recipe_bookmark",
        "bei:slot",
    ] {
        assert!(sprites.contains(&sprite), "{sprite} in {sprites:?}");
    }
    // The table's recipe is in the book: its `+` places it.
    let at = button(screen, 1, 0);
    let actions = bei.handle(click(SCREEN, at, MouseButton::Left, None), &host);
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
    open(&mut bei, &host, "stick", Mode::Making);
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    let at = button(screen, 0, 0);
    let actions = bei.handle(click(SCREEN, at, MouseButton::Left, None), &host);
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
fn missing_items_keep_the_plus_off() {
    let host = host();
    let mut bei = bei("missing");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "crafting_table", Mode::Making);
    let _ = bei.over(&host, &host.main_inventory());
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    let at = button(screen, 1, 0);
    let actions = bei.handle(click(SCREEN, at, MouseButton::Left, None), &host);
    assert!(actions.is_empty(), "{actions:?}");
    assert!(bei.screen.is_some());
}

#[test]
fn bookmark_and_sort_buttons() {
    let host = host();
    let mut bei = bei("recipe-marks");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "oak_planks", Mode::Using);
    let _ = bei.over(&host, &host.main_inventory());
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    // Its second button bookmarks the table.
    let at = button(screen, 1, 1);
    let actions = bei.handle(click(SCREEN, at, MouseButton::Left, None), &host);
    assert!(matches!(actions.first(), Some(Action::Sound(_))));
    assert_eq!(bei.marks.stacks.len(), 1);
    // Sorting again puts the bookmarked recipe first.
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    let [x, y, ..] = crate::recipes::layout::option(screen.options(), 1);
    bei.handle(click(SCREEN, (x + 1.0, y + 1.0), MouseButton::Left, None), &host);
    assert!(!bei.recipe_sort.craftable);
    let _ = bei.over(&host, &host.main_inventory());
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    assert_eq!(screen.shown()[0].1, 1, "bookmarked first");
}

#[test]
fn screen_follows_items_back_and_closes() {
    let host = host();
    let mut bei = bei("history");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "stick", Mode::Making);
    let inside = bei.screen.as_ref().map_or((0.0, 0.0), |s| {
        let [x, y, w, _] = s.rect;
        (x + w - 3.0, y + 3.0)
    });
    // An item outside the window isn't followed; inside it is.
    let follow = |at| click(SCREEN, at, MouseButton::Right, Some(stack("oak_planks", 1)));
    bei.handle(follow((1.0, 1.0)), &host);
    assert_eq!(
        bei.screen.as_ref().map(|s| s.view.mode),
        Some(Mode::Making)
    );
    bei.handle(follow(inside), &host);
    assert_eq!(bei.screen.as_ref().map(|s| s.view.mode), Some(Mode::Using));
    let backspace = || key("key.keyboard.backspace", Modifiers::empty(), None);
    bei.handle(backspace(), &host);
    assert_eq!(
        bei.screen.as_ref().map(|s| s.view.stack.id.as_str()),
        Some("minecraft:stick")
    );
    bei.handle(backspace(), &host);
    assert!(bei.screen.is_some(), "no history: Backspace does nothing");
    bei.handle(key("key.keyboard.e", Modifiers::empty(), None), &host);
    assert!(bei.screen.is_none(), "the inventory key closes it");
    open(&mut bei, &host, "stick", Mode::Making);
    bei.handle(Event::Escape, &host);
    assert!(bei.screen.is_none());
}

#[test]
fn title_click_shows_every_category() {
    let host = host();
    let mut bei = bei("all");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "stick", Mode::Making);
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    let width = host.width("c");
    let [x, y, ..] = screen.title_text(width);
    bei.handle(click(SCREEN, (x + 1.0, y + 1.0), MouseButton::Left, None), &host);
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    assert_eq!(screen.view.mode, Mode::All);
    assert_eq!(screen.view.group().recipes, [0, 1]);
}
