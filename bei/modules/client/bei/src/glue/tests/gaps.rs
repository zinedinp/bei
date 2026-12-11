//! The JEI features after the first release: recipe bookmark transfer, the
//! bookmark key, catalysts, click areas, copying ids, deleting the carried
//! stack, fluids and the slot tooltips.

use pumpkin_mod_client::catalog::FluidEntry;

use super::*;
use crate::bookmarks::{Mark, RecipeMark};
use crate::glue::events::CLICK_AREA;
use crate::ingredient::Ingredient;
use crate::list::toggles::Toggles;
use crate::recipes::category_view::slot_tips;

fn fluid(id: &str, color: u32) -> FluidEntry {
    let (namespace, path) = crate::stacks::split_id(id);
    FluidEntry {
        id: id.to_owned(),
        name: path.to_owned(),
        namespace: namespace.to_owned(),
        path: path.to_owned(),
        mod_name: "Minecraft".to_owned(),
        tags: vec![format!("minecraft:{path}")],
        color,
        bucket: Some(stack(&format!("{path}_bucket"), 1)),
    }
}

fn texts(content: &pumpkin_mod_client::panel::Content) -> Vec<String> {
    content
        .ops
        .iter()
        .flat_map(|op| match op {
            Op::Item(i) => i.extra.clone(),
            Op::Cycle(c) => c.extra.clone(),
            Op::Fluid(f) => f.extra.clone(),
            Op::Tooltip(t) => t.lines.clone(),
            _ => Vec::new(),
        })
        .collect()
}

#[test]
fn control_click_on_a_recipe_bookmark_moves_it_in() {
    let host = host();
    host.main.borrow_mut()[0] = stack("oak_planks", 4);
    let mut bei = bei("mark-transfer");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    for recipe in [1, 0] {
        let Some(mark) = bei.index.get(recipe).and_then(RecipeMark::of) else {
            unreachable!("recipes have outputs")
        };
        let _ = bei.marks.toggle(Mark::Recipe(mark));
    }
    bei.marks_changed();
    bei.place();
    let cell = |bei: &Bei, i| {
        let (x, y) = bei.marks_grid.cell(i);
        (x + 2.0, y + 2.0)
    };
    let (table, sticks) = (cell(&bei, 0), cell(&bei, 1));
    let shift = Modifiers::CONTROL | Modifiers::SHIFT;
    let actions = tap(&mut bei, &host, (MARKS, table), MouseButton::Left, shift);
    assert!(
        matches!(
            actions.first(),
            Some(Action::Place {
                container: 3,
                recipe: 7,
                max: true
            })
        ),
        "{actions:?}"
    );
    assert!(bei.screen.is_none(), "no recipe screen");
    let actions = tap(
        &mut bei,
        &host,
        (MARKS, sticks),
        MouseButton::Left,
        Modifiers::CONTROL,
    );
    assert!(matches!(actions.first(), Some(Action::Ghost { .. })));
    // A menu that doesn't make it: the recipe shows instead.
    bei.handle(Event::Menu(menu("minecraft:furnace")), &host);
    let table = cell(&bei, 0);
    let actions = tap(
        &mut bei,
        &host,
        (MARKS, table),
        MouseButton::Left,
        Modifiers::CONTROL,
    );
    assert!(actions.is_empty());
    assert!(matches!(
        bei.screen.as_ref().map(|s| s.view.mode),
        Some(Mode::Recipe(1))
    ));
}

#[test]
fn the_bookmark_key_shows_and_hides_them() {
    let host = host();
    let mut bei = bei("mark-key");
    bei.settings.keys.toggle_bookmarks = "key.keyboard.b".into();
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let b = || key("key.keyboard.b", Modifiers::empty(), None);
    bei.handle(b(), &host);
    assert!(!bei.on(Toggles::BOOKMARKS), "nothing to show yet");
    bei.handle(
        key(
            "key.keyboard.a",
            Modifiers::empty(),
            Some(stack("stone", 1)),
        ),
        &host,
    );
    assert!(bei.marks_displayed());
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    assert!(content.keys.iter().any(|k| k.key == "key.keyboard.b"));
    bei.handle(b(), &host);
    assert!(!bei.marks_displayed());
    bei.handle(b(), &host);
    assert!(bei.marks_displayed());
}

