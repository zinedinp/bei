//! Information pages (`data/<ns>/info/*.json` of every mod): text about items
//! and fluids, shown as recipes of `bei:information` among both their
//! recipes and their uses (JEI's `IngredientInfoRecipe`), wrapped to the
//! category's `lines` widget and split into pages that fit it.

use pumpkin_mod_client::stack::ItemStack;
use serde::Deserialize;

use super::{Recipe, Slot};
use crate::stacks::{qualify, stack};
use crate::text::Lang;

/// The recipe type of information pages.
pub const INFORMATION: &str = "bei:information";

/// JEI's info category: 160 wide, nine lines a page.
pub const DEFAULT_BOX: (f32, usize) = (160.0, 9);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    /// Item ids, or `#tag` for every item of a tag.
    #[serde(default)]
    items: Vec<String>,
    #[serde(default)]
    fluids: Vec<String>,
    /// Translation keys or plain text, one paragraph each.
    text: Vec<String>,
}

/// One info file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    /// `namespace:path` of the file.
    pub id: String,
    pub items: Vec<String>,
    pub fluids: Vec<String>,
    pub text: Vec<String>,
}

impl Info {
    /// Parses one file.
    ///
    /// # Errors
    /// What is wrong with the JSON, or that it names nothing or says nothing.
    pub fn parse(id: &str, json: &str) -> Result<Self, String> {
        let raw: Raw = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if raw.items.is_empty() && raw.fluids.is_empty() {
            return Err("name some items or fluids".to_owned());
        }
        if raw.text.is_empty() {
            return Err("text is empty".to_owned());
        }
        let item = |name: &String| match name.strip_prefix('#') {
            Some(tag) => format!("#{}", qualify(tag)),
            None => qualify(name),
        };
        Ok(Self {
            id: id.to_owned(),
            items: raw.items.iter().map(item).collect(),
            fluids: raw.fluids.iter().map(|f| qualify(f)).collect(),
            text: raw.text,
        })
    }

    /// The pages for its items, then for each fluid: lines no wider than
    /// `width`, `per_page` to a page. `tagged` gives the stacks of a tag.
    #[must_use]
    pub fn recipes(
        &self,
        lang: &dyn Lang,
        (width, per_page): (f32, usize),
        tagged: &dyn Fn(&str) -> Vec<ItemStack>,
    ) -> Vec<Recipe> {
        let lines: Vec<String> = self
            .text
            .iter()
            .flat_map(|t| wrap(lang, &lang.tr(t, &[]), width))
            .collect();
        let mut stacks: Vec<ItemStack> = Vec::new();
        for name in &self.items {
            let found = match name.strip_prefix('#') {
                Some(tag) => tagged(tag),
                None => vec![stack(name, 1)],
            };
            for s in found {
                if !stacks.iter().any(|have| have.id == s.id) {
                    stacks.push(s);
                }
            }
        }
        let mut slots: Vec<Slot> = Vec::new();
        if !stacks.is_empty() {
            slots.push(Slot::of(stacks));
        }
        slots.extend(self.fluids.iter().map(|f| Slot::of_fluid(f)));
        let mut out = Vec::new();
        for slot in slots {
            for page in lines.chunks(per_page.max(1)) {
                let mut recipe = Recipe::new(INFORMATION, vec![slot.clone()], vec![slot.clone()]);
                recipe.lines = page.to_vec();
                out.push(recipe);
            }
        }
        out
    }
}

/// Every info file of `files` (`id, json`); what is wrong, by file.
#[must_use]
pub fn parse<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> (Vec<Info>, Vec<String>) {
    let mut errors = Vec::new();
    let list = files
        .into_iter()
        .filter_map(|(id, json)| {
            Info::parse(id, json)
                .map_err(|e| errors.push(format!("{id}: {e}")))
                .ok()
        })
        .collect();
    (list, errors)
}

/// `text` in lines no wider than `width` (`StringSplitter.splitLines`):
/// broken at spaces, a word too long for a line at any character; `\n`
/// starts a new line.
#[must_use]
pub fn wrap(lang: &dyn Lang, text: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split(' ').filter(|w| !w.is_empty()) {
            let joined = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if lang.width(&joined) <= width {
                line = joined;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            for c in word.chars() {
                line.push(c);
                if lang.width(&line) > width && line.chars().count() > 1 {
                    line.pop();
                    lines.push(std::mem::replace(&mut line, c.to_string()));
                }
            }
        }
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Keys;

    #[test]
    fn text_wraps_at_spaces_and_long_words() {
        // Six pixels a character.
        assert_eq!(wrap(&Keys, "aa bb cc", 30.0), ["aa bb", "cc"]);
        assert_eq!(wrap(&Keys, "abcdefgh", 30.0), ["abcde", "fgh"]);
        assert_eq!(wrap(&Keys, "one\ntwo", 300.0), ["one", "two"]);
        assert_eq!(wrap(&Keys, "", 30.0), [""]);
    }

    #[test]
    fn pages_for_items_tags_and_fluids() -> Result<(), String> {
        let json = r##"{"items": ["bone_meal", "#logs"], "fluids": ["water"],
            "text": ["one two three four five six seven"]}"##;
        let info = Info::parse("bei:growing", json)?;
        assert_eq!(info.items, ["minecraft:bone_meal", "#minecraft:logs"]);
        let tagged = |tag: &str| {
            assert_eq!(tag, "minecraft:logs");
            vec![stack("oak_log", 1), stack("bone_meal", 1)]
        };
        // 24 pixels: one word a line, two lines a page.
        let recipes = info.recipes(&Keys, (30.0, 2), &tagged);
        assert_eq!(recipes.len(), 8, "four pages for the items, four for water");
        let first = &recipes[0];
        assert_eq!(first.recipe_type, INFORMATION);
        assert_eq!(first.lines, ["one", "two"]);
        let ids: Vec<&str> = first.inputs[0]
            .stacks
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(
            ids,
            ["minecraft:bone_meal", "minecraft:oak_log"],
            "once each"
        );
        assert_eq!(first.outputs[0].stacks.len(), 2, "in its recipes too");
        assert_eq!(
            recipes[4].inputs[0].fluid.as_deref(),
            Some("minecraft:water")
        );
        assert_eq!(recipes[7].lines, ["seven"]);
        let (parsed, errors) = parse([("a:b", r#"{"text": ["x"]}"#), ("a:c", json)]);
        assert_eq!(parsed.len(), 1);
        assert!(errors[0].starts_with("a:b"), "{errors:?}");
        Ok(())
    }
}
