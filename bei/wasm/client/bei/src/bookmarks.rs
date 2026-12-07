//! Bookmarks (A, or a recipe's bookmark button), shown left of the menu and
//! kept in `config/bei/bookmarks.json`; items and recipes, as JEI's
//! `IngredientBookmark` and `RecipeBookmark`.

pub mod history;

use std::path::{Path, PathBuf};

use pumpkin_mod_client::stack::ItemStack;
use serde::{Deserialize, Serialize};

use crate::recipes::{Recipe, RecipeKey, Slot};
use crate::stacks::{Stored, read_json, same, write_json};

/// A bookmarked recipe (`RecipeBookmark`), shown as one of its stacks.
#[derive(Clone, Debug)]
pub struct RecipeMark {
    pub key: RecipeKey,
    /// The first output, or the first input without one (`displayIngredient`).
    pub stack: ItemStack,
    /// `stack` is an output (`displayIsOutput`).
    pub output: bool,
}

impl RecipeMark {
    /// `RecipeBookmark.create`; `None` for a recipe without stacks.
    #[must_use]
    pub fn of(recipe: &Recipe) -> Option<Self> {
        let (stack, output) = match first(&recipe.outputs) {
            Some(stack) => (stack, true),
            None => (first(&recipe.inputs)?, false),
        };
        let mut stack = stack.clone();
        stack.count = 1;
        Some(Self {
            key: RecipeKey::of(recipe),
            stack,
            output,
        })
    }
}

/// The first stack of the first filled slot.
fn first(slots: &[Slot]) -> Option<&ItemStack> {
    slots.iter().find_map(|s| s.stacks.first())
}

/// One bookmark.
#[derive(Clone, Debug)]
pub enum Mark {
    Item(ItemStack),
    Recipe(RecipeMark),
}

impl Mark {
    /// One of `stack` (`IngredientBookmark` normalises the count).
    #[must_use]
    pub fn item(stack: &ItemStack) -> Self {
        let mut one = stack.clone();
        one.count = 1;
        Self::Item(one)
    }

    /// The stack it shows as.
    #[must_use]
    pub const fn stack(&self) -> &ItemStack {
        match self {
            Self::Item(stack) => stack,
            Self::Recipe(recipe) => &recipe.stack,
        }
    }

    #[must_use]
    pub const fn recipe(&self) -> Option<&RecipeKey> {
        match self {
            Self::Item(_) => None,
            Self::Recipe(recipe) => Some(&recipe.key),
        }
    }

    /// The same bookmark (JEI's `equals`): the same item, or the same recipe.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Item(a), Self::Item(b)) => same(a, b),
            (Self::Recipe(a), Self::Recipe(b)) => a.key == b.key,
            _ => false,
        }
    }
}

/// A bookmark in a file: a recipe, or a bare stack as items were kept before.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum StoredMark {
    Recipe {
        recipe: RecipeKey,
        stack: Stored,
        /// The stack is an input: the recipe has no output.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        input: bool,
    },
    Item(Stored),
}

impl StoredMark {
    fn of(mark: &Mark) -> Self {
        match mark {
            Mark::Item(stack) => Self::Item(Stored::of(stack)),
            Mark::Recipe(r) => Self::Recipe {
                recipe: r.key.clone(),
                stack: Stored::of(&r.stack),
                input: !r.output,
            },
        }
    }

    fn mark(self) -> Option<Mark> {
        Some(match self {
            Self::Item(stored) => Mark::Item(stored.stack()?),
            Self::Recipe {
                recipe,
                stack,
                input,
            } => Mark::Recipe(RecipeMark {
                key: recipe,
                stack: stack.stack()?,
                output: !input,
            }),
        })
    }
}

/// The bookmarks in `path`, skipping those that can't be read.
#[must_use]
pub fn read_marks(path: &Path) -> Vec<Mark> {
    let stored: Vec<serde_json::Value> = read_json(path);
    stored
        .into_iter()
        .filter_map(|v| serde_json::from_value::<StoredMark>(v).ok()?.mark())
        .collect()
}

/// Writes `marks` to `path`.
///
/// # Errors
/// When the file can't be written.
pub fn write_marks(path: &Path, marks: &[Mark]) -> Result<(), String> {
    let stored: Vec<StoredMark> = marks.iter().map(StoredMark::of).collect();
    write_json(path, &stored)
}

pub struct Bookmarks {
    path: PathBuf,
    pub marks: Vec<Mark>,
}

