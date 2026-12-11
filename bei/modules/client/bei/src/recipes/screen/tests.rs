use super::*;
use crate::categories::Categories;
use crate::recipes::buttons::{Buttons, Kind};
use crate::recipes::index::RecipeIndex;
use crate::recipes::transfer::Transfer;
use crate::recipes::{Recipe, Slot};
use crate::stacks::stack;

const GUI: (f32, f32) = (427.0, 240.0);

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

fn log_uses() -> (RecipeIndex, Categories, View) {
    let (index, categories) = data();
    let Some(view) = View::new(&stack("oak_log", 1), Mode::Using, &index, &categories) else {
        unreachable!("logs have uses")
    };
    (index, categories, view)
}

#[test]
fn views_tabs_history_and_catalysts() {
    let (index, categories, log) = log_uses();
    assert_eq!(log.groups.len(), 2);
    assert_eq!(log.groups[0].category, 0, "crafting (order 0) first");
    assert_eq!(log.groups[0].recipes.len(), 12);
    let mut screen = RecipesScreen::new(log, GUI);
    let Some(table) = View::new(
        &stack("crafting_table", 1),
        Mode::Using,
        &index,
        &categories,
    ) else {
        unreachable!("a catalyst's uses are its categories' recipes")
    };
    assert_eq!(table.group().recipes.len(), 13);
    screen.show(table, GUI);
    assert!(screen.back(GUI));
    assert_eq!(screen.view.stack.id, "minecraft:oak_log");
    assert!(!screen.back(GUI));
    assert!(View::new(&stack("barrier", 1), Mode::Making, &index, &categories).is_none());
    let (.., again) = log_uses();
    screen.show(again, GUI);
    assert!(!screen.back(GUI), "the same view twice isn't history");
    let Some(mut all) = View::all(&index, &categories) else {
        unreachable!()
    };
    assert_eq!(all.mode, Mode::All);
    assert!(all.focus(1) && all.category == 1);
    all.prefer(|c| c == 1);
    assert_eq!(
        (all.groups[0].category, all.category),
        (1, 0),
        "the menu's categories first"
    );
}

#[test]
fn window_and_pages_follow_the_gui_size() {
    let (.., view) = log_uses();
    // 240 high: 182 high window, a crafting recipe (54 + 8 high) and its
    // spacing fit twice in the 142 under the header.
    let mut screen = RecipesScreen::new(view, GUI);
    assert_eq!(screen.rect, [114.0, 45.0, 198.0, 182.0]);
    assert_eq!(
        (screen.grid.rows, screen.grid.columns, screen.per_page()),
        (2, 1, 2)
    );
    assert_eq!(screen.pages(), 6);
    screen.layout((640.0, 360.0));
    assert_eq!(screen.rect[3], 302.0);
    assert_eq!(screen.per_page(), 4, "taller GUI, more recipes");
    assert_eq!(screen.pages(), 3);
    screen.layout((640.0, 1000.0));
    assert_eq!(screen.rect[3], 350.0, "at most 350 high");
}

#[test]
fn pages_and_categories_turn_and_wrap() {
    let (.., view) = log_uses();
    let mut screen = RecipesScreen::new(view, GUI);
    assert!(screen.has_pages() && screen.has_categories());
    screen.turn(Arrow::Back, false);
    assert_eq!(
        screen.page(),
        screen.pages() - 1,
        "back from the first page wraps"
    );
    assert_eq!(screen.shown().len(), 2);
    screen.turn(Arrow::Forward, false);
    assert_eq!(screen.page(), 0);
    screen.turn(Arrow::Forward, true);
    assert_eq!((screen.view.category, screen.page()), (1, 0));
    assert!(!screen.has_pages(), "one smelting recipe");
    screen.turn(Arrow::Forward, true);
    assert_eq!(screen.view.category, 0, "wraps");
    screen.set_order(vec![12, 11]);
    assert!(screen.is_sorted());
    assert_eq!(screen.shown(), [(0, 12), (1, 11)]);
    screen.resort();
    assert!(!screen.is_sorted());
}

fn ghost(output: &str) -> Buttons {
    Buttons {
        transfer: Transfer::Ghost {
            container: 3,
            slots: Vec::new(),
        },
        missing: Vec::new(),
        mark: crate::bookmarks::RecipeMark::of(&Recipe::new(
            "minecraft:crafting",
            Vec::new(),
            vec![Slot::of(vec![stack(output, 1)])],
        )),
        bookmarked: false,
    }
}

#[test]
fn hits_follow_jei_input_order() {
    let (.., view) = log_uses();
    let screen = RecipesScreen::new(view, GUI);
    let at = |[x, y, ..]: layout::Rect| (x + 1.0, y + 1.0);
    let [category_back, _, _, page_forward] = screen.arrows();
    let hit = |point| screen.hit(point, &[ghost("a"), ghost("b")], 6.0);
    assert_eq!(
        hit(at(category_back)),
        Hit::Arrow {
            arrow: Arrow::Back,
            category: true
        }
    );
    assert_eq!(
        hit(at(page_forward)),
        Hit::Arrow {
            arrow: Arrow::Forward,
            category: false
        }
    );
    assert_eq!(screen.tab_rect(1), Some([140.0, 24.0, 24.0, 24.0]));
    assert_eq!(hit((141.0, 25.0)), Hit::Tab(1));
    let recipe = screen.recipe_box();
    let Some(bookmark) = ghost("b").rect(Kind::Bookmark, recipe, screen.recipe_at(1)) else {
        unreachable!("an output to bookmark")
    };
    assert_eq!(
        hit(at(bookmark)),
        Hit::Button {
            recipe: 1,
            kind: Kind::Bookmark
        }
    );
    assert_eq!(hit(at(layout::option(screen.options(), 1))), Hit::Sort(1));
    // A one-character title sits in the middle of the header.
    assert_eq!(screen.title_text(6.0), [210.0, 51.0, 6.0, 9.0]);
    assert_eq!(hit((211.0, 52.0)), Hit::Title);
    assert_eq!(hit((150.0, 52.0)), Hit::Other);
    assert!(screen.contains((117.0, 25.0), 1), "the tabs are part of it");
    assert!(!screen.contains((1.0, 1.0), 1));
}
