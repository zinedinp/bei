//! The lookup history (JEI's `LookupHistory`): the items and recipes last
//! looked up, newest first, kept in `config/bei/lookup_history.json`.

use std::path::PathBuf;

use pumpkin_mod_client::stack::ItemStack;

use super::{Mark, read_marks, write_marks};

/// `maxLookupHistoryIngredients`' default.
pub const MAX: usize = 100;

pub struct Lookups {
    path: PathBuf,
    pub marks: Vec<Mark>,
}

impl Lookups {
    /// The history in `path`; empty when it is missing.
    #[must_use]
    pub fn load(path: PathBuf) -> Self {
        let mut marks = read_marks(&path);
        marks.truncate(MAX);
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

    /// The stack entry `i` shows.
    #[must_use]
    pub fn stack(&self, i: usize) -> Option<&ItemStack> {
        self.marks.get(i).map(Mark::stack)
    }

    /// `LookupHistory.add`: moves `mark` to the front, dropping the oldest past `MAX`.
    ///
    /// # Errors
    /// When the file can't be written; the change stays in memory.
    pub fn add(&mut self, mark: Mark) -> Result<(), String> {
        self.marks.retain(|m| !m.same(&mark));
        self.marks.insert(0, mark);
        self.marks.truncate(MAX);
        write_marks(&self.path, &self.marks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    #[test]
    fn newest_first_once_and_kept() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("bei-lookups-{}", std::process::id()));
        let path = dir.join("lookup_history.json");
        let mut lookups = Lookups::load(path.clone());
        assert!(lookups.is_empty());
        for id in ["stone", "stick", "stone"] {
            lookups.add(Mark::item(&stack(id, 3)))?;
        }
        let ids = |l: &Lookups| {
            (0..l.len())
                .filter_map(|i| l.stack(i).map(|s| s.id.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&lookups), ["minecraft:stone", "minecraft:stick"]);
        for i in 0..MAX {
            lookups.add(Mark::item(&stack(&format!("item_{i}"), 1)))?;
        }
        assert_eq!(lookups.len(), MAX);
        let again = Lookups::load(path);
        assert_eq!(ids(&again)[0], format!("minecraft:item_{}", MAX - 1));
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }
}
