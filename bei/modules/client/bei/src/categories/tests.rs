//! Category and catalyst files.

use super::*;

const CRAFTING: &str = r##"{
    "title": "bei.category.crafting", "icon": "crafting_table",
    "recipe_types": ["crafting"], "width": 116, "height": 54, "order": 5,
    "slots": [
        {"role": "input", "x": 1, "y": 1, "grid": [3, 3]},
        {"role": "output", "x": 95, "y": 19, "big": true, "frame": false}
    ],
    "widgets": [
        {"type": "texture", "texture": "minecraft:gui/container/crafting_table.png",
         "x": 0, "y": 0, "u": 29, "v": 16, "width": 116, "height": 54},
        {"type": "shapeless"},
        {"type": "text", "text": "t", "x": 0, "y": 0, "value": "cooking_time", "divide": 20, "color": "#FF0000"},
        {"type": "progress", "sprite": "s", "x": 0, "y": 0, "width": 4, "height": 4, "direction": "up", "ticks": 300}
    ]
}"##;

#[test]
fn categories_parse_sort_and_take_catalysts() {
    let smelting = r#"{"title": "s", "icon": "furnace", "recipe_types": ["smelting"], "width": 82, "height": 54}"#;
    let (categories, errors) = Categories::parse(
        [("bei:crafting", CRAFTING), ("bei:smelting", smelting)],
        [
            (
                "bei:crafting",
                r#"{"category": "bei:crafting", "items": ["crafting_table", "crafter", "crafting_table"]}"#,
            ),
            (
                "bei:nothing",
                r#"{"category": "bei:nothing", "items": ["stone"]}"#,
            ),
        ],
    );
    assert_eq!(errors.len(), 1, "{errors:?}");
    let [smelting, crafting] = categories.list() else {
        unreachable!("two categories")
    };
    assert_eq!(smelting.id, "bei:smelting", "order 0 before 5");
    assert!(smelting.slot_frames);
    assert_eq!(crafting.icon, "minecraft:crafting_table");
    assert!(crafting.shows("minecraft:crafting"));
    assert_eq!(crafting.slots[0].grid, Some([3, 3]));
    assert_eq!(crafting.slots[1].columns, 1);
    assert!(crafting.slots[1].big);
    assert_eq!(
        crafting.catalysts,
        ["minecraft:crafting_table", "minecraft:crafter"]
    );
    assert!(
        matches!(&crafting.widgets[1], Widget::Shapeless { x: None, y: None, sprite } if sprite == "bei:icons/shapeless_icon_v2")
    );
    assert!(
        matches!(&crafting.widgets[2], Widget::Text { divide, align: Align::Left, color, .. } if (*divide - 20.0).abs() < 0.1 && color == "#FF0000")
    );
    assert!(matches!(
        &crafting.widgets[3],
        Widget::Progress {
            direction: Direction::Up,
            ticks: Some(_),
            ..
        }
    ));
    assert_eq!(
        categories
            .catalyst_of("minecraft:crafter")
            .collect::<Vec<_>>(),
        [1]
    );
    assert_eq!(categories.for_type("minecraft:smelting"), Some(0));
    assert_eq!(categories.for_type("minecraft:brewing"), None);
}

#[test]
fn bad_categories_are_refused() {
    let (categories, errors) = Categories::parse(
        [
            ("a", &*CRAFTING.replace("\"shapeless\"", "\"hologram\"")),
            ("b", &*CRAFTING.replace("\"height\": 54,", "\"height\": 0,")),
        ],
        [],
    );
    assert_eq!(categories.list(), &[] as &[Category]);
    assert_eq!(errors.len(), 2);
}

#[test]
fn numbers_print_as_jei_prints_them() {
    assert_eq!(NumberFormat::Plain.show(7.5), "7.5");
    assert_eq!(
        NumberFormat::Integer.show(7.5),
        "7",
        "cook time / 20 as an int"
    );
    assert_eq!(NumberFormat::Float.show(1.0), "1.0", "Float.toString");
    assert_eq!(NumberFormat::Float.show(0.35), "0.35");
    let text: Widget = serde_json::from_str(
        r#"{"type": "text", "text": "t", "x": 0, "y": 0, "value": "experience", "format": "float", "hide_zero": true}"#,
    )
    .unwrap_or_else(|e| unreachable!("{e}"));
    assert!(matches!(
        text,
        Widget::Text {
            format: NumberFormat::Float,
            hide_zero: true,
            ..
        }
    ));
}

#[test]
fn the_config_orders_and_hides_categories() {
    let simple = |title: &str, order: i32| {
        format!(
            r#"{{"title": "{title}", "icon": "stone", "recipe_types": ["{title}"], "width": 10, "height": 10, "order": {order}}}"#
        )
    };
    let (a, b, c) = (simple("a", 1), simple("b", 2), simple("c", 3));
    let (mut categories, _) = Categories::parse(
        [
            ("bei:a", a.as_str()),
            ("bei:b", b.as_str()),
            ("m:c", c.as_str()),
        ],
        [],
    );
    let ids = |c: &Categories| c.list().iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    categories.configure(
        &["m:c".into(), "b".into(), "x:unknown".into()],
        &["a".into()],
    );
    assert_eq!(
        ids(&categories),
        ["m:c", "bei:b"],
        "first in the given order, a hidden"
    );
    assert_eq!(categories.for_type("minecraft:a"), None);
    assert!(categories.list()[0].named("c") && !categories.list()[0].named("bei:c"));
}

#[test]
fn lines_fill_what_is_left_of_the_category() -> Result<(), String> {
    let info = Category::parse(
        "bei:information",
        r#"{"title": "i", "icon": "book", "recipe_types": ["bei:information"], "width": 160, "height": 125,
            "widgets": [{"type": "lines", "x": 10, "y": 22}]}"#,
    )?;
    assert_eq!(info.lines_box(), Some((150.0, 9)));
    let tight = Category::parse(
        "bei:t",
        r##"{"title": "i", "icon": "book", "recipe_types": ["t"], "width": 50, "height": 10,
            "widgets": [{"type": "lines", "x": 0, "y": 8, "width": 30, "spacing": 0, "color": "#FFFFFF"}]}"##,
    )?;
    assert_eq!(tight.lines_box(), Some((30.0, 1)), "at least one line");
    assert_eq!(Category::parse("bei:x", CRAFTING)?.lines_box(), None);
    Ok(())
}
