//! Hiding items from the list (JEI's edit mode): a click hides or shows
//! one stack, with Control every stack of the item. Kept in
//! `config/bei/hidden.json`.

use std::collections::BTreeSet;
use std::path::PathBuf;

use pumpkin_mod_client::stack::ItemStack;
use serde::{Deserialize, Serialize};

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
    /// Exact stacks.
    stacks: Vec<ItemStack>,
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

    #[must_use]
    pub fn hides(&self, stack: &ItemStack) -> bool {
        self.items.contains(&stack.id) || self.stacks.iter().any(|s| same(s, stack))
    }

    /// Hides `stack` (every stack of its item with `whole`), or shows it again.
    ///
    /// # Errors
    /// When the file can't be written; the change stays in memory.
    pub fn toggle(&mut self, stack: &ItemStack, whole: bool) -> Result<(), String> {
        if whole || self.items.contains(&stack.id) {
            if !self.items.remove(&stack.id) {
                self.items.insert(stack.id.clone());
            }
            self.stacks.retain(|s| s.id != stack.id);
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
        let again = Hidden::load(path.clone());
        assert!(again.hides(&water) && again.hides(&stone));
        hidden.toggle(&water, false)?;
        assert!(
            !hidden.hides(&water),
            "a hidden item shows again as a whole"
        );
        hidden.toggle(&stone, false)?;
        assert!(!Hidden::load(path).hides(&stone));
        assert_eq!(hidden.revision, 5);
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }
}
