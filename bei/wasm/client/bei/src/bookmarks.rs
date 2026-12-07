//! Bookmarked stacks (A), shown left of the menu and kept in
//! `config/bei/bookmarks.json`.

use std::path::PathBuf;

use pumpkin_mod_client::stack::ItemStack;

use crate::stacks::{Stored, read_json, same, write_json};

pub struct Bookmarks {
    path: PathBuf,
    pub stacks: Vec<ItemStack>,
}

impl Bookmarks {
    /// The bookmarks in `path`; none when it is missing.
    #[must_use]
    pub fn load(path: PathBuf) -> Self {
        let stored: Vec<Stored> = read_json(&path);
        let stacks = stored.iter().filter_map(Stored::stack).collect();
        Self { path, stacks }
    }

    fn position(&self, stack: &ItemStack) -> Option<usize> {
        self.stacks.iter().position(|s| same(s, stack))
    }

    /// Adds one of `stack` at the end (JEI's `BookmarkAddPosition.END`), or
    /// removes it when bookmarked already.
    ///
    /// # Errors
    /// When the file can't be written; the change stays in memory.
    pub fn toggle(&mut self, stack: &ItemStack) -> Result<(), String> {
        if let Some(i) = self.position(stack) {
            self.stacks.remove(i);
        } else {
            let mut one = stack.clone();
            one.count = 1;
            self.stacks.push(one);
        }
        self.save()
    }

    /// Moves bookmark `from` to `to`.
    ///
    /// # Errors
    /// When the file can't be written.
    pub fn move_to(&mut self, from: usize, to: usize) -> Result<(), String> {
        if from == to || from >= self.stacks.len() {
            return Ok(());
        }
        let stack = self.stacks.remove(from);
        self.stacks.insert(to.min(self.stacks.len()), stack);
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        let stored: Vec<Stored> = self.stacks.iter().map(Stored::of).collect();
        write_json(&self.path, &stored)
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
        assert!(marks.stacks.is_empty());
        marks.toggle(&stack("stone", 5))?;
        let mut potion = stack("potion", 1);
        potion.components = vec![1, 2, 3];
        marks.toggle(&potion)?;
        marks.toggle(&stack("dirt", 1))?;
        assert_eq!(marks.stacks[2].id, "minecraft:dirt");
        assert_eq!(marks.stacks[0].count, 1);
        marks.move_to(2, 0)?;
        assert_eq!(marks.stacks[0].id, "minecraft:dirt");
        marks.toggle(&stack("stone", 1))?;
        let again = Bookmarks::load(path);
        assert_eq!(again.stacks.len(), 2);
        assert_eq!(again.stacks[0].id, "minecraft:dirt");
        assert!(same(&again.stacks[1], &potion), "components are kept");
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }
}
