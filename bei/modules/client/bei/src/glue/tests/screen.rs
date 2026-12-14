//! The recipes screen: opening, turning, placing, sorting and going back.

use super::*;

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
    let actions = press(&mut bei, &host, (at, MouseButton::Left, None));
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
    let actions = press(&mut bei, &host, (at, MouseButton::Left, None));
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
    let actions = press(&mut bei, &host, (at, MouseButton::Left, None));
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
    let actions = press(&mut bei, &host, (at, MouseButton::Left, None));
    assert!(matches!(actions.first(), Some(Action::Sound(_))));
    assert_eq!(bei.marks.len(), 1);
    // Sorting again puts the bookmarked recipe first.
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    let [x, y, ..] = crate::recipes::layout::option(screen.options(), 1);
    let actions = press(
        &mut bei,
        &host,
        ((x + 1.0, y + 1.0), MouseButton::Left, None),
    );
    assert!(!bei.settings.sort.craftable);
    let saved = actions.iter().any(|a| {
        matches!(
            a,
            Action::SetConfig("recipe_sort_craftable", Value::Boolean(false))
        )
    });
    assert!(saved, "{actions:?}");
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
    let follow = |at| (at, MouseButton::Right, Some(stack("oak_planks", 1)));
    press(&mut bei, &host, follow((1.0, 1.0)));
    assert_eq!(bei.screen.as_ref().map(|s| s.view.mode), Some(Mode::Making));
    press(&mut bei, &host, follow(inside));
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
    press(
        &mut bei,
        &host,
        ((x + 1.0, y + 1.0), MouseButton::Left, None),
    );
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    assert_eq!(screen.view.mode, Mode::All);
    assert_eq!(screen.view.group().recipes, [0, 1]);
}

#[test]
fn shift_wheel_turns_categories_and_the_bound_key_closes() {
    let mut host = host();
    let mut bei = bei("wheel");
    let crafting = r#"{"title": "c", "icon": "crafting_table", "recipe_types": ["crafting"], "width": 116, "height": 54,
        "slots": [{"role": "input", "x": 1, "y": 1, "grid": [3, 3]}, {"role": "output", "x": 95, "y": 19}]}"#;
    let smelting = r#"{"title": "s", "icon": "stone", "recipe_types": ["smelting"], "width": 82, "height": 54,
        "slots": [{"role": "input", "x": 1, "y": 1}, {"role": "output", "x": 61, "y": 19}]}"#;
    bei.categories =
        Categories::parse([("bei:crafting", crafting), ("bei:smelting", smelting)], []).0;
    let mut recipes: Vec<Recipe> = (0..bei.index.len())
        .filter_map(|i| bei.index.get(i).cloned())
        .collect();
    recipes.push(Recipe::new(
        "minecraft:smelting",
        vec![Slot::of(vec![stack("oak_planks", 1)])],
        vec![Slot::of(vec![stack("stone", 1)])],
    ));
    bei.index = RecipeIndex::new(recipes);
    host.inventory = "key.keyboard.i";
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "oak_planks", Mode::Using);
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    let [x, y, ..] = screen.rect;
    let category = |bei: &Bei| bei.screen.as_ref().map(|s| s.view.category);
    let wheel = |modifiers| {
        Event::Scroll(Scroll {
            region: SCREEN,
            x: x + 4.0,
            y: y + 4.0,
            lines: 1.0,
            modifiers,
        })
    };
    bei.handle(wheel(Modifiers::empty()), &host);
    assert_eq!(category(&bei), Some(0), "the wheel alone turns pages");
    bei.handle(wheel(Modifiers::SHIFT), &host);
    assert_eq!(category(&bei), Some(1), "up is back, wrapping around");
    let Some(over) = bei.over(&host, &[]) else {
        unreachable!()
    };
    assert!(over.hides_menu, "the menu hides behind the screen");
    assert!(over.keys.iter().any(|k| k.key == "key.keyboard.i"));
    bei.handle(key("key.keyboard.e", Modifiers::empty(), None), &host);
    assert!(bei.screen.is_some(), "E isn't the inventory key any more");
    bei.handle(key("key.keyboard.i", Modifiers::empty(), None), &host);
    assert!(bei.screen.is_none(), "the bound key closes it");
}

#[test]
fn the_screen_groups_its_parts_for_the_keys() {
    let host = host();
    host.main.borrow_mut()[0] = stack("oak_planks", 64);
    let mut bei = bei("screen_nav");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "oak_planks", Mode::Using);
    let Some(over) = bei.over(&host, &host.main_inventory()) else {
        unreachable!()
    };
    let screen = over.regions.iter().find(|r| r.id == SCREEN);
    assert!(
        screen.is_some_and(|r| r.nav_skip),
        "the whole window is no stop"
    );
    let groups: std::collections::BTreeSet<&str> = over
        .regions
        .iter()
        .filter(|r| !r.nav_skip)
        .filter_map(|r| r.nav.as_ref().map(|n| n.name.as_str()))
        .collect();
    for (name, _) in [
        crate::ui::nav::TABS,
        crate::ui::nav::ARROWS,
        crate::ui::nav::RECIPES,
        crate::ui::nav::OPTIONS,
    ] {
        assert!(groups.contains(name), "{name} in {groups:?}");
    }
    assert!(
        over.regions.iter().all(|r| r.nav_skip || r.nav.is_some()),
        "every stop has its group"
    );
}
