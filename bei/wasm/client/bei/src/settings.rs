//! BEI's options from its config (`config.toml`), read live.

use pumpkin_mod_client::config::Value;

/// How a search prefix counts (`@` mod, `#` tag, `$` tooltip, `%` tab, `&` id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixMode {
    /// Searched without the prefix too.
    Enabled,
    RequirePrefix,
    Disabled,
}

impl PrefixMode {
    fn parse(text: &str, default: Self) -> Self {
        match text {
            "enabled" => Self::Enabled,
            "require_prefix" => Self::RequirePrefix,
            "disabled" => Self::Disabled,
            _ => default,
        }
    }
}

/// The search's prefix modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchModes {
    pub mod_name: PrefixMode,
    pub tag: PrefixMode,
    pub tooltip: PrefixMode,
    pub tab: PrefixMode,
    pub id: PrefixMode,
}

impl Default for SearchModes {
    fn default() -> Self {
        Self {
            mod_name: PrefixMode::RequirePrefix,
            tag: PrefixMode::RequirePrefix,
            tooltip: PrefixMode::Enabled,
            tab: PrefixMode::Disabled,
            id: PrefixMode::Disabled,
        }
    }
}

/// How items are given in cheat mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheatMode {
    #[default]
    Off,
    /// Creative slots in creative, else `/give` where the server allows it.
    Give,
}

/// The keys, as vanilla names them; `toggle` and `focus_search` go with Control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keys {
    pub toggle: String,
    pub focus_search: String,
    pub recipes: String,
    pub uses: String,
    pub bookmark: String,
    pub back: String,
    pub next_page: String,
    pub previous_page: String,
}

impl Default for Keys {
    fn default() -> Self {
        let key = |name: &str| format!("key.keyboard.{name}");
        Self {
            toggle: key("o"),
            focus_search: key("f"),
            recipes: key("r"),
            uses: key("u"),
            bookmark: key("a"),
            back: key("backspace"),
            next_page: key("page.down"),
            previous_page: key("page.up"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    /// At most this many columns.
    pub columns: usize,
    pub bookmarks: bool,
    pub cheat: CheatMode,
    /// The resource categories: ores, drops and trades.
    pub resources: bool,
    pub search: SearchModes,
    pub keys: Keys,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            columns: 9,
            bookmarks: true,
            cheat: CheatMode::Off,
            resources: true,
            search: SearchModes::default(),
            keys: Keys::default(),
        }
    }
}

impl Settings {
    /// The options `get` returns, the defaults for missing ones.
    #[must_use]
    pub fn read(get: &dyn Fn(&str) -> Option<Value>) -> Self {
        let d = Self::default();
        let flag = |id: &str, default: bool| match get(id) {
            Some(Value::Boolean(b)) => b,
            _ => default,
        };
        let text = |id: &str| match get(id) {
            Some(Value::Text(t)) => Some(t),
            _ => None,
        };
        let mode = |id: &str, default: PrefixMode| {
            text(id).map_or(default, |t| PrefixMode::parse(&t, default))
        };
        let key = |id: &str, default: String| text(id).filter(|t| !t.is_empty()).unwrap_or(default);
        let columns = match get("columns") {
            Some(Value::Integer(n)) => usize::try_from(n.clamp(1, 64)).unwrap_or(d.columns),
            _ => d.columns,
        };
        Self {
            enabled: flag("enabled", d.enabled),
            columns,
            bookmarks: flag("bookmarks", d.bookmarks),
            cheat: if text("cheat").as_deref() == Some("give") {
                CheatMode::Give
            } else {
                CheatMode::Off
            },
            resources: flag("resources", d.resources),
            search: SearchModes {
                mod_name: mode("search_mod", d.search.mod_name),
                tag: mode("search_tag", d.search.tag),
                tooltip: mode("search_tooltip", d.search.tooltip),
                tab: mode("search_tab", d.search.tab),
                id: mode("search_id", d.search.id),
            },
            keys: Keys {
                toggle: key("key_toggle", d.keys.toggle),
                focus_search: key("key_focus_search", d.keys.focus_search),
                recipes: key("key_recipes", d.keys.recipes),
                uses: key("key_uses", d.keys.uses),
                bookmark: key("key_bookmark", d.keys.bookmark),
                back: key("key_back", d.keys.back),
                next_page: key("key_next_page", d.keys.next_page),
                previous_page: key("key_previous_page", d.keys.previous_page),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_override_defaults() {
        let get = |id: &str| match id {
            "columns" => Some(Value::Integer(7)),
            "enabled" => Some(Value::Boolean(false)),
            "cheat" => Some(Value::Text("give".into())),
            "search_tag" => Some(Value::Text("enabled".into())),
            "key_uses" => Some(Value::Text("key.keyboard.y".into())),
            _ => None,
        };
        let s = Settings::read(&get);
        assert_eq!(s.columns, 7);
        assert!(!s.enabled);
        assert_eq!(s.cheat, CheatMode::Give);
        assert_eq!(s.search.tag, PrefixMode::Enabled);
        assert_eq!(s.search.id, PrefixMode::Disabled);
        assert_eq!(s.keys.uses, "key.keyboard.y");
        assert_eq!(s.keys.recipes, "key.keyboard.r");
        assert_eq!(Settings::read(&|_| None), Settings::default());
    }
}
