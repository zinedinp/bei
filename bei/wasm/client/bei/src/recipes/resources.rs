//! Where items come from besides crafting (a clean-room take on what Just
//! Enough Resources shows): ores per height, block, mob and chest loot,
//! and trades, from the client's world generation, loot and trade data.

use std::collections::BTreeSet;

use pumpkin_mod_client::loot_tables::{Drop, Note, SourceKind, Table};
use pumpkin_mod_client::ore_generation::Ore;
use pumpkin_mod_client::trades::Offer;

use super::{Graph, Recipe, Slot};
use crate::stacks::{split_id, stack};

pub const WORLD_GEN: &str = "melon:world_gen";
pub const BLOCK_DROPS: &str = "melon:block_drops";
pub const MOB_DROPS: &str = "melon:mob_drops";
pub const CHEST_LOOT: &str = "melon:chest_loot";
pub const TRADING: &str = "melon:trading";

/// Below this many blocks per chunk, a height counts as empty.
const NONE: f32 = 1e-6;

/// The translation key of a loot note.
#[must_use]
pub const fn note_key(note: Note) -> &'static str {
    match note {
        Note::PlayerKill => "bei.note.player_kill",
        Note::SilkTouch => "bei.note.silk_touch",
        Note::Shears => "bei.note.shears",
        Note::Looting => "bei.note.looting",
        Note::Fortune => "bei.note.fortune",
        Note::SmeltsOnFire => "bei.note.smelts_on_fire",
        Note::Tool => "bei.note.tool",
        Note::Conditional => "bei.note.conditional",
        Note::Enchanted => "bei.note.enchanted",
        Note::RandomDyes => "bei.note.random_dyes",
        Note::SuspiciousStew => "bei.note.suspicious_stew",
    }
}

/// One recipe per ore block and dimension; placements of the same block add up.
#[must_use]
pub fn ores(ores: &[Ore]) -> Vec<Recipe> {
    struct Sum<'a> {
        ore: &'a Ore,
        min_y: i32,
        values: Vec<f32>,
        only_in: BTreeSet<&'a str>,
        more_in: BTreeSet<&'a str>,
        everywhere: bool,
    }
    let mut sums: Vec<Sum> = Vec::new();
    for ore in ores {
        let found = sums
            .iter()
            .position(|s| s.ore.block == ore.block && s.ore.dimension == ore.dimension);
        let i = found.unwrap_or_else(|| {
            sums.push(Sum {
                ore,
                min_y: ore.min_y,
                values: Vec::new(),
                only_in: BTreeSet::new(),
                more_in: BTreeSet::new(),
                everywhere: false,
            });
            sums.len() - 1
        });
        let sum = &mut sums[i];
        add_at(&mut sum.min_y, &mut sum.values, ore.min_y, &ore.per_y);
        sum.everywhere |= ore.only_in.is_empty();
        sum.only_in.extend(ore.only_in.iter().map(String::as_str));
        sum.more_in.extend(ore.more_in.iter().map(String::as_str));
    }
    sums.into_iter()
        .filter_map(|sum| {
            let first = sum.values.iter().position(|v| *v > NONE)?;
            let last = sum.values.iter().rposition(|v| *v > NONE)?;
            let mut slot = Slot::of(vec![sum.ore.item.clone()]);
            let biome = |b: &&str| {
                let (namespace, path) = split_id(b);
                format!("biome.{namespace}.{path}")
            };
            if !sum.everywhere && !sum.only_in.is_empty() {
                slot.notes.push("bei.note.biome_specific".to_owned());
                slot.notes.extend(sum.only_in.iter().map(biome));
            }
            if !sum.more_in.is_empty() {
                slot.notes.push("bei.note.biome_extra".to_owned());
                slot.notes.extend(sum.more_in.iter().map(biome));
            }
            let mut recipe = Recipe::new(WORLD_GEN, Vec::new(), vec![slot]);
            recipe.id = Some(sum.ore.block.clone());
            recipe.graph = Some(Graph {
                start: sum.min_y + i32::try_from(first).unwrap_or(0),
                values: sum.values[first..=last].to_vec(),
            });
            Some(recipe)
        })
        .collect()
}

