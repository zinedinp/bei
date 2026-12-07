//! Hiding items from the list (JEI's edit mode): Control+click hides or
//! shows one stack, Control+right-click every stack of the item (wildcard).
//! Kept in `config/bei/hidden.json`.

use std::collections::BTreeSet;
use std::path::PathBuf;

use pumpkin_mod_client::stack::ItemStack;
use serde::{Deserialize, Serialize};

use crate::list;
use crate::stacks::{Stored, read_json, same, write_json};

#[derive(Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    stacks: Vec<Stored>,
    /// Whole items, by id.
    #[serde(default)]
    items: BTreeSet<String>,
}

pub struct Hidden {
    path: PathBuf,
    /// Exact stacks (`HideMode.SINGLE`).
    stacks: Vec<ItemStack>,
    /// Item ids (`HideMode.WILDCARD`).
    items: BTreeSet<String>,
    /// Edit mode is on: hidden items show, marked.
    pub editing: bool,
    /// Bumped on each change, so the list filters again.
    pub revision: u64,
}

impl Hidden {
    #[must_use]
    pub fn load(path: PathBuf) -> Self {
        let file: File = read_json(&path);
        Self {
            path,
            stacks: file.stacks.iter().filter_map(Stored::stack).collect(),
            items: file.items,
            editing: false,
            revision: 0,
        }
    }

    /// How `stack` is hidden (`getIngredientHiddenUsingConfigFile`).
    #[must_use]
    pub fn modes(&self, stack: &ItemStack) -> list::Hidden {
        list::Hidden {
            single: self.stacks.iter().any(|s| same(s, stack)),
            wildcard: self.items.contains(&stack.id),
        }
    }

    #[must_use]
    pub fn hides(&self, stack: &ItemStack) -> bool {
        self.modes(stack) != list::Hidden::default()
    }

    /// Hides `stack` by itself or, with `wildcard`, by its item; or shows it
    /// again in that mode (`IngredientCommands.toggleIngredientVisibility`).
    ///
    /// # Errors
    /// When the file can't be written; the change stays in memory.
    pub fn toggle(&mut self, stack: &ItemStack, wildcard: bool) -> Result<(), String> {
        if wildcard {
            if !self.items.remove(&stack.id) {
                self.items.insert(stack.id.clone());
            }
        } else if let Some(i) = self.stacks.iter().position(|s| same(s, stack)) {
            self.stacks.remove(i);
        } else {
            let mut one = stack.clone();
            one.count = 1;
            self.stacks.push(one);
        }
        self.revision += 1;
        let file = File {
            stacks: self.stacks.iter().map(Stored::of).collect(),
            items: self.items.clone(),
        };
        write_json(&self.path, &file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    #[test]
    fn stacks_and_whole_items_persist() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("bei-hidden-{}", std::process::id()));
        let path = dir.join("hidden.json");
        let mut hidden = Hidden::load(path.clone());
        let stone = stack("stone", 1);
        hidden.toggle(&stone, false)?;
        assert!(hidden.hides(&stone));
        let mut water = stack("potion", 1);
        water.components = vec![9];
        hidden.toggle(&water, false)?;
        assert!(!hidden.hides(&stack("potion", 1)), "only that potion");
        hidden.toggle(&stack("potion", 1), true)?;
        assert!(hidden.hides(&stack("potion", 1)));
        let both = list::Hidden {
            single: true,
            wildcard: true,
        };
        assert_eq!(hidden.modes(&water), both, "the modes are kept apart");
        let again = Hidden::load(path.clone());
        assert!(again.hides(&water) && again.hides(&stone));
        hidden.toggle(&water, false)?;
        assert!(!hidden.modes(&water).single);
        assert!(hidden.hides(&water), "still hidden by its item");
        hidden.toggle(&water, true)?;
        assert!(!hidden.hides(&water));
        hidden.toggle(&stone, false)?;
        assert!(!Hidden::load(path).hides(&stone));
        assert_eq!(hidden.revision, 6);
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }
}
