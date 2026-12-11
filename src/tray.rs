//! The tray menu as the UI describes it. The UI owns the order and the wording, so both match the
//! home screen and the chosen language; this module only resolves what was clicked and decides
//! where the popup goes.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub name: String,
    pub label: String,
    pub checked: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    pub accounts: Vec<Account>,
    pub open: String,
    pub quit: String,
    /// The description as the UI sent it; the popup page draws from it.
    raw: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Open,
    Quit,
    Add,
    Settings,
    Switch(String),
    Edit(String),
}

pub const OPEN_ID: &str = "open";
pub const QUIT_ID: &str = "quit";
pub const ADD_ID: &str = "add";
pub const SETTINGS_ID: &str = "settings";
const ACCOUNT_PREFIX: &str = "account:";
const EDIT_PREFIX: &str = "edit:";
/// A tooltip is 128 UTF-16 units including the terminator, and Windows cuts it off without a word.
const TOOLTIP_UNITS: usize = 120;

pub fn account_id(index: usize) -> String {
    format!("{ACCOUNT_PREFIX}{index}")
}

/// Windows menus read `&` as a mnemonic marker and a tab as the start of a shortcut column.
fn label(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect::<String>().replace('&', "&&")
}

fn text_or(arg: &Value, key: &str, fallback: &str) -> String {
    label(arg.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(fallback))
}

impl Menu {
    pub fn from_arg(arg: &Value) -> Menu {
        let flag = |v: &Value, key: &str| v.get(key).and_then(Value::as_bool).unwrap_or(false);
        let accounts = arg
            .get("accounts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let name = entry.get("name")?.as_str()?;
                Some(Account {
                    name: name.to_string(),
                    label: label(name),
                    checked: flag(entry, "checked"),
                    enabled: flag(entry, "enabled"),
                })
            })
            .collect();
        Menu { accounts, open: text_or(arg, "open", "Open"), quit: text_or(arg, "quit", "Quit"), raw: arg.clone() }
    }

    pub fn json(&self) -> String {
        self.raw.to_string()
    }

    /// What the tray icon says when hovered: the app, and under it the account that is signed in.
    /// The name is kept whole while it fits and ends in an ellipsis when it does not.
    pub fn tooltip(&self, title: &str) -> String {
        let Some(active) = self.accounts.iter().find(|account| account.checked) else {
            return title.to_string();
        };
        let name: String = active.name.chars().filter(|c| !c.is_control()).collect();
        let name = name.trim();
        if name.is_empty() {
            return title.to_string();
        }
        let room = TOOLTIP_UNITS.saturating_sub(title.encode_utf16().count() + 1);
        let mut shown = String::new();
        let mut used = 0;
        for c in name.chars() {
            used += c.len_utf16();
            if used > room {
                // One unit is left for the ellipsis.
                while shown.encode_utf16().count() + 1 > room {
                    shown.pop();
                }
                shown.push('…');
                return format!("{title}\n{shown}");
            }
            shown.push(c);
        }
        format!("{title}\n{shown}")
    }

    pub fn action(&self, id: &str) -> Option<Action> {
        match id {
            OPEN_ID => Some(Action::Open),
            QUIT_ID => Some(Action::Quit),
            ADD_ID => Some(Action::Add),
            SETTINGS_ID => Some(Action::Settings),
            _ => {
                if let Some(index) = id.strip_prefix(EDIT_PREFIX) {
                    return self.accounts.get(index.parse::<usize>().ok()?).map(|account| Action::Edit(account.name.clone()));
                }
                let index: usize = id.strip_prefix(ACCOUNT_PREFIX)?.parse().ok()?;
                // A native menu cannot select a disabled entry; the popup has to refuse it as well.
                self.accounts.get(index).filter(|account| account.enabled).map(|account| Action::Switch(account.name.clone()))
            }
        }
    }
}

/// A rectangle in physical screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn center(&self) -> (i32, i32) {
        ((self.left + self.right) / 2, (self.top + self.bottom) / 2)
    }
}

