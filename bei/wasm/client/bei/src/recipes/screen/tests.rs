use super::*;
use crate::categories::Categories;
use crate::recipes::{Recipe, Slot};
use crate::stacks::stack;

fn data() -> (RecipeIndex, Categories) {
    let crafting = r#"{"title": "c", "icon": "crafting_table", "recipe_types": ["crafting"], "width": 116, "height": 54, "order": 0}"#;
    let smelting = r#"{"title": "s", "icon": "furnace", "recipe_types": ["smelting"], "width": 82, "height": 54, "order": 10}"#;
    let (categories, errors) = Categories::parse(
        [("bei:smelting", smelting), ("bei:crafting", crafting)],
        [(
            "bei:crafting",
            r#"{"category": "bei:crafting", "items": ["crafting_table"]}"#,
        )],
    );
    assert_eq!(errors, Vec::<String>::new());
    let one = |kind: &str, input: &str, output: &str| {
        Recipe::new(
            kind,
            vec![Slot::of(vec![stack(input, 1)])],
            vec![Slot::of(vec![stack(output, 1)])],
        )
    };
    let mut recipes = vec![one("minecraft:smelting", "oak_log", "charcoal")];
    recipes.extend((0..12).map(|i| one("minecraft:crafting", "oak_log", &format!("thing_{i}"))));
    recipes.push(one("minecraft:crafting", "charcoal", "torch"));
    (RecipeIndex::new(recipes), categories)
}

#[test]
fn views_tabs_history_and_catalysts() {
    let (index, categories) = data();
    let log = View::new(&stack("oak_log", 1), Mode::Using, &index, &categories);
    let Some(log) = log else {
        unreachable!("logs have uses")
    };
    assert_eq!(log.groups.len(), 2);
    assert_eq!(log.groups[0].category, 0, "crafting (order 0) first");
    assert_eq!(log.groups[0].recipes.len(), 12);
    let mut screen = RecipesScreen::new(log, (427.0, 240.0));
    assert!(screen.per_page() >= 2);
    let Some(table) = View::new(
        &stack("crafting_table", 1),
        Mode::Using,
        &index,
        &categories,
    ) else {
        unreachable!("a catalyst's uses are its categories' recipes")
    };
    assert_eq!(table.group().recipes.len(), 13);
    screen.show(table, (427.0, 240.0));
    assert!(screen.back((427.0, 240.0)));
    assert_eq!(screen.view.stack.id, "minecraft:oak_log");
    assert!(!screen.back((427.0, 240.0)));
    assert!(View::new(&stack("barrier", 1), Mode::Making, &index, &categories).is_none());
    let Some(again) = View::new(&stack("oak_log", 1), Mode::Using, &index, &categories) else {
        unreachable!()
    };
    screen.show(again, (427.0, 240.0));
    assert!(
        !screen.back((427.0, 240.0)),
        "the same view twice isn't history"
    );
}

#[test]
fn pages_turn_and_hits() {
    let (index, categories) = data();
    let Some(view) = View::new(&stack("oak_log", 1), Mode::Using, &index, &categories) else {
        unreachable!()
    };
    let mut screen = RecipesScreen::new(view, (427.0, 240.0));
    let pages = screen.pages();
    assert!(pages > 1);
    screen.turn(Arrow::Back, false);
    assert_eq!(screen.view.page, pages - 1);
    assert!(screen.shown().len() <= screen.per_page());
    screen.turn(Arrow::Forward, true);
    assert_eq!((screen.view.category, screen.view.page), (1, 0));
    screen.turn(Arrow::Forward, true);
    assert_eq!(screen.view.category, 0, "wraps");
    let [x, y, ..] = screen.rect;
    assert_eq!(
        screen.hit((x + 7.0, y + 5.0), &[]),
        Hit::Arrow {
            arrow: Arrow::Back,
            category: true
        }
    );
    let (tx, ty) = screen.tab_at(1);
    assert_eq!(screen.hit((tx + 2.0, ty + 2.0), &[]), Hit::Tab(1));
    let (bx, by) = screen.button_at(1);
    assert_eq!(
        screen.hit((bx + 1.0, by + 1.0), &[true, true]),
        Hit::Button(1)
    );
    assert_eq!(
        screen.hit((bx + 1.0, by + 1.0), &[true, false]),
        Hit::Other,
        "no button there"
    );
    screen.select(1);
    assert_eq!(screen.view.category, 1);
}
