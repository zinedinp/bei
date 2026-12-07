//! The overlay's tooltip lines, as JEI words and styles them (with `§` codes).

use super::toggles::Toggles;
use crate::text::Lang;

/// Gold (`ChatFormatting.GOLD`).
const GOLD: &str = "§6";
const RED: &str = "§c";
const DARK_GREEN: &str = "§2";

/// The mouse buttons in key combos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouse {
    Left,
    Right,
}

/// `key.keyboard.o` as vanilla shows it ("O", "Page Down").
#[must_use]
pub fn key_name(lang: &dyn Lang, key: &str) -> String {
    let shown = lang.tr(key, &[]);
    if shown != key {
        return shown;
    }
    key.rsplit_once("key.keyboard.")
        .map_or(shown.clone(), |(_, name)| name.replace('.', " "))
        .to_uppercase()
}

/// A key with Control held (`jei.key.combo.control`).
#[must_use]
pub fn with_control(lang: &dyn Lang, name: &str) -> String {
    lang.tr("bei.key.combo.control", &[name.to_owned()])
}

#[must_use]
pub fn mouse(lang: &dyn Lang, button: Mouse) -> String {
    let key = match button {
        Mouse::Left => "bei.key.mouse.left",
        Mouse::Right => "bei.key.mouse.right",
    };
    lang.tr(key, &[])
}

/// `JeiTooltip.createKeyUsageComponent`: grey italics, the key in bold.
#[must_use]
pub fn usage(lang: &dyn Lang, text: &str, key: &str) -> String {
    format!("§7§o{}", lang.tr(text, &[format!("§l{key}§7§o")]))
}

/// What the config button says (`ConfigButtonController.getTooltips`).
pub struct ConfigState<'a> {
    /// Control+`toggle` shows the overlay again; `None` while it shows.
    pub hidden_by: Option<&'a str>,
    /// The list has room beside the menu.
    pub room: bool,
    /// The list waits for a search (`isListHiddenWhenNotSearching`).
    pub waiting: bool,
    pub toggles: Toggles,
    /// The key toggling cheat mode, if bound.
    pub cheat_key: Option<&'a str>,
}

/// The config button's lines; a click opens the config screen at once, as
/// JEI's does without its quick menu (`jei.tooltip.config.open.full.direct`).
#[must_use]
pub fn config(lang: &dyn Lang, state: &ConfigState) -> Vec<String> {
    let mut lines = vec![lang.tr("bei.tooltip.config", &[])];
    let control = |button| with_control(lang, &mouse(lang, button));
    if state.hidden_by.is_none() {
        lines.push(format!("§7{}", lang.tr("bei.tooltip.config.open", &[])));
    }
    if let Some(toggle) = state.hidden_by {
        lines.push(format!(
            "{GOLD}{}",
            lang.tr("bei.tooltip.ingredient.list.disabled", &[])
        ));
        lines.push(usage(
            lang,
            "bei.tooltip.ingredient.list.disabled.how.to.fix",
            &with_control(lang, &key_name(lang, toggle)),
        ));
    } else if !state.room {
        lines.push(format!(
            "{GOLD}{}",
            lang.tr("bei.tooltip.not.enough.space", &[])
        ));
    } else if state.waiting {
        lines.push(format!(
            "{GOLD}{}",
            lang.tr("bei.tooltip.ingredient.list.hidden.when.not.searching", &[])
        ));
    }
    if state.hidden_by.is_none() && state.toggles.contains(Toggles::HIDE_UNTIL_SEARCH) {
        lines.push(usage(
            lang,
            "bei.tooltip.ingredient.list.show.always.hotkey",
            &control(Mouse::Right),
        ));
    }
    if state.toggles.contains(Toggles::CHEATING) {
        lines.push(format!(
            "{RED}{}",
            lang.tr("bei.tooltip.cheat.mode.button.enabled", &[])
        ));
        lines.push(match state.cheat_key {
            Some(key) => usage(
                lang,
                "bei.tooltip.cheat.mode.how.to.disable.hotkey",
                &key_name(lang, key),
            ),
            None => usage(
                lang,
                "bei.tooltip.cheat.mode.how.to.disable.hover.config.button.hotkey",
                &control(Mouse::Left),
            ),
        });
    }
    lines
}

