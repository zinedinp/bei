//! BEI's options from its config (`config.toml`), read live.

use pumpkin_mod_client::config::Value;

use crate::list::toggles::Toggles;
use crate::recipes::order::Sort;

/// How a search prefix counts (`@` mod, `#` tag, `$` tooltip, `%` tab, `&` id, `^` colour).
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
    pub color: PrefixMode,
}

impl Default for SearchModes {
    fn default() -> Self {
        Self {
            mod_name: PrefixMode::RequirePrefix,
            tag: PrefixMode::RequirePrefix,
            tooltip: PrefixMode::Enabled,
            tab: PrefixMode::Disabled,
            id: PrefixMode::Disabled,
            color: PrefixMode::RequirePrefix,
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

/// The saved switches and their options.
pub const SWITCHES: [(Toggles, &str); 3] = [
    (Toggles::EDIT_MODE, "edit_mode"),
    (Toggles::HIDE_UNTIL_SEARCH, "hide_when_not_searching"),
    (Toggles::HISTORY, "lookup_history"),
];

/// A key option left unbound (vanilla's `InputConstants.UNKNOWN`).
pub const UNBOUND: &str = "key.keyboard.unknown";

/// The keys, as vanilla names them; `toggle`, `focus_search` and `copy_id` go with Control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keys {
    pub toggle: String,
    pub focus_search: String,
    pub recipes: String,
    pub uses: String,
    pub bookmark: String,
    pub back: String,
    /// The recipe screen's pages (JEI's `nextRecipePage`).
    pub next_page: String,
    pub previous_page: String,
    /// The list's pages, unbound as JEI's `nextPage`.
    pub list_next_page: String,
    pub list_previous_page: String,
    /// Unbound as JEI's `toggleEditMode`.
    pub toggle_edit_mode: String,
    /// Unbound as JEI's `toggleCheatMode`.
    pub toggle_cheat_mode: String,
    /// Shows or hides the bookmarks, unbound as JEI's `toggleBookmarkOverlay`.
    pub toggle_bookmarks: String,
    /// Copies the id of the item under the mouse (JEI's `copyRecipeId` for ingredients).
    pub copy_id: String,
}

impl Keys {
    /// `key` when it is bound.
    #[must_use]
    pub fn bound(key: &str) -> Option<&str> {
        (!key.is_empty() && key != UNBOUND).then_some(key)
    }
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
            list_next_page: UNBOUND.to_owned(),
            list_previous_page: UNBOUND.to_owned(),
            toggle_edit_mode: UNBOUND.to_owned(),
            toggle_cheat_mode: UNBOUND.to_owned(),
            toggle_bookmarks: UNBOUND.to_owned(),
            copy_id: key("c"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    /// At most this many columns.
    pub columns: usize,
    pub bookmarks: bool,
    /// Cheat mode; the config button and its key save it.
    pub cheat: CheatMode,
    /// `EDIT_MODE`, `HIDE_UNTIL_SEARCH` and `HISTORY` as saved; keys and
    /// the buttons toggle and save them.
    pub start: Toggles,
    /// The recipe screen's sort options (JEI's `recipeSorterStages`).
    pub sort: Sort,
    /// The resource categories: ores, drops and trades.
    pub resources: bool,
    pub search: SearchModes,
    pub keys: Keys,
    /// Categories first in this order, by id (`bei:smelting` or `smelting`);
    /// JEI's `recipe-category-sort-order.ini`.
    pub category_order: Vec<String>,
    /// Categories not shown (JEI's hidden recipe categories).
    pub disabled_categories: Vec<String>,
    /// Recipes not shown, by id; `namespace:*` hides a mod's.
    pub hidden_recipes: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            columns: 9,
            bookmarks: true,
            cheat: CheatMode::Off,
            start: Toggles::NONE,
            sort: Sort::default(),
            resources: true,
            search: SearchModes::default(),
            keys: Keys::default(),
            category_order: Vec::new(),
            disabled_categories: Vec::new(),
            hidden_recipes: Vec::new(),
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
        let list = |id: &str| match get(id) {
            Some(Value::Texts(list)) => list
                .into_iter()
                .map(|t| t.trim().to_owned())
                .filter(|t| !t.is_empty())
                .collect(),
            _ => Vec::new(),
        };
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
            start: SWITCHES
                .into_iter()
                .filter(|&(_, id)| flag(id, false))
                .fold(Toggles::NONE, |start, (toggle, _)| start | toggle),
            sort: Sort {
                bookmarks: flag("recipe_sort_bookmarks", d.sort.bookmarks),
                craftable: flag("recipe_sort_craftable", d.sort.craftable),
            },
            resources: flag("resources", d.resources),
            search: SearchModes {
                mod_name: mode("search_mod", d.search.mod_name),
                tag: mode("search_tag", d.search.tag),
                tooltip: mode("search_tooltip", d.search.tooltip),
                tab: mode("search_tab", d.search.tab),
                id: mode("search_id", d.search.id),
                color: mode("search_color", d.search.color),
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
                list_next_page: key("key_list_next_page", d.keys.list_next_page),
                list_previous_page: key("key_list_previous_page", d.keys.list_previous_page),
                toggle_edit_mode: key("key_toggle_edit_mode", d.keys.toggle_edit_mode),
                toggle_cheat_mode: key("key_toggle_cheat_mode", d.keys.toggle_cheat_mode),
                toggle_bookmarks: key("key_toggle_bookmarks", d.keys.toggle_bookmarks),
                copy_id: key("key_copy_id", d.keys.copy_id),
            },
            category_order: list("category_order"),
            disabled_categories: list("disabled_categories"),
            hidden_recipes: list("hidden_recipes"),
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
            "enabled" | "recipe_sort_craftable" => Some(Value::Boolean(false)),
            "cheat" => Some(Value::Text("give".into())),
            "search_tag" | "search_color" => Some(Value::Text("enabled".into())),
            "key_uses" => Some(Value::Text("key.keyboard.y".into())),
            "lookup_history" => Some(Value::Boolean(true)),
            "hidden_recipes" => Some(Value::Texts(vec![
                " minecraft:stick ".into(),
                String::new(),
            ])),
            "category_order" => Some(Value::Integer(3)),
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
        assert_eq!(s.start, Toggles::HISTORY);
        assert!(s.sort.bookmarks && !s.sort.craftable);
        assert_eq!(s.search.color, PrefixMode::Enabled);
        assert_eq!(
            s.hidden_recipes,
            ["minecraft:stick"],
            "trimmed, blanks left out"
        );
        assert!(s.category_order.is_empty(), "not a list: none");
        assert_eq!(s.keys.copy_id, "key.keyboard.c");
        assert_eq!(Settings::read(&|_| None), Settings::default());
    }
}
