use pumpkin_mod_client::loot_tables::{Drop, Note, SourceKind, Table};
use pumpkin_mod_client::ore_generation::Ore;
use pumpkin_mod_client::trades::Offer;

use super::*;
use crate::stacks::stack;

fn ore(block: &str, min_y: i32, per_y: Vec<f32>, only_in: &[&str]) -> Ore {
    Ore {
        block: block.to_owned(),
        item: stack(block, 1),
        dimension: "minecraft:overworld".to_owned(),
        min_y,
        per_y,
        only_in: only_in.iter().map(|b| (*b).to_owned()).collect(),
        more_in: Vec::new(),
    }
}

#[test]
fn ores_add_up_and_trim() {
    let recipes = ores(&[
        ore("minecraft:diamond_ore", -64, vec![0.0, 2.0, 1.0, 0.0], &[]),
        ore("minecraft:diamond_ore", -66, vec![0.0, 0.0, 1.0, 1.0], &[]),
        ore(
            "minecraft:emerald_ore",
            0,
            vec![0.5],
            &["minecraft:windswept_hills"],
        ),
        ore("minecraft:nothing_ore", 0, vec![0.0], &[]),
    ]);
    assert_eq!(recipes.len(), 2, "an ore that never generates is left out");
    let graph = recipes[0].graph.clone().unwrap_or_default();
    assert_eq!(graph.start, -64);
    assert_eq!(graph.values, [1.0, 3.0, 1.0]);
    assert_eq!(recipes[0].outputs[0].notes, Vec::<String>::new());
    assert_eq!(
        recipes[1].outputs[0].notes,
        ["bei.note.biome_specific", "biome.minecraft.windswept_hills"]
    );
    assert_eq!(recipes[1].recipe_type, WORLD_GEN);
}

fn drop(id: &str, chance: f32, min: f32, max: f32, notes: Vec<Note>) -> Drop {
    Drop {
        stack: stack(id, 1),
        chance,
        min,
        max,
        notes,
    }
}

#[test]
fn loot_by_source_kind() {
    let tables = vec![
        Table {
            id: "minecraft:blocks/stone".into(),
            kind: SourceKind::Block,
            source: "minecraft:stone".into(),
            drops: vec![
                drop("minecraft:cobblestone", 1.0, 1.0, 1.0, vec![]),
                drop("minecraft:stone", 1.0, 1.0, 1.0, vec![Note::SilkTouch]),
            ],
        },
        Table {
            id: "minecraft:blocks/dirt".into(),
            kind: SourceKind::Block,
            source: "minecraft:dirt".into(),
            drops: vec![drop("minecraft:dirt", 1.0, 1.0, 1.0, vec![])],
        },
        Table {
            id: "minecraft:entities/zombie".into(),
            kind: SourceKind::Entity,
            source: "minecraft:zombie".into(),
            drops: vec![
                drop("minecraft:rotten_flesh", 1.0, 0.0, 2.0, vec![Note::Looting]),
                drop(
                    "minecraft:iron_ingot",
                    0.025,
                    1.0,
                    1.0,
                    vec![Note::PlayerKill],
                ),
            ],
        },
        Table {
            id: "minecraft:entities/giant".into(),
            kind: SourceKind::Entity,
            source: "minecraft:giant".into(),
            drops: vec![drop("minecraft:bone", 1.0, 1.0, 1.0, vec![])],
        },
        Table {
            id: "minecraft:chests/village/village_barrel".into(),
            kind: SourceKind::Chest,
            source: "minecraft:village".into(),
            drops: vec![drop("minecraft:bread", 0.5, 1.0, 4.0, vec![])],
        },
    ];
    let known = |id: &str| {
        matches!(
            id,
            "minecraft:stone" | "minecraft:dirt" | "minecraft:zombie_spawn_egg"
        )
    };
    let recipes = loot(&tables, &known);
    assert_eq!(recipes.len(), 4, "dirt only drops itself");
    assert_eq!(recipes[0].recipe_type, BLOCK_DROPS);
    assert!(recipes[0].inputs[0].has("minecraft:stone"));
    assert_eq!(recipes[0].outputs[1].notes, ["bei.note.silk_touch"]);
    assert_eq!(recipes[0].outputs[0].amount, None);
    let zombie = &recipes[1];
    assert_eq!(
        (zombie.recipe_type.as_str(), zombie.entity.as_deref()),
        (MOB_DROPS, Some("minecraft:zombie"))
    );
    assert!(zombie.inputs[0].has("minecraft:zombie_spawn_egg"));
    assert_eq!(zombie.outputs[0].amount, Some((0.0, 2.0)));
    assert_eq!(zombie.outputs[1].chance, Some(0.025));
    assert_eq!(zombie.outputs[1].notes, ["bei.note.player_kill"]);
    assert!(recipes[2].inputs.is_empty(), "no spawn egg");
    assert!(recipes[3].inputs[0].has("minecraft:barrel"));
}

#[test]
fn trades_carry_level_and_trader() {
    let offer = |profession: &str, level: u32, types: &[&str]| Offer {
        profession: profession.to_owned(),
        level,
        wants: vec![stack("wheat", 20)],
        gives: stack("emerald", 1),
        max_uses: 16,
        xp: 2,
        villager_types: types.iter().map(|t| (*t).to_owned()).collect(),
    };
    let recipes = trades(&[
        offer("minecraft:farmer", 1, &["minecraft:desert"]),
        offer("minecraft:wandering_trader", 0, &[]),
    ]);
    assert_eq!(recipes[0].value("level"), Some(1.0));
    assert_eq!(recipes[0].entity.as_deref(), Some("minecraft:villager"));
    assert_eq!(
        recipes[0].entity_name.as_deref(),
        Some("entity.minecraft.villager.farmer")
    );
    assert_eq!(
        recipes[0].outputs[0].notes,
        ["bei.note.villager_type", "bei.villager_type.desert"]
    );
    assert_eq!(recipes[0].inputs[0].stacks[0].count, 20);
    assert_eq!(recipes[1].value("level"), None);
    assert_eq!(
        recipes[1].entity.as_deref(),
        Some("minecraft:wandering_trader")
    );
    assert_eq!(recipes[1].value("max_uses"), Some(16.0));
}