#[test]
fn a_catalyst_shows_its_category_alone() {
    let host = host();
    let mut bei = bei("catalyst");
    let crafting = r#"{"title": "c", "icon": "crafting_table", "recipe_types": ["crafting"], "width": 116, "height": 54,
        "slots": [{"role": "input", "x": 1, "y": 1, "grid": [3, 3]}, {"role": "output", "x": 95, "y": 19}]}"#;
    let catalyst = r#"{"category": "bei:crafting", "items": ["crafting_table"]}"#;
    bei.categories = Categories::parse([("bei:crafting", crafting)], [("bei:c", catalyst)]).0;
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    open(&mut bei, &host, "stick", Mode::Making);
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    assert_eq!(screen.view.group().recipes, [0]);
    let Some((tab, per_column)) = screen.catalysts(1) else {
        unreachable!("one catalyst")
    };
    let (x, y) = crate::recipes::layout::catalyst(tab, per_column, 0);
    let table = Some(stack("crafting_table", 1));
    press(
        &mut bei,
        &host,
        ((x + 2.0, y + 2.0), MouseButton::Left, table),
    );
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    assert_eq!(screen.view.mode, Mode::Categories);
    assert_eq!(screen.view.groups.len(), 1);
    assert_eq!(screen.view.group().recipes, [0, 1], "every crafting recipe");
    bei.handle(
        key("key.keyboard.backspace", Modifiers::empty(), None),
        &host,
    );
    assert_eq!(bei.screen.as_ref().map(|s| s.view.mode), Some(Mode::Making));
}

#[test]
fn click_areas_show_their_recipes() {
    let host = host();
    let mut bei = bei("click-area");
    let layout = r#"{"menu": "crafting", "grid": {"width": 3, "height": 3, "first_slot": 1}, "result": 0,
        "inventory": {"first_slot": 10}, "recipe_types": ["crafting"],
        "click_areas": [{"x": 88, "y": 32, "width": 28, "height": 23}]}"#;
    bei.layouts = Layouts::parse([("bei", "bei:crafting", layout)]).0;
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let [(area, types)] = bei.click_areas.as_slice() else {
        unreachable!("one area")
    };
    // The menu box starts at 125, 37.
    assert_eq!(*area, Area::new(213.0, 69.0, 28.0, 23.0));
    assert_eq!(types, &["minecraft:crafting"]);
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    assert!(
        content
            .regions
            .iter()
            .any(|r| group(r.id) == CLICK_AREA && Area::of(&r.rect) == *area)
    );
    assert!(texts(&content).contains(&"bei.tooltip.show.recipes".to_owned()));
    let at = middle(*area);
    let actions = tap(
        &mut bei,
        &host,
        (CLICK_AREA, at),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(matches!(actions.as_slice(), [Action::Sound(_)]));
    let Some(screen) = &bei.screen else {
        unreachable!("the crafting recipes")
    };
    assert_eq!(screen.view.mode, Mode::Categories);
    assert_eq!(screen.view.group().recipes, [0, 1]);
    bei.handle(Event::Menu(menu("minecraft:furnace")), &host);
    assert!(bei.click_areas.is_empty(), "no layout, no areas");
}

#[test]
fn control_c_copies_the_id() {
    let host = host();
    let mut bei = bei("copy");
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    assert!(
        content
            .keys
            .iter()
            .any(|k| k.key == "key.keyboard.c" && k.control && k.when == KeyWhen::OverItem)
    );
    let actions = bei.handle(
        key(
            "key.keyboard.c",
            Modifiers::CONTROL,
            Some(stack("stick", 1)),
        ),
        &host,
    );
    assert!(
        matches!(actions.first(), Some(Action::Clipboard(id)) if id == "minecraft:stick"),
        "{actions:?}"
    );
    let plain = bei.handle(
        key(
            "key.keyboard.c",
            Modifiers::empty(),
            Some(stack("stick", 1)),
        ),
        &host,
    );
    assert!(plain.is_empty(), "only with Control");
}