impl Bookmarks {
    /// The bookmarks in `path`; none when it is missing.
    #[must_use]
    pub fn load(path: PathBuf) -> Self {
        let marks = read_marks(&path);
        Self { path, marks }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.marks.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }

    /// The stack bookmark `i` shows.
    #[must_use]
    pub fn stack(&self, i: usize) -> Option<&ItemStack> {
        self.marks.get(i).map(Mark::stack)
    }

    /// Whether the recipe `recipe` is bookmarked (`BookmarkList.getMatchingBookmark`).
    #[must_use]
    pub fn has_recipe(&self, recipe: &Recipe) -> bool {
        self.marks
            .iter()
            .filter_map(Mark::recipe)
            .any(|key| key.matches(recipe))
    }

    /// Adds `mark` at the end (JEI's `BookmarkAddPosition.END`), or removes
    /// it when bookmarked already (`BookmarkList.toggleBookmark`).
    ///
    /// # Errors
    /// When the file can't be written; the change stays in memory.
    pub fn toggle(&mut self, mark: Mark) -> Result<(), String> {
        if let Some(i) = self.marks.iter().position(|m| m.same(&mark)) {
            self.marks.remove(i);
        } else {
            self.marks.push(mark);
        }
        write_marks(&self.path, &self.marks)
    }

    /// Moves bookmark `from` to `to`.
    ///
    /// # Errors
    /// When the file can't be written.
    pub fn move_to(&mut self, from: usize, to: usize) -> Result<(), String> {
        if from == to || from >= self.marks.len() {
            return Ok(());
        }
        let mark = self.marks.remove(from);
        self.marks.insert(to.min(self.marks.len()), mark);
        write_marks(&self.path, &self.marks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    #[test]
    fn toggles_move_and_persist() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("bei-marks-{}", std::process::id()));
        let path = dir.join("bookmarks.json");
        let mut marks = Bookmarks::load(path.clone());
        assert!(marks.is_empty());
        marks.toggle(Mark::item(&stack("stone", 5)))?;
        let mut potion = stack("potion", 1);
        potion.components = vec![1, 2, 3];
        marks.toggle(Mark::item(&potion))?;
        marks.toggle(Mark::item(&stack("dirt", 1)))?;
        assert_eq!(
            marks.stack(2).map(|s| s.id.as_str()),
            Some("minecraft:dirt")
        );
        assert_eq!(marks.stack(0).map(|s| s.count), Some(1));
        marks.move_to(2, 0)?;
        assert_eq!(
            marks.stack(0).map(|s| s.id.as_str()),
            Some("minecraft:dirt")
        );
        marks.toggle(Mark::item(&stack("stone", 1)))?;
        let again = Bookmarks::load(path);
        assert_eq!(again.len(), 2);
        assert_eq!(
            again.stack(0).map(|s| s.id.as_str()),
            Some("minecraft:dirt")
        );
        assert!(
            again.stack(1).is_some_and(|s| same(s, &potion)),
            "components are kept"
        );
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn recipes_are_bookmarks_of_their_own() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("bei-recipe-marks-{}", std::process::id()));
        let path = dir.join("bookmarks.json");
        // The format before recipe bookmarks: bare stacks.
        write_json(&path, &[Stored::of(&stack("stick", 1))])?;
        let mut marks = Bookmarks::load(path.clone());
        assert!(marks.len() == 1 && marks.marks[0].same(&Mark::item(&stack("stick", 1))));
        let sticks = Recipe::new(
            "minecraft:crafting",
            vec![Slot::of(vec![stack("oak_planks", 1)]); 2],
            vec![Slot::of(vec![stack("stick", 4)])],
        );
        let Some(mark) = RecipeMark::of(&sticks) else {
            unreachable!("the recipe has an output")
        };
        assert!(mark.output && mark.stack.count == 1);
        marks.toggle(Mark::Recipe(mark.clone()))?;
        assert_eq!(marks.len(), 2, "next to the stick itself");
        assert!(marks.has_recipe(&sticks));
        let mut again = Bookmarks::load(path);
        let Some(Mark::Recipe(loaded)) = again.marks.get(1) else {
            unreachable!("the recipe was kept")
        };
        assert!(loaded.key == mark.key && loaded.output && same(&loaded.stack, &mark.stack));
        again.toggle(Mark::Recipe(mark))?;
        assert!(!again.has_recipe(&sticks));
        let ore = Recipe::new(
            "melon:world_gen",
            vec![Slot::of(vec![stack("iron_ore", 1)])],
            Vec::new(),
        );
        assert!(
            RecipeMark::of(&ore).is_some_and(|m| !m.output),
            "an input without outputs"
        );
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }
}
