//! BEI's search syntax (after JEI's) over the catalog's lower-case texts:
//! words must all match, `|` separates alternatives, `-` excludes, `"..."`
//! keeps spaces, and a prefix picks the field: `@` mod, `#` tag, `$`
//! tooltip, `%` creative tab, `&` id, `^` colour.

pub mod colors;
pub mod history;
#[cfg(test)]
mod tests;

use pumpkin_mod_client::catalog::{Entry, FluidEntry};

use crate::settings::{PrefixMode as Mode, SearchModes as Modes};

/// What a word is matched against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name,
    Mod,
    Tag,
    Tooltip,
    Tab,
    Id,
    Color,
}

/// What a search looks at: a catalog item or fluid.
pub trait Searchable {
    /// The display name, lower case.
    fn name(&self) -> &str;
    /// Tooltip lines after the name, lower case.
    fn tooltip(&self) -> &[String];
    fn namespace(&self) -> &str;
    fn path(&self) -> &str;
    /// As shown, not lower case.
    fn mod_name(&self) -> &str;
    /// `namespace:path`, the mods' generated material tags (`melon:ingots/iron`) too.
    fn tags(&self) -> &[String];
    fn tabs(&self) -> &[String];
    /// The main colours of its icon, RGB.
    fn colors(&self) -> &[u32];
}

impl Searchable for Entry {
    fn name(&self) -> &str {
        &self.name
    }
    fn tooltip(&self) -> &[String] {
        &self.tooltip
    }
    fn namespace(&self) -> &str {
        &self.namespace
    }
    fn path(&self) -> &str {
        &self.path
    }
    fn mod_name(&self) -> &str {
        &self.mod_name
    }
    fn tags(&self) -> &[String] {
        &self.tags
    }
    fn tabs(&self) -> &[String] {
        &self.tabs
    }
    fn colors(&self) -> &[u32] {
        &self.colors
    }
}

impl Searchable for FluidEntry {
    fn name(&self) -> &str {
        &self.name
    }
    fn tooltip(&self) -> &[String] {
        &[]
    }
    fn namespace(&self) -> &str {
        &self.namespace
    }
    fn path(&self) -> &str {
        &self.path
    }
    fn mod_name(&self) -> &str {
        &self.mod_name
    }
    fn tags(&self) -> &[String] {
        &self.tags
    }
    fn tabs(&self) -> &[String] {
        &[]
    }
    fn colors(&self) -> &[u32] {
        std::slice::from_ref(&self.color)
    }
}

impl Field {
    /// The fields a prefix can pick.
    pub const PREFIXED: [Self; 6] = [
        Self::Mod,
        Self::Tag,
        Self::Tooltip,
        Self::Tab,
        Self::Id,
        Self::Color,
    ];

    #[must_use]
    pub const fn prefix(self) -> Option<char> {
        match self {
            Self::Name => None,
            Self::Mod => Some('@'),
            Self::Tag => Some('#'),
            Self::Tooltip => Some('$'),
            Self::Tab => Some('%'),
            Self::Id => Some('&'),
            Self::Color => Some('^'),
        }
    }

    fn of_prefix(c: char) -> Option<Self> {
        Self::PREFIXED.into_iter().find(|f| f.prefix() == Some(c))
    }

    fn matches(self, entry: &dyn Searchable, word: &str) -> bool {
        match self {
            Self::Name => entry.name().contains(word),
            // The mod name is the shown one, not lower case like the rest.
            Self::Mod => {
                entry.namespace().contains(word) || entry.mod_name().to_lowercase().contains(word)
            }
            // `namespace:path` holds `word`: `#planks`, `#minecraft:planks`, `#ingots/iron`.
            Self::Tag => entry.tags().iter().any(|tag| tag.contains(word)),
            Self::Tooltip => entry.tooltip().iter().any(|l| l.contains(word)),
            Self::Tab => entry.tabs().iter().any(|tab| tab.contains(word)),
            // `namespace:path` holds `word`.
            Self::Id => match word.split_once(':') {
                Some((namespace, path)) => {
                    entry.namespace().ends_with(namespace) && entry.path().starts_with(path)
                }
                None => entry.path().contains(word) || entry.namespace().contains(word),
            },
            Self::Color => colors::matches(entry.colors(), word),
        }
    }
}

/// The mode of `field`; names always count.
const fn mode_of(modes: Modes, field: Field) -> Mode {
    match field {
        Field::Name => Mode::Enabled,
        Field::Mod => modes.mod_name,
        Field::Tag => modes.tag,
        Field::Tooltip => modes.tooltip,
        Field::Tab => modes.tab,
        Field::Id => modes.id,
        Field::Color => modes.color,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Word {
    exclude: bool,
    /// `None`: plain, matched against the name and the enabled fields.
    field: Option<Field>,
    text: String,
}

/// A parsed query: any alternative whose words all match.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    alternatives: Vec<Vec<Word>>,
    modes: Option<Modes>,
}

impl Query {
    #[must_use]
    pub fn parse(input: &str, modes: Modes) -> Self {
        let alternatives = input
            .split('|')
            .map(|part| words(part, modes))
            .filter(|words| !words.is_empty())
            .collect();
        Self {
            alternatives,
            modes: Some(modes),
        }
    }

    /// Nothing to search for: everything matches.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.alternatives.is_empty()
    }

    #[must_use]
    pub fn matches(&self, entry: &dyn Searchable) -> bool {
        let modes = self.modes.unwrap_or_default();
        self.is_empty()
            || self.alternatives.iter().any(|words| {
                words.iter().all(|word| {
                    let found = match word.field {
                        Some(field) => field.matches(entry, &word.text),
                        None => {
                            Field::Name.matches(entry, &word.text)
                                || Field::PREFIXED.into_iter().any(|field| {
                                    mode_of(modes, field) == Mode::Enabled
                                        && field.matches(entry, &word.text)
                                })
                        }
                    };
                    found != word.exclude
                })
            })
    }

    /// The indices of `entries` that match and that `keep` keeps.
    #[must_use]
    pub fn filter<T: Searchable>(&self, entries: &[T], keep: impl Fn(&T) -> bool) -> Vec<usize> {
        entries
            .iter()
            .enumerate()
            .filter(|&(_, e)| keep(e) && self.matches(e))
            .map(|(i, _)| i)
            .collect()
    }
}

/// The words of one alternative, lower case; quotes keep spaces.
fn words(part: &str, modes: Modes) -> Vec<Word> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for c in part.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => tokens.push(std::mem::take(&mut current)),
            c => current.push(c),
        }
    }
    tokens.push(current);
    tokens
        .into_iter()
        .filter_map(|token| word(&token.to_lowercase(), modes))
        .collect()
}

fn word(token: &str, modes: Modes) -> Option<Word> {
    let (exclude, rest) = match token.strip_prefix('-') {
        Some(rest) if !rest.is_empty() => (true, rest),
        _ => (false, token),
    };
    let mut chars = rest.chars();
    let field = chars
        .next()
        .and_then(Field::of_prefix)
        .filter(|&field| mode_of(modes, field) != Mode::Disabled);
    let text = if field.is_some() {
        chars.as_str()
    } else {
        rest
    };
    (!text.is_empty()).then(|| Word {
        exclude,
        field,
        text: text.to_owned(),
    })
}
