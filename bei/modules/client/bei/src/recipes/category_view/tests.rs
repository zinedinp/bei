use pumpkin_mod_client::panel::Op;

use super::*;
use crate::categories::Categories;
use crate::recipes::Graph;
use crate::stacks::stack;
use crate::text::Keys;
use crate::ui::{HIGHLIGHT_BACK, HIGHLIGHT_FRONT, Panel, group};

/// `recipe` drawn at `at` with region group 1; `missing` washed while region 99 is hovered.
fn draw_at(
    b: &mut Panel,
    (category, index): (&Category, &RecipeIndex),
    recipe: &Recipe,
    at: (f32, f32),
    missing: &[usize],
) {
    let view = RecipeView {
        category,
        recipe,
        index,
        at,
        tips: Tips::default(),
    };
    let lacking = Lacking {
        inputs: missing,
        plus: 99,
    };
    draw(b, 1, &Keys, &view, Some(lacking));
}

fn no_lists() -> RecipeIndex {
    RecipeIndex::default()
}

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
    assert_eq!(
        (placed[0].x, placed[0].y),
        (19.0, 19.0),
        "one input: the middle"
    );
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
            ..Slot::default()
        }],
    );
    let mut b = Panel::new();
    let (crafting, lists) = (category(CRAFTING), no_lists());
    draw_at(&mut b, (&crafting, &lists), &recipe, (10.0, 20.0), &[1]);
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
        .position(|op| matches!(op, Op::Fill(f) if f.color == MISSING));
    let Some(missing) = missing else {
        unreachable!("the stick is missing")
    };
    assert!(
        matches!(&content.ops[missing - 1], Op::Hover(h) if h.region == 99 && h.hovered && h.count == 1),
        "only while the `+` is hovered"
    );
    let regions: Vec<u32> = content
        .regions
        .iter()
        .map(|r| r.id)
        .filter(|&id| group(id) == 1)
        .collect();
    assert_eq!(regions.len(), 3, "a region per filled slot");
    let lit = |sprite: &str| {
        content
            .ops
            .iter()
            .filter(|op| matches!(op, Op::Sprite(s) if s.sprite == sprite))
            .count()
    };
    assert_eq!(
        (lit(HIGHLIGHT_BACK), lit(HIGHLIGHT_FRONT)),
        (3, 3),
        "behind and over each stack"
    );
    let first_back = content
        .ops
        .iter()
        .position(|op| matches!(op, Op::Sprite(s) if s.sprite == HIGHLIGHT_BACK));
    assert!(
        matches!(first_back.and_then(|i| content.ops.get(i - 1)), Some(Op::Hover(h)) if h.region == regions[0]),
        "lit by its own slot"
    );
    recipe.shape = Some((2, 1));
    let mut b = Panel::new();
    draw_at(&mut b, (&crafting, &lists), &recipe, (0.0, 0.0), &[]);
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
    draw_at(&mut b, (&world, &no_lists()), &recipe, (0.0, 0.0), &[]);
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

#[test]
fn texts_without_their_value_show_the_fallback() {
    let brewing = category(
        r#"{"title": "t", "icon": "brewing_stand", "recipe_types": ["brewing"], "width": 114, "height": 61,
        "widgets": [{"type": "text", "text": "steps", "value": "brewing_steps", "format": "integer", "fallback": "?", "x": 70, "y": 28},
                    {"type": "text", "text": "xp", "value": "experience", "x": 0, "y": 0}]}"#,
    );
    let texts = |recipe: &Recipe| {
        let mut b = Panel::new();
        draw_at(&mut b, (&brewing, &no_lists()), recipe, (0.0, 0.0), &[]);
        b.build()
            .ops
            .into_iter()
            .filter_map(|op| match op {
                Op::Text(t) => Some(t.text),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let mut recipe = Recipe::new("minecraft:brewing", Vec::new(), Vec::new());
    assert_eq!(
        texts(&recipe),
        ["steps(?)"],
        "no value: the fallback, or nothing"
    );
    recipe.values.push(("brewing_steps".into(), 3.0));
    assert_eq!(texts(&recipe), ["steps(3)"]);
}

#[test]
fn render_only_slots_list_a_recipe_type_and_flames_burn_down() {
    let smelting = category(
        r#"{"title": "t", "icon": "furnace", "recipe_types": ["smelting"], "width": 116, "height": 54,
        "slots": [{"role": "input", "x": 1, "y": 1},
                  {"role": "render_only", "recipe_type": "smelting_fuel", "x": 1, "y": 37, "note": "any"}],
        "widgets": [{"type": "progress", "sprite": "f", "x": 1, "y": 20, "width": 14, "height": 14,
                     "direction": "up", "ticks": 300, "shrink": true},
                    {"type": "progress", "sprite": "b", "x": 9, "y": 1, "width": 11, "height": 28,
                     "direction": "up", "ticks": 14, "steps": [0, 5, 10]}]}"#,
    );
    let fuel = |id: &str| {
        Recipe::new(
            "minecraft:smelting_fuel",
            vec![Slot::of(vec![stack(id, 1)])],
            Vec::new(),
        )
    };
    let iron = Recipe::new(
        "minecraft:smelting",
        vec![Slot::of(vec![stack("iron_ore", 1)])],
        Vec::new(),
    );
    let lists = RecipeIndex::new(vec![fuel("stick"), fuel("coal"), iron.clone()])
        .with_lists(smelting.listed_types());
    let mut b = Panel::new();
    draw_at(&mut b, (&smelting, &lists), &iron, (0.0, 0.0), &[0]);
    let content = b.build();
    let Some(Op::Cycle(fuels)) = content.ops.iter().find(|op| matches!(op, Op::Cycle(_))) else {
        unreachable!("the fuels cycle")
    };
    assert_eq!((fuels.x, fuels.y, fuels.stacks.len()), (1.0, 37.0, 2));
    assert_eq!(fuels.extra, ["§6§oany"], "the note heads the lines");
    let progress: Vec<(bool, usize)> = content
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Progress(p) => Some((p.shrink, p.steps.len())),
            _ => None,
        })
        .collect();
    assert_eq!(progress, [(true, 0), (false, 3)]);
    let washes = content
        .ops
        .iter()
        .filter(|op| matches!(op, Op::Fill(f) if f.color == MISSING))
        .count();
    assert_eq!(washes, 1, "only the input, never the fuel");
    let bad = Categories::parse(
        [(
            "bei:x",
            r#"{"title": "t", "icon": "a", "recipe_types": [], "width": 1, "height": 1,
            "slots": [{"role": "render_only", "x": 0, "y": 0}]}"#,
        )],
        [],
    );
    assert_eq!(bad.1.len(), 1, "a render_only slot needs its type");
}