/// Top-left corner for a popup of `size` next to the tray icon `anchor`, kept inside `work` (the
/// screen minus the taskbar). It opens on the side of the icon facing the middle of the screen.
pub fn popup_origin(anchor: Rect, size: (i32, i32), work: Rect) -> (i32, i32) {
    let (width, height) = size;
    let (anchor_x, anchor_y) = anchor.center();
    let x = (anchor_x - width / 2).clamp(work.left, (work.right - width).max(work.left));
    let y = if anchor_y >= (work.top + work.bottom) / 2 {
        anchor.top.min(work.bottom) - height
    } else {
        anchor.bottom.max(work.top)
    };
    (x, y.clamp(work.top, (work.bottom - height).max(work.top)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn menu() -> Menu {
        Menu::from_arg(&json!({
            "accounts": [
                { "name": "Main", "checked": true, "enabled": true },
                { "name": "Tom & Jerry\t1", "checked": false, "enabled": false },
            ],
            "open": "Otwórz",
            "quit": "Zakończ",
        }))
    }

    #[test]
    fn accounts_keep_the_order_and_state_the_ui_sent() {
        let menu = menu();
        assert_eq!(menu.accounts.iter().map(|a| (a.checked, a.enabled)).collect::<Vec<_>>(), [(true, true), (false, false)]);
        assert_eq!((menu.open.as_str(), menu.quit.as_str()), ("Otwórz", "Zakończ"));
    }

    #[test]
    fn a_label_cannot_turn_into_a_mnemonic_or_a_shortcut() {
        let account = &menu().accounts[1];
        assert_eq!(account.label, "Tom && Jerry1");
        assert_eq!(account.name, "Tom & Jerry\t1", "switching uses the real name");
    }

    #[test]
    fn missing_texts_and_nameless_entries_fall_back_safely() {
        let menu = Menu::from_arg(&json!({ "accounts": [{ "checked": true }, 5] }));
        assert!(menu.accounts.is_empty());
        assert_eq!((menu.open.as_str(), menu.quit.as_str()), ("Open", "Quit"));
    }

    #[test]
    fn a_clicked_id_resolves_to_what_it_stands_for() {
        let menu = menu();
        assert_eq!(menu.action(OPEN_ID), Some(Action::Open));
        assert_eq!(menu.action(QUIT_ID), Some(Action::Quit));
        assert_eq!(menu.action(ADD_ID), Some(Action::Add));
        assert_eq!(menu.action(SETTINGS_ID), Some(Action::Settings));
        assert_eq!(menu.action(&account_id(0)), Some(Action::Switch("Main".into())));
        assert_eq!(menu.action("edit:1"), Some(Action::Edit("Tom & Jerry\t1".into())));
        assert_eq!(menu.action(&account_id(9)), None, "the list changed under the open menu");
        assert_eq!(menu.action("edit:9"), None);
        assert_eq!(menu.action("nonsense"), None);
    }

    #[test]
    fn a_disabled_account_cannot_be_switched_to_but_can_be_edited() {
        let menu = menu();
        assert_eq!(menu.action(&account_id(1)), None);
        assert_eq!(menu.action("edit:1"), Some(Action::Edit("Tom & Jerry\t1".into())));
    }

    #[test]
    fn the_tooltip_names_the_signed_in_account_under_the_app() {
        assert_eq!(menu().tooltip("Epic Account Manager"), "Epic Account Manager\nMain");
    }

    #[test]
    fn the_tooltip_is_just_the_app_without_a_signed_in_account() {
        let menu = Menu::from_arg(&json!({ "accounts": [{ "name": "Main", "enabled": true }] }));
        assert_eq!(menu.tooltip("Epic Account Manager"), "Epic Account Manager");
        assert_eq!(Menu::from_arg(&json!({})).tooltip("Epic Account Manager"), "Epic Account Manager");
    }

    #[test]
    fn the_tooltip_shows_the_real_name_not_the_menu_label() {
        let menu = Menu::from_arg(&json!({ "accounts": [{ "name": "Tom & Jerry\t1\n", "checked": true }] }));
        assert_eq!(menu.tooltip("App"), "App\nTom & Jerry1");
    }

    #[test]
    fn a_long_tooltip_is_cut_to_what_windows_keeps() {
        for name in ["x".repeat(500), "😀".repeat(200), "ł".repeat(119)] {
            let menu = Menu::from_arg(&json!({ "accounts": [{ "name": name, "checked": true }] }));
            let tooltip = menu.tooltip("Epic Account Manager");
            assert!(tooltip.encode_utf16().count() < 128, "{} units", tooltip.encode_utf16().count());
            assert!(tooltip.starts_with("Epic Account Manager\n"));
            assert!(tooltip.ends_with('…'));
        }
    }

    #[test]
    fn a_tooltip_that_fits_is_left_alone() {
        let menu = Menu::from_arg(&json!({ "accounts": [{ "name": "😀".repeat(40), "checked": true }] }));
        assert_eq!(menu.tooltip("App"), format!("App\n{}", "😀".repeat(40)));
    }

    #[test]
    fn the_popup_gets_the_description_untouched() {
        let arg = json!({ "accounts": [{ "name": "Main", "lastUsed": "2026-12-01 10:00" }], "text": { "add": "Add account" } });
        assert_eq!(serde_json::from_str::<Value>(&Menu::from_arg(&arg).json()).unwrap(), arg);
    }

    const WORK: Rect = Rect { left: 0, top: 0, right: 1920, bottom: 1040 };
    const SIZE: (i32, i32) = (336, 400);

    fn icon(x: i32, y: i32) -> Rect {
        Rect { left: x, top: y, right: x + 24, bottom: y + 24 }
    }

    #[test]
    fn the_popup_opens_above_an_icon_in_a_bottom_taskbar() {
        assert_eq!(popup_origin(icon(1700, 1040), SIZE, WORK), (1712 - 168, 1040 - 400));
    }

    #[test]
    fn the_popup_opens_below_an_icon_in_a_top_taskbar() {
        let work = Rect { top: 48, ..WORK };
        assert_eq!(popup_origin(icon(1700, 12), SIZE, work).1, 48);
    }

    #[test]
    fn the_popup_stays_inside_the_work_area() {
        assert_eq!(popup_origin(icon(1900, 1040), SIZE, WORK).0, 1920 - 336);
        assert_eq!(popup_origin(icon(0, 1040), SIZE, WORK).0, 0);
        assert_eq!(popup_origin(icon(1700, 1040), (336, 2000), WORK).1, 0, "a popup taller than the screen sticks to its top");
    }
}
