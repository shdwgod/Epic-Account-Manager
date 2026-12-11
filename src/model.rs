use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn yes() -> bool {
    true
}
fn is_false(b: &bool) -> bool {
    !*b
}

/// One saved account in `accounts.json` (field names match the Electron version).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub v: u8,
    pub username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_username: Option<String>,
    pub token_encrypted: String,
    #[serde(default)]
    pub saved: Option<String>,
    #[serde(default)]
    pub last_used: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// Pinned profiles are listed first.
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
    /// Accent colour (hue, 0-359) chosen by the user; `None` = derived from the name by the UI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hue: Option<u16>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "yes")]
    pub launch_after_switch: bool,
    #[serde(default)]
    pub epic_path: String,
    #[serde(default)]
    pub active_profile: Option<String>,
    /// Closing the window hides it instead of exiting.
    #[serde(default)]
    pub close_to_tray: bool,
    /// Games offered for quick launch (`InstalledGame::id`), chosen in Settings.
    #[serde(default)]
    pub quick_games: Vec<String>,
    /// The one of `quick_games` that is closed and started again on every switch.
    #[serde(default)]
    pub quick_game: Option<String>,
    /// Ask before a switch with a quick game closes a running one.
    #[serde(default = "yes")]
    pub confirm_game_close: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            launch_after_switch: true,
            epic_path: String::new(),
            active_profile: None,
            close_to_tray: false,
            quick_games: Vec::new(),
            quick_game: None,
            confirm_game_close: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Db {
    #[serde(default)]
    pub accounts: BTreeMap<String, Profile>,
    #[serde(default)]
    pub settings: Settings,
}

/// Decrypted profile payload: the credential blob plus the session snapshot (`files`).
///
/// `cred` is missing for a session the Launcher sealed into `auth.json` instead of Windows
/// Credential Manager. Builds from before that change cannot parse such a payload and refuse
/// the profile, rather than restoring half a session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Opened {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cred: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<BTreeMap<String, String>>,
}

/// What the Windows Credential Manager entry holds. Its UserName field is a credential label,
/// not the identity of the Epic account.
#[derive(Debug, Clone)]
pub struct Token {
    pub username: String,
    pub blob_hex: String,
}