#[test]
fn cheat_clicks_on_the_list_delete_the_carried_stack() {
    let host = Fake {
        creative: true,
        ..host()
    };
    let mut bei = bei("delete");
    bei.handle(Event::Menu(menu("minecraft:creative")), &host);
    let first = first_slot(&bei);
    *host.carried.borrow_mut() = Some(stack("dirt", 5));
    let actions = bei.handle(click(LIST, first, MouseButton::Left, None), &host);
    assert!(actions.is_empty(), "not in cheat mode");
    bei.handle(release(Some(LIST), first, MouseButton::Left), &host);
    bei.screen = None;
    bei.toggles.set(Toggles::CHEATING, true);
    let actions = bei.handle(click(LIST, first, MouseButton::Left, None), &host);
    assert!(matches!(actions.as_slice(), [Action::ClearCarried]));
    let actions = bei.handle(release(Some(LIST), first, MouseButton::Left), &host);
    assert!(actions.is_empty(), "nothing given on the release");
    *host.carried.borrow_mut() = None;
    let actions = tap(
        &mut bei,
        &host,
        (LIST, first),
        MouseButton::Left,
        Modifiers::empty(),
    );
    assert!(matches!(
        actions.first(),
        Some(Action::Give(Give::Carry(_)))
    ));
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    *host.carried.borrow_mut() = Some(stack("dirt", 5));
    let actions = bei.handle(
        click(LIST, first_slot(&bei), MouseButton::Left, None),
        &host,
    );
    assert!(actions.is_empty(), "only the creative menu deletes");
}

#[test]
fn fluids_list_search_and_look_up() {
    let host = host();
    let mut bei = bei("fluids");
    bei.set_fluids(vec![
        fluid("minecraft:water", 0x3F_76E4),
        fluid("minecraft:lava", 0xD4_5A12),
    ]);
    // A slot of the fluid alone (a bucket slot draws the bucket instead).
    let water = Slot::of_fluid("minecraft:water");
    let mut mud = Recipe::new(
        "minecraft:crafting",
        vec![water, Slot::of(vec![stack("oak_planks", 1)])],
        vec![Slot::of(vec![stack("stone", 1)])],
    );
    mud.placeable = true;
    let mut recipes: Vec<Recipe> = (0..2).filter_map(|i| bei.index.get(i).cloned()).collect();
    recipes.push(mud);
    bei.index = RecipeIndex::new(recipes);
    bei.field = Some(5);
    bei.advanced = true;
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    assert_eq!(bei.found.len(), 6, "four items, then two fluids");
    let water_at = 4;
    assert!(
        matches!(bei.listed_ingredient(water_at), Some(Ingredient::Fluid(f)) if f == "minecraft:water")
    );
    let Some(content) = bei.beside(&host) else {
        unreachable!()
    };
    let fluids: Vec<&pumpkin_mod_client::panel::FluidOp> = content
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Fluid(f) => Some(f),
            _ => None,
        })
        .collect();
    assert_eq!(fluids.len(), 2);
    assert_eq!(fluids[0].extra, ["§8minecraft:water"], "the id with F3+H");
    let search = |bei: &mut Bei, text: &str| {
        bei.handle(
            Event::FieldChanged(FieldChanged {
                field: 5,
                value: text.into(),
            }),
            &host,
        );
        (0..bei.found.len())
            .filter_map(|i| bei.listed_ingredient(i).map(|i| i.id().to_owned()))
            .collect::<Vec<_>>()
    };
    assert_eq!(search(&mut bei, "wat"), ["minecraft:water"]);
    assert_eq!(search(&mut bei, "^orange"), ["minecraft:lava"]);
    assert_eq!(search(&mut bei, "#minecraft:lava"), ["minecraft:lava"]);
    search(&mut bei, "");
    // A click shows what uses water; the recipe draws the fluid.
    let (x, y) = bei.list.cell(water_at);
    tap(
        &mut bei,
        &host,
        (LIST, (x + 2.0, y + 2.0)),
        MouseButton::Right,
        Modifiers::empty(),
    );
    let Some(screen) = &bei.screen else {
        unreachable!("water has a use")
    };
    assert_eq!(screen.view.fluid.as_deref(), Some("minecraft:water"));
    assert_eq!(screen.view.group().recipes, [2]);
    let (ox, oy) = screen.recipe_at(0);
    let Some(over) = bei.over(&host, &[]) else {
        unreachable!()
    };
    assert!(
        over.ops
            .iter()
            .any(|op| matches!(op, Op::Fluid(f) if f.fluid == "minecraft:water"))
    );
    // A click on the fluid slot looks the fluid up, though no item is under the mouse.
    bei.show(&stack("stone", 1), Mode::Making);
    assert!(bei.screen.as_ref().is_some_and(|s| s.view.fluid.is_none()));
    press(
        &mut bei,
        &host,
        ((ox + 2.0, oy + 2.0), MouseButton::Right, None),
    );
    let Some(screen) = &bei.screen else {
        unreachable!()
    };
    assert_eq!(
        (screen.view.fluid.as_deref(), screen.view.mode),
        (Some("minecraft:water"), Mode::Using)
    );
    press(
        &mut bei,
        &host,
        ((ox + 2.0, oy + 2.0), MouseButton::Left, None),
    );
    assert_eq!(
        bei.screen.as_ref().map(|s| s.view.mode),
        Some(Mode::Using),
        "nothing makes water: the screen stays"
    );
}