/// Adds `values` starting at `from` into `sum` starting at `min_y`, widening it.
fn add_at(min_y: &mut i32, sum: &mut Vec<f32>, from: i32, values: &[f32]) {
    if sum.is_empty() {
        *min_y = from;
    }
    if from < *min_y {
        let grow = usize::try_from(*min_y - from).unwrap_or(0);
        sum.splice(0..0, std::iter::repeat_n(0.0, grow));
        *min_y = from;
    }
    let offset = usize::try_from(from - *min_y).unwrap_or(0);
    if sum.len() < offset + values.len() {
        sum.resize(offset + values.len(), 0.0);
    }
    for (total, value) in sum[offset..].iter_mut().zip(values) {
        *total += value;
    }
}

fn drop_slot(drop: &Drop) -> Slot {
    let mut one = drop.stack.clone();
    one.count = 1;
    let mut slot = Slot::of(vec![one]);
    slot.chance = (drop.chance < 0.9999).then_some(drop.chance);
    let single = (drop.min - 1.0).abs() < f32::EPSILON && (drop.max - 1.0).abs() < f32::EPSILON;
    slot.amount = (!single).then_some((drop.min, drop.max));
    slot.notes = drop.notes.iter().map(|n| note_key(*n).to_owned()).collect();
    slot
}

/// Block, mob and chest loot; `known` tells which items exist.
#[must_use]
pub fn loot(tables: &[Table], known: &dyn Fn(&str) -> bool) -> Vec<Recipe> {
    let mut out = Vec::new();
    for table in tables.iter().filter(|t| !t.drops.is_empty()) {
        let (recipe_type, input) = match table.kind {
            SourceKind::Block => {
                // A block without an item, or one that only drops itself, says nothing.
                if !known(&table.source) || table.drops.iter().all(|d| d.stack.id == table.source) {
                    continue;
                }
                (BLOCK_DROPS, Some(table.source.clone()))
            }
            SourceKind::Entity => (
                MOB_DROPS,
                Some(format!("{}_spawn_egg", table.source)).filter(|egg| known(egg)),
            ),
            SourceKind::Chest => (CHEST_LOOT, Some(chest_of(&table.id).to_owned())),
        };
        let inputs = input.map_or_default(|id| vec![Slot::of(vec![stack(&id, 1)])]);
        let mut recipe = Recipe::new(
            recipe_type,
            inputs,
            table.drops.iter().map(drop_slot).collect(),
        );
        recipe.id = Some(table.id.clone());
        if table.kind == SourceKind::Entity {
            recipe.entity = Some(table.source.clone());
        }
        out.push(recipe);
    }
    out
}

/// The container a chest table is found in, by its name.
fn chest_of(table: &str) -> &'static str {
    if table.contains("dispenser") {
        "minecraft:dispenser"
    } else if table.contains("barrel") {
        "minecraft:barrel"
    } else if table.contains("reward") {
        "minecraft:vault"
    } else {
        "minecraft:chest"
    }
}

/// One recipe per offer: inputs what the trader wants, output what it gives.
/// The API carries no trade modifiers, so the enchanted, random dye and suspicious stew notes are missing.
#[must_use]
pub fn trades(offers: &[Offer]) -> Vec<Recipe> {
    offers
        .iter()
        .map(|offer| {
            let inputs = offer
                .wants
                .iter()
                .map(|w| Slot::of(vec![w.clone()]))
                .collect();
            let mut output = Slot::of(vec![offer.gives.clone()]);
            if !offer.villager_types.is_empty() {
                output.notes.push("bei.note.villager_type".to_owned());
                output.notes.extend(
                    offer
                        .villager_types
                        .iter()
                        .map(|t| format!("bei.villager_type.{}", split_id(t).1)),
                );
            }
            let mut recipe = Recipe::new(TRADING, inputs, vec![output]);
            recipe.id = Some(offer.profession.clone());
            let trader = offer.profession.ends_with("wandering_trader");
            if trader {
                recipe.entity = Some(offer.profession.clone());
            } else {
                recipe.entity = Some("minecraft:villager".to_owned());
                let (namespace, path) = split_id(&offer.profession);
                recipe.entity_name = Some(format!("entity.{namespace}.villager.{path}"));
            }
            if offer.level > 0 {
                recipe.values.push((
                    "level".to_owned(),
                    f32::from(u16::try_from(offer.level).unwrap_or(u16::MAX)),
                ));
            }
            for (name, value) in [("max_uses", offer.max_uses), ("xp", offer.xp)] {
                recipe.values.push((
                    name.to_owned(),
                    f32::from(u16::try_from(value).unwrap_or(u16::MAX)),
                ));
            }
            recipe
        })
        .collect()
}

#[cfg(test)]
mod tests;
