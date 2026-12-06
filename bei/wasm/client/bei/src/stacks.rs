//! Item stacks: identity, and the JSON form BEI keeps them in.

use std::path::Path;

use pumpkin_mod_client::stack::ItemStack;
use serde::{Deserialize, Serialize};

/// `count` of item `id` without components.
#[must_use]
pub fn stack(id: &str, count: u32) -> ItemStack {
    ItemStack {
        id: qualify(id),
        count,
        components: Vec::new(),
    }
}

/// Same item and components; the count doesn't matter.
#[must_use]
pub fn same(a: &ItemStack, b: &ItemStack) -> bool {
    a.id == b.id && a.components == b.components
}

/// Air or nothing.
#[must_use]
pub fn is_empty(stack: &ItemStack) -> bool {
    stack.count == 0 || stack.id.is_empty() || stack.id == "minecraft:air"
}

/// `name` with `minecraft:` when it has no namespace.
#[must_use]
pub fn qualify(name: &str) -> String {
    if name.contains(':') {
        name.to_owned()
    } else {
        format!("minecraft:{name}")
    }
}

/// `(namespace, path)` of an id.
#[must_use]
pub fn split_id(id: &str) -> (&str, &str) {
    id.split_once(':').unwrap_or(("minecraft", id))
}

/// One stack in a file: the item and its components as hex.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stored {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub components: String,
}

impl Stored {
    #[must_use]
    pub fn of(stack: &ItemStack) -> Self {
        Self {
            id: stack.id.clone(),
            components: hex(&stack.components),
        }
    }

    /// One of the stack; `None` when the components aren't hex.
    #[must_use]
    pub fn stack(&self) -> Option<ItemStack> {
        Some(ItemStack {
            id: qualify(&self.id),
            count: 1,
            components: unhex(&self.components)?,
        })
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

/// A JSON file; the default when it is missing or broken.
#[must_use]
pub fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Writes `value` as JSON, making the folder first.
///
/// # Errors
/// When the folder or file can't be written.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_stacks_round_trip() {
        let mut potion = stack("potion", 3);
        potion.components = vec![0, 1, 0xAB];
        let stored = Stored::of(&potion);
        assert_eq!(stored.components, "0001ab");
        let back = stored.stack().unwrap_or_else(|| stack("air", 0));
        assert!(same(&back, &potion));
        assert_eq!(back.count, 1);
        assert!(
            Stored {
                id: "x".into(),
                components: "abc".into()
            }
            .stack()
            .is_none()
        );
        assert_eq!(qualify("stone"), "minecraft:stone");
        assert_eq!(split_id("bei:x"), ("bei", "x"));
    }
}