#[test]
fn slots_name_their_tag_mod_and_recipe() {
    let host = host();
    let mut bei = bei("tips");
    let mut planks = Slot::of(vec![stack("oak_planks", 1), stack("birch_planks", 1)]);
    planks.tag = Some("minecraft:planks".into());
    let mut button = Recipe::new(
        "minecraft:crafting",
        vec![planks],
        vec![Slot::of(vec![stack("oak_button", 1)])],
    );
    button.id = Some("hello:button".into());
    let category = bei.categories.get(0).cloned();
    let Some(category) = category else {
        unreachable!()
    };
    let mod_name = |namespace: &str| Some(format!("Mod {namespace}"));
    let view = crate::recipes::category_view::RecipeView {
        category: &category,
        recipe: &button,
        index: &bei.index,
        at: (0.0, 0.0),
        tips: crate::recipes::category_view::Tips {
            mod_name: Some(&mod_name),
            advanced: false,
        },
    };
    let role = crate::categories::Role::Input;
    let input = slot_tips(&host, &view, role, &button.inputs[0]);
    assert_eq!(
        input,
        ["§7bei.tooltip.recipe.tag", "§9§oMod minecraft"],
        "the tag, then the mod of every stack"
    );
    let output = slot_tips(
        &host,
        &view,
        crate::categories::Role::Output,
        &button.outputs[0],
    );
    assert_eq!(output, ["§7bei.tooltip.recipe.by", "§9§oMod minecraft"]);
    let advanced = crate::recipes::category_view::RecipeView {
        tips: crate::recipes::category_view::Tips {
            advanced: true,
            ..view.tips
        },
        ..view
    };
    let output = slot_tips(
        &host,
        &advanced,
        crate::categories::Role::Output,
        &button.outputs[0],
    );
    assert_eq!(output[1], "§8bei.tooltip.recipe.id", "the id with F3+H");
    // The screen passes them on: advanced tooltips follow the state.
    bei.advanced = true;
    bei.handle(Event::Menu(menu("minecraft:crafting")), &host);
    bei.index = RecipeIndex::new(vec![button]);
    open(&mut bei, &host, "oak_button", Mode::Making);
    let Some(over) = bei.over(&host, &[]) else {
        unreachable!()
    };
    let lines = texts(&over);
    for line in [
        "§7bei.tooltip.recipe.tag",
        "§7bei.tooltip.recipe.by",
        "§8bei.tooltip.recipe.id",
    ] {
        assert!(lines.iter().any(|l| l == line), "{line} in {lines:?}");
    }
}
