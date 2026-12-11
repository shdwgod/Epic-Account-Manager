//! The tray menu as the UI describes it. The UI owns the order and the wording, so both match the
//! home screen and the chosen language; this module only turns that description into menu entries.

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Open,
    Quit,
    Switch(String),
}

pub const OPEN_ID: &str = "open";
pub const QUIT_ID: &str = "quit";
const ACCOUNT_PREFIX: &str = "account:";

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
        Menu { accounts, open: text_or(arg, "open", "Open"), quit: text_or(arg, "quit", "Quit") }
    }

    pub fn action(&self, id: &str) -> Option<Action> {
        match id {
            OPEN_ID => Some(Action::Open),
            QUIT_ID => Some(Action::Quit),
            _ => {
                let index: usize = id.strip_prefix(ACCOUNT_PREFIX)?.parse().ok()?;
                self.accounts.get(index).map(|account| Action::Switch(account.name.clone()))
            }
        }
    }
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
        assert_eq!(menu.action(&account_id(0)), Some(Action::Switch("Main".into())));
        assert_eq!(menu.action(&account_id(9)), None, "the list changed under the open menu");
        assert_eq!(menu.action("nonsense"), None);
    }
}
