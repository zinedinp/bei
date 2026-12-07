use pumpkin_mod_client::panel::Op;

use super::*;
use crate::categories::Categories;
use crate::recipes::Graph;
use crate::stacks::stack;
use crate::text::Keys;
use crate::ui::{Panel, SLOT_HOVER};

fn category(json: &str) -> Category {
    let (categories, errors) = Categories::parse([("bei:c", json)], []);
    assert!(errors.is_empty(), "{errors:?}");
    categories.list()[0].clone()
}

const CRAFTING: &str = r#"{"title": "t", "icon": "crafting_table", "recipe_types": ["crafting"], "width": 116, "height": 54,
    "slots": [{"role": "input", "x": 1, "y": 1, "grid": [3, 3]}, {"role": "output", "x": 95, "y": 19}],
    "widgets": [{"type": "shapeless", "x": 97, "y": 0}]}"#;

#[test]
fn grids_place_shapes_like_the_crafting_grid() {
    let mut torch = Recipe::new(
        "minecraft:crafting",
        vec![
            Slot::of(vec![stack("coal", 1)]),
            Slot::of(vec![stack("stick", 1)]),
        ],
        vec![Slot::of(vec![stack("torch", 4)])],
    );
    torch.shape = Some((1, 2));
    let placed = place(&category(CRAFTING), &torch);
    assert_eq!((placed[0].x, placed[0].y), (19.0, 1.0), "the middle column");
    assert_eq!((placed[1].x, placed[1].y), (19.0, 19.0));
    assert_eq!(placed.last().map(|p| p.role), Some(Role::Output));
    torch.shape = None;
    let placed = place(&category(CRAFTING), &torch);
    assert_eq!(
        (placed[1].x, placed[1].y),
        (19.0, 1.0),
        "shapeless: row by row in a 2x2 square"
    );
    torch.inputs.truncate(1);
    let placed = place(&category(CRAFTING), &torch);
    assert_eq!((placed[0].x, placed[0].y), (19.0, 19.0), "one input: the middle");
}

#[test]
fn blocks_of_slots_stop_at_the_recipe() {
    let drops = category(
        r#"{"title": "t", "icon": "chest", "recipe_types": ["melon:chest_loot"], "width": 166, "height": 72,
        "slots": [{"role": "output", "x": 22, "y": 1, "columns": 8, "rows": 4}]}"#,
    );
    let recipe = Recipe::new(
        "melon:chest_loot",
        Vec::new(),
        (0..10).map(|_| Slot::of(vec![stack("bread", 1)])).collect(),
    );
    let placed = place(&drops, &recipe);
    assert_eq!(placed.len(), 10);
    assert_eq!((placed[9].x, placed[9].y, placed[9].index), (40.0, 19.0, 9));
}

#[test]
fn ops_for_slots_widgets_and_missing() {
    let mut recipe = Recipe::new(
        "minecraft:crafting",
        vec![
            Slot::of(vec![stack("oak_planks", 1), stack("birch_planks", 1)]),
            Slot::of(vec![stack("stick", 1)]),
        ],
        vec![Slot {
            stacks: vec![stack("bread", 1)],
            chance: Some(0.5),
            amount: Some((1.0, 3.0)),
            notes: vec!["bei.note.looting".into()],
        }],
    );
    let mut b = Panel::new();
    draw(
        &mut b,
        1,
        &Keys,
        &category(CRAFTING),
        &recipe,
        (10.0, 20.0),
        &[1],
    );
    let content = b.build();
    let kinds: Vec<&str> = content
        .ops
        .iter()
        .map(|op| match op {
            Op::Sprite(_) => "sprite",
            Op::Tooltip(_) => "tooltip",
            Op::Fill(_) => "fill",
            Op::Cycle(_) => "cycle",
            Op::Item(_) => "item",
            Op::Text(_) => "text",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds[..2], ["sprite", "tooltip"], "shapeless marker first");
    assert!(kinds.contains(&"cycle"), "two planks cycle");
    let Some(Op::Item(output)) = content
        .ops
        .iter()
        .rev()
        .find(|op| matches!(op, Op::Item(_)))
    else {
        unreachable!("the output is an item")
    };
    assert!(!output.decorations, "a range replaces the count");
    assert_eq!(
        output.extra,
        [
            "§7bei.tooltip.amount(1-3)",
            "§7bei.tooltip.chance(50%)",
            "§7bei.note.looting"
        ]
    );
    let missing = content
        .ops
        .iter()
        .filter(|op| matches!(op, Op::Fill(f) if f.color == MISSING))
        .count();
    assert_eq!(missing, 1);
    let hovers = content
        .regions
        .iter()
        .filter(|r| r.id == 1 && r.hover == Some(SLOT_HOVER));
    assert_eq!(hovers.count(), 3, "a highlight per filled slot");
    recipe.shape = Some((2, 1));
    let mut b = Panel::new();
    draw(
        &mut b,
        1,
        &Keys,
        &category(CRAFTING),
        &recipe,
        (0.0, 0.0),
        &[],
    );
    assert!(
        !b.build()
            .ops
            .iter()
            .any(|op| matches!(op, Op::Sprite(s) if s.sprite == "bei:icons/shapeless_icon_v2")),
        "shaped: no marker"
    );
}

#[test]
fn graphs_have_a_tooltip_per_height() {
    let world = category(
        r#"{"title": "t", "icon": "diamond_ore", "recipe_types": ["melon:world_gen"], "width": 166, "height": 64,
        "slots": [{"role": "output", "x": 1, "y": 1}], "widgets": [{"type": "graph", "x": 26, "y": 2, "width": 40, "height": 48}]}"#,
    );
    let mut recipe = Recipe::new(
        "melon:world_gen",
        Vec::new(),
        vec![Slot::of(vec![stack("diamond_ore", 1)])],
    );
    recipe.graph = Some(Graph {
        start: -64,
        values: vec![1.0, 2.0, 0.5, 0.0],
    });
    let mut b = Panel::new();
    draw(&mut b, 1, &Keys, &world, &recipe, (0.0, 0.0), &[]);
    let content = b.build();
    let tips: Vec<&Vec<String>> = content
        .ops
        .iter()
        .filter_map(|op| {
            if let Op::Tooltip(t) = op {
                Some(&t.lines)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(tips.len(), 4);
    assert_eq!(tips[1], &["bei.tooltip.graph(-63,2)".to_owned()]);
    let labels: Vec<&str> = content
        .ops
        .iter()
        .filter_map(|op| {
            if let Op::Text(t) = op {
                Some(t.text.as_str())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(labels, ["-64", "-61"]);
}