/// The bookmark button's lines (`BookmarkButtonController.getTooltips`);
/// `key` is the bookmark key, if bound.
#[must_use]
pub fn bookmarks(lang: &dyn Lang, on: bool, room: bool, key: Option<&str>) -> Vec<String> {
    let title = if on {
        "bei.tooltip.bookmarks.disable"
    } else {
        "bei.tooltip.bookmarks.enable"
    };
    let mut lines = vec![lang.tr(title, &[])];
    match key {
        None => lines.push(format!(
            "{RED}{}",
            lang.tr("bei.tooltip.bookmarks.usage.nokey", &[])
        )),
        Some(_) if !room => lines.push(format!(
            "{GOLD}{}",
            lang.tr("bei.tooltip.bookmarks.not.enough.space", &[])
        )),
        Some(key) => lines.push(usage(
            lang,
            "bei.tooltip.bookmarks.usage.key",
            &key_name(lang, key),
        )),
    }
    lines
}

/// The history button's lines (`LookupHistoryButtonController.getTooltips`).
#[must_use]
pub fn history(lang: &dyn Lang, on: bool) -> Vec<String> {
    let title = if on {
        "bei.tooltip.lookup_history.disable"
    } else {
        "bei.tooltip.lookup_history.enable"
    };
    vec![
        lang.tr(title, &[]),
        format!("§7§o{}", lang.tr("bei.tooltip.lookup_history.usage", &[])),
    ]
}

/// Under a listed stack in edit mode (`IngredientGridTooltipHelper.addEditModeInfoToTooltip`).
#[must_use]
pub fn edit_mode(lang: &dyn Lang) -> Vec<String> {
    let control = |button| with_control(lang, &mouse(lang, button));
    vec![
        String::new(),
        format!("{DARK_GREEN}{}", lang.tr("bei.edit_mode.description", &[])),
        usage(
            lang,
            "bei.edit_mode.description.hide",
            &control(Mouse::Left),
        ),
        usage(
            lang,
            "bei.edit_mode.description.hide.wild",
            &control(Mouse::Right),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Keys;

    #[test]
    fn keys_and_lines() {
        assert_eq!(key_name(&Keys, "key.keyboard.o"), "O");
        assert_eq!(key_name(&Keys, "key.keyboard.page.down"), "PAGE DOWN");
        assert_eq!(
            usage(&Keys, "bei.x", "A"),
            "§7§obei.x(§lA§7§o)",
            "the key in bold, then back to grey italics"
        );
        let state = ConfigState {
            hidden_by: Some("key.keyboard.o"),
            room: true,
            waiting: false,
            toggles: Toggles::CHEATING,
            cheat_key: None,
        };
        let lines = config(&Keys, &state);
        assert_eq!(lines.len(), 5);
        assert_eq!(
            lines[2],
            "§7§obei.tooltip.ingredient.list.disabled.how.to.fix(§lbei.key.combo.control(O)§7§o)"
        );
        let shown = ConfigState {
            hidden_by: None,
            cheat_key: Some("key.keyboard.k"),
            ..state
        };
        let lines = config(&Keys, &shown);
        assert_eq!(
            lines[1], "§7bei.tooltip.config.open",
            "a click opens the config"
        );
        assert_eq!(
            lines[3], "§7§obei.tooltip.cheat.mode.how.to.disable.hotkey(§lK§7§o)",
            "the bound key, as JEI names it"
        );
        assert_eq!(edit_mode(&Keys).len(), 4);
        assert!(bookmarks(&Keys, false, true, None)[1].starts_with(RED));
    }
}