#[test]
fn single_texts_read_as_one() {
    let fuel = category(
        r#"{"title": "t", "icon": "furnace", "recipe_types": ["smelting_fuel"], "width": 153, "height": 34,
        "widgets": [{"type": "text", "text": "many", "single": "one", "value": "smelt_count", "x": 87, "y": 13, "align": "center"}]}"#,
    );
    let texts = |count: f32| {
        let mut recipe = Recipe::new("minecraft:smelting_fuel", Vec::new(), Vec::new());
        recipe.values.push(("smelt_count".into(), count));
        let mut b = Panel::new();
        draw_at(&mut b, (&fuel, &no_lists()), &recipe, (0.0, 0.0), &[]);
        b.build()
            .ops
            .into_iter()
            .filter_map(|op| match op {
                Op::Text(t) => Some(t.text),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(1.0), ["one"]);
    assert_eq!(texts(1.5), ["many(1.5)"]);
}

#[test]
fn lines_and_fluid_slots() {
    let info = category(
        r#"{"title": "i", "icon": "book", "recipe_types": ["bei:information"], "width": 160, "height": 125,
        "slots": [{"role": "input", "x": 72, "y": 1}],
        "widgets": [{"type": "lines", "x": 0, "y": 22}]}"#,
    );
    let mut recipe = Recipe::new(
        "bei:information",
        vec![Slot::of_fluid("minecraft:water")],
        Vec::new(),
    );
    recipe.lines = vec!["one".into(), "two".into()];
    let mut b = Panel::new();
    draw_at(&mut b, (&info, &no_lists()), &recipe, (10.0, 20.0), &[]);
    let content = b.build();
    let lines: Vec<(&str, f32, f32, u32)> = content
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Text(t) => Some((t.text.as_str(), t.x, t.y, t.color)),
            _ => None,
        })
        .collect();
    assert_eq!(
        lines,
        [
            ("one", 10.0, 42.0, 0xFF00_0000),
            ("two", 10.0, 53.0, 0xFF00_0000)
        ],
        "black, 2 pixels apart"
    );
    assert!(content.ops.iter().any(
        |op| matches!(op, Op::Fluid(f) if f.fluid == "minecraft:water" && (f.x, f.y) == (82.0, 21.0))
    ));
    assert!(
        content.regions.iter().any(|r| group(r.id) == 1),
        "the fluid's slot takes clicks"
    );
}

#[test]
fn a_bucket_slot_draws_the_bucket_and_names_its_fluid() {
    let crafting = category(CRAFTING);
    let mut water = Slot::of(vec![stack("water_bucket", 1)]);
    water.fluid = Some("minecraft:water".into());
    let recipe = Recipe::new(
        "minecraft:crafting",
        vec![water],
        vec![Slot::of(vec![stack("stone", 1)])],
    );
    let mut b = Panel::new();
    draw_at(&mut b, (&crafting, &no_lists()), &recipe, (0.0, 0.0), &[]);
    let content = b.build();
    assert!(!content.ops.iter().any(|op| matches!(op, Op::Fluid(_))));
    assert!(content.ops.iter().any(|op| matches!(
        op,
        Op::Item(i) if i.stack.id == "minecraft:water_bucket"
            && i.extra.contains(&"§7bei.tooltip.recipe.fluid(block.minecraft.water)".to_owned())
    )));
    assert!(matches!(
        recipe.inputs[0].first(),
        Some(crate::ingredient::Ingredient::Item(_))
    ));
}
