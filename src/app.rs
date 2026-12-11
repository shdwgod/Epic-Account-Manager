//! Application commands (the IPC handlers the UI talks to through `window.api`).
//! Every command returns `{ "ok": true, "data": ... }` or `{ "ok": false, "error": "..." }`.

use crate::crypto;
use crate::error::{Error, Result};
use crate::games::{self, InstalledGame};
use crate::launcher::{self, GameChoice};
use crate::model::{Db, Opened, Profile, Token};
use crate::platform::{Icon, Platform};
use crate::snapshot::{self, Cleared};
use crate::store::Store;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};

const MAX_IMAGE_BYTES: u64 = 15 * 1024 * 1024;
const MAX_QUICK_GAMES: usize = 50;
const MAX_AVATAR_LEN: usize = 500_000;
const PNG_PREFIX: &str = "data:image/png;base64,";
const LEGACY_PASSWORD_PROFILE: &str =
    "This profile was saved with a password by an older version. Sign in to that account and save it again.";

/// What the quick launch setting means right now.
struct QuickGame {
    /// A game is chosen, whether or not it is still installed.
    chosen: bool,
    game: Option<InstalledGame>,
    /// Every offered game that is installed.
    offered: Vec<InstalledGame>,
}

pub struct App {
    platform: Arc<dyn Platform>,
    store: Store,
    /// Held by every command that changes `accounts.json`. Each of them reads the file, changes
    /// it and writes it back, so two at once would lose one of the changes (a rename made while
    /// a switch is closing the Launcher, for instance).
    ops: Mutex<()>,
}

fn png_data_url(icon: &Icon) -> Option<String> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, icon.width, icon.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&icon.rgba).ok()?;
    writer.finish().ok()?;
    Some(format!("{PNG_PREFIX}{}", STANDARD.encode(bytes)))
}

fn arg_str<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// What to do with a running game when the Launcher has to be closed (`"close"` or `"keep"`;
/// anything else means the user has not been asked yet).
fn game_choice(v: &Value) -> GameChoice {
    GameChoice::from_arg(v.get("game").and_then(Value::as_str))
}

/// A string argument that is `null`, missing or empty counts as "not given".
fn arg_opt<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

fn envelope(r: Result<Value>) -> Value {
    match r {
        Ok(data) => json!({ "ok": true, "data": data }),
        Err(e) => json!({ "ok": false, "error": e.to_value() }),
    }
}

fn now_str() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()
}

impl App {
    pub fn new(platform: Arc<dyn Platform>) -> Self {
        let store = Store::new(platform.data_dir());
        migrate_legacy_data(&*platform, &store);
        App { platform, store, ops: Mutex::new(()) }
    }

    /// For `save` and `switch`, which can take seconds: refuse instead of queueing up behind them.
    fn lock(&self) -> Result<MutexGuard<'_, ()>> {
        match self.ops.try_lock() {
            Ok(guard) => Ok(guard),
            Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => Err(Error::app("busy", "Another operation is in progress.")),
        }
    }

    /// For the quick commands (rename, remove, settings, ...): wait for a running `save` or
    /// `switch` to finish rather than writing over its result, or having it write over theirs.
    fn wait_lock(&self) -> MutexGuard<'_, ()> {
        self.ops.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn close_to_tray(&self) -> bool {
        self.store.load().is_ok_and(|db| db.settings.close_to_tray)
    }

    /// Exiting in the middle of a switch would leave the Launcher with half a session.
    pub fn wait_idle(&self) {
        drop(self.wait_lock());
    }

    /// Run one command by name. Never panics on bad input; always returns an envelope.
    pub fn call(&self, cmd: &str, arg: &Value) -> Value {
        envelope(self.dispatch(cmd, arg))
    }

    fn dispatch(&self, cmd: &str, arg: &Value) -> Result<Value> {
        match cmd {
            "state" => Ok(self.public_state(&self.store.load()?)),
            "status" => self.status(),
            "save" => {
                let _g = self.lock()?;
                self.save(arg)
            }
            "switch" => {
                let _g = self.lock()?;
                self.switch(arg)
            }
            "rename" | "remove" | "settings" | "setAvatar" | "setMeta" => {
                let _g = self.wait_lock();
                match cmd {
                    "rename" => self.rename(arg),
                    "remove" => self.remove(arg),
                    "settings" => self.settings(arg),
                    "setAvatar" => self.set_avatar(arg),
                    _ => self.set_meta(arg),
                }
            }
            "launch" => {
                self.start_epic(&self.store.load()?)?;
                Ok(json!(true))
            }
            "games" => Ok(self.games()),
            "openDataFolder" => {
                std::fs::create_dir_all(self.store.dir())?;
                self.platform.open_folder(self.store.dir())?;
                Ok(json!(true))
            }
            other => Err(Error::unexpected(format!("unknown command '{other}'"))),
        }
    }

    // ---- helpers -----------------------------------------------------------

    fn epic_path(&self, db: &Db) -> Option<PathBuf> {
        let p = &db.settings.epic_path;
        if !p.is_empty() && Path::new(p).exists() {
            Some(PathBuf::from(p))
        } else {
            self.platform.find_epic_exe()
        }
    }

    fn start_epic(&self, db: &Db) -> Result<()> {
        let exe = self
            .epic_path(db)
            .ok_or_else(|| Error::app("launcher_not_found", "Epic Games Launcher not found. Set its path in Settings."))?;
        self.platform.start_epic(&exe)
    }

    fn installed_games(&self) -> Vec<InstalledGame> {
        games::discover(&self.platform.epic_data_dir(), self.platform.classic_installed_file().as_deref())
    }

    /// The games Settings and the tray can offer.
    fn games(&self) -> Value {
        let games = self.installed_games().into_iter().map(|game| {
            let icon = game.exe.as_deref().and_then(|exe| self.platform.executable_icon(exe));
            json!({ "id": game.id, "name": game.name, "icon": icon.as_ref().and_then(png_data_url) })
        });
        Value::Array(games.collect())
    }

    /// The game to start after a switch: the chosen one, when it is offered and still installed.
    /// Every offered game comes along, for finding one an earlier switch left running.
    fn quick_game(&self, db: &Db) -> QuickGame {
        let Some(chosen) = db.settings.quick_game.as_ref().filter(|id| db.settings.quick_games.contains(id)) else {
            return QuickGame { chosen: false, game: None, offered: Vec::new() };
        };
        let installed = self.installed_games();
        let offered: Vec<InstalledGame> = installed.into_iter().filter(|game| db.settings.quick_games.contains(&game.id)).collect();
        QuickGame { chosen: true, game: offered.iter().find(|game| &game.id == chosen).cloned(), offered }
    }

    fn is_running(&self, game: &InstalledGame) -> Result<bool> {
        Ok(!launcher::processes_in(&*self.platform, &[game.dir.as_str()])?.is_empty())
    }

    fn public_state(&self, db: &Db) -> Value {
        let mut profiles: Vec<(&String, &Profile)> = db.accounts.iter().collect();
        profiles.sort_by_key(|(name, _)| name.to_lowercase());
        let profiles: Vec<Value> = profiles
            .into_iter()
            .map(|(name, p)| {
                json!({
                    "name": name,
                    "username": p.username,
                    "saved": p.saved,
                    "lastUsed": p.last_used,
                    "avatar": p.avatar,
                    // Saved by an older version with a password; has to be saved again.
                    "legacy": p.v != 4,
                    "pinned": p.pinned,
                    "hue": p.hue,
                    "note": p.note,
                })
            })
            .collect();
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "profiles": profiles,
            "settings": {
                "launchAfterSwitch": db.settings.launch_after_switch,
                "closeToTray": db.settings.close_to_tray,
                "confirmGameClose": db.settings.confirm_game_close,
                "quickGames": db.settings.quick_games,
                "quickGame": db.settings.quick_game,
                "epicPath": db.settings.epic_path,
                "resolvedEpicPath": self.epic_path(db).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            }
        })
    }

    /// Profiles are protected by Windows DPAPI only. Older password-protected profiles
    /// (v1-v3) are no longer opened; the user signs in and saves them again.
    fn open_profile(&self, prof: &Profile) -> Result<Opened> {
        if prof.v != 4 {
            return Err(Error::app("profile_legacy_password", LEGACY_PASSWORD_PROFILE));
        }
        let p: &dyn crypto::Protector = &*self.platform;
        Ok(serde_json::from_str(&crypto::decrypt_open(p, &prof.token_encrypted)?)?)
    }

    fn profile_email(&self, profile: &Profile) -> Option<String> {
        if profile.username.contains('@') {
            return Some(profile.username.clone());
        }
        let opened = self.open_profile(profile).ok()?;
        snapshot::read_email_from_snapshot(opened.files.as_ref()?)
    }

    /// Reuse an existing profile by Epic email, including profiles saved by older versions.
    fn profile_name_for(&self, db: &Db, email: &str, display_name: Option<String>) -> String {
        if let Some(active) = db.settings.active_profile.as_ref() {
            if db.accounts.get(active).and_then(|profile| self.profile_email(profile)).is_some_and(|saved| saved.eq_ignore_ascii_case(email)) {
                return active.clone();
            }
        }
        if let Some((name, _)) = db.accounts.iter().find(|(_, profile)| {
            self.profile_email(profile).is_some_and(|saved| saved.eq_ignore_ascii_case(email))
        }) {
            return name.clone();
        }
        let base = display_name.unwrap_or_else(|| email.to_string());
        let mut name = base.clone();
        let mut n = 2;
        while db.accounts.contains_key(&name) {
            name = format!("{base} ({n})");
            n += 1;
        }
        name
    }

    // ---- commands ----------------------------------------------------------

    fn status(&self) -> Result<Value> {
        let db = self.store.load()?;
        let epic_dir = self.platform.epic_data_dir();
        let username = snapshot::read_email(&epic_dir);
        let mut active: Option<String> = None;
        if let Some(email) = &username {
            let marked = db.settings.active_profile.as_ref().filter(|name| {
                db.accounts.get(*name).and_then(|profile| self.profile_email(profile))
                    .is_some_and(|saved| saved.eq_ignore_ascii_case(email))
            });
            if let Some(name) = marked {
                active = Some(name.clone());
            } else {
                let same: Vec<&String> = db.accounts.iter()
                    .filter(|(_, profile)| self.profile_email(profile).is_some_and(|saved| saved.eq_ignore_ascii_case(email)))
                    .map(|(name, _)| name)
                    .collect();
                if same.len() == 1 {
                    active = Some(same[0].clone());
                }
            }
        }
        let display_name = username.as_ref().and_then(|_| snapshot::read_display_name(&epic_dir));
        Ok(json!({
            "username": username,
            "displayName": display_name,
            "activeProfile": active,
            "epicRunning": self.platform.epic_running(),
        }))
    }

    /// Saves the account the Launcher is signed in to. The profile is named after the Epic
    /// display name (from `auth.json`); passing `name` refreshes that existing profile instead.
    fn save(&self, arg: &Value) -> Result<Value> {
        let mut db = self.store.load()?;
        let requested = arg_opt(arg, "name").map(str::to_string);
        if let Some(name) = &requested {
            if !db.accounts.contains_key(name) {
                return Err(Error::app("profile_not_found", "Profile does not exist."));
            }
        }

        let was_running = self.platform.epic_running();
        if was_running {
            // Fails with `game_running` before anything is closed when a game is open and the
            // user has not chosen what to do with it yet.
            launcher::close(&*self.platform, game_choice(arg))?;
        }

        let result = (|| {
            let epic_dir = self.platform.epic_data_dir();
            // Launcher 0.127+ keeps a session that is too long for Credential Manager sealed in
            // auth.json instead, so either of the two is a session worth saving.
            let cur = self.platform.read_token().filter(|token| !token.blob_hex.is_empty());
            if cur.is_none() && !snapshot::has_sealed_token(&epic_dir) {
                return Err(Error::app("no_epic_token", "No Epic Games token found. Sign in to the Launcher first (with \"Remember me\" enabled)."));
            }
            let email = snapshot::read_email(&epic_dir)
                .ok_or_else(|| Error::app("account_unidentified", "Could not identify the Epic account. Sign in again and wait for the Launcher to finish loading, then try again."))?;
            if let Some(name) = requested.as_ref() {
                match db.accounts.get(name).and_then(|profile| self.profile_email(profile)) {
                    Some(saved) if saved.eq_ignore_ascii_case(&email) => {}
                    Some(_) => {
                        return Err(Error::app("account_mismatch", "The Launcher is signed in to a different Epic account. Switch to the matching account before updating this profile."));
                    }
                    None => {
                        return Err(Error::app("account_unverified", "Could not verify which Epic account this profile belongs to. The profile was not changed."));
                    }
                }
            }
            let display_name = snapshot::read_display_name(&epic_dir);
            let snapshot = snapshot::capture(&epic_dir, cur.as_ref().map(|token| token.blob_hex.as_str()))?;
            let p: &dyn crypto::Protector = &*self.platform;
            let token_encrypted = crypto::encrypt_open(p, &snapshot)?;
            let name = match requested.as_ref() {
                Some(name) => name.clone(),
                None => self.profile_name_for(&db, &email, display_name),
            };

            let previous = db.accounts.get(&name).cloned();
            db.accounts.insert(
                name.clone(),
                Profile {
                    v: 4,
                    username: email,
                    credential_username: cur.map(|token| token.username),
                    token_encrypted,
                    saved: Some(now_str()),
                    last_used: previous.as_ref().and_then(|profile| profile.last_used.clone()),
                    avatar: previous.as_ref().and_then(|profile| profile.avatar.clone()),
                    pinned: previous.as_ref().is_some_and(|profile| profile.pinned),
                    hue: previous.as_ref().and_then(|profile| profile.hue),
                    note: previous.as_ref().map(|profile| profile.note.clone()).unwrap_or_default(),
                },
            );
            db.settings.active_profile = Some(name.clone());
            self.store.save(&db)?;
            let mut state = self.public_state(&db);
            state["saved"] = Value::String(name);
            Ok(state)
        })();

        if was_running {
            let _ = self.start_epic(&db);
        }

        result
    }

    fn switch(&self, arg: &Value) -> Result<Value> {
        let name = arg_str(arg, "name").to_string();
        let mut db = self.store.load()?;
        let prof = db.accounts.get(&name).cloned().ok_or_else(|| Error::app("profile_not_found", "Profile does not exist."))?;

        let opened = self.open_profile(&prof)?;
        let files = opened.files.unwrap_or_default();

        let was_running = self.platform.epic_running();
        let quick = self.quick_game(&db);
        let mut choice = game_choice(arg);
        if quick.game.is_some() && choice == GameChoice::Ask && !db.settings.confirm_game_close {
            choice = GameChoice::Close;
        }
        // The Launcher's own check cannot see a game an earlier switch left running, so ask about it here.
        if quick.game.is_some() && choice == GameChoice::Ask {
            let mut running = Vec::new();
            for game in &quick.offered {
                if self.is_running(game)? {
                    running.push(game.name.as_str());
                }
            }
            if !running.is_empty() {
                return Err(launcher::game_running(running.join(", ")));
            }
        }
        launcher::close(&*self.platform, choice)?;
        if quick.game.is_some() && choice == GameChoice::Close {
            let dirs: Vec<&str> = quick.offered.iter().map(|game| game.dir.as_str()).collect();
            launcher::close_in_folders(&*self.platform, &dirs)?;
        }
        let epic_dir = self.platform.epic_data_dir();
        let previous_token = self.platform.read_token();
        let cleared = snapshot::clear_session(&epic_dir, self.store.dir());
        if snapshot::auth_left_behind(&cleared.failed) {
            // The old session is still in place, so writing the new one on top of it would mix the
            // two. Stop here and give the user their Launcher back.
            let detail = cleared.failed.join(", ");
            self.roll_back(&db, &cleared, previous_token, was_running)?;
            return Err(Error::app_detail(
                "session_locked",
                format!("The Launcher's session files are still in use ({detail}), so nothing was changed. Make sure the Launcher is closed completely and try again."),
                detail,
            ));
        }
        let written = (|| {
            match opened.cred.as_deref() {
                Some(blob) => self.platform.write_token(prof.credential_username.as_deref().unwrap_or("credentials"), blob)?,
                // A session sealed in auth.json has no credential. The previous account's entry must
                // not outlive the switch, or the Launcher could sign in with it instead.
                None => self.platform.delete_token()?,
            }
            snapshot::restore(&epic_dir, &files)
        })();
        if let Err(error) = written {
            self.roll_back(&db, &cleared, previous_token, was_running)?;
            return Err(error);
        }

        if let Some(entry) = db.accounts.get_mut(&name) {
            entry.last_used = Some(now_str());
        }
        db.settings.active_profile = Some(name);
        self.store.save(&db)?;

        // The session is already switched at this point, so a game or a launcher that cannot be
        // started is reported as a warning, not as a failed switch.
        let mut warnings = Vec::new();
        let mut game_started = false;
        if quick.chosen {
            match &quick.game {
                // The user kept it running, so starting it again would only get in the way.
                Some(game) if choice == GameChoice::Keep && self.is_running(game).unwrap_or(false) => {}
                Some(game) => match self.platform.open_uri(&game.uri) {
                    Ok(()) => game_started = true,
                    Err(e) => warnings.push(json!({ "code": "game_launch_failed", "error": e.to_value() })),
                },
                None => warnings.push(json!({ "code": "game_not_found" })),
            }
        }
        let launch_error = if !game_started && db.settings.launch_after_switch { self.start_epic(&db).err() } else { None };

        let mut state = self.public_state(&db);
        if !cleared.failed.is_empty() {
            warnings.push(json!({ "code": "clear_failed", "items": cleared.failed.join(", ") }));
        }
        if let Some(e) = launch_error {
            warnings.push(json!({ "code": "launch_failed", "error": e.to_value() }));
        }
        if !warnings.is_empty() {
            // Codes, not prose: the UI renders each warning in the chosen locale.
            state["warnings"] = Value::Array(warnings);
        }
        Ok(state)
    }

    /// Undo a switch that cannot be finished. The Launcher is only reopened on a whole session.
    fn roll_back(&self, db: &Db, cleared: &Cleared, token: Option<Token>, was_running: bool) -> Result<()> {
        let session = cleared.undo(&self.platform.epic_data_dir()).map_err(Error::from);
        let credential = match token {
            Some(token) => self.platform.write_token(&token.username, &token.blob_hex),
            None => self.platform.delete_token(),
        };
        if session.and(credential).is_err() {
            let backup = cleared.backup.to_string_lossy().into_owned();
            return Err(Error::app_detail(
                "rollback_failed",
                format!("The switch failed and the previous session could not be restored. It is kept in {backup}."),
                backup,
            ));
        }
        if was_running {
            let _ = self.start_epic(db);
        }
        Ok(())
    }

    fn rename(&self, arg: &Value) -> Result<Value> {
        let old = arg_str(arg, "oldName");
        let new = arg_str(arg, "newName").trim().to_string();
        let mut db = self.store.load()?;
        if new.is_empty() {
            return Err(Error::app("name_required", "Enter a name."));
        }
        if !db.accounts.contains_key(old) {
            return Err(Error::app("profile_not_found", "Profile does not exist."));
        }
        if new != old && db.accounts.contains_key(&new) {
            return Err(Error::app("name_taken", "A profile with this name already exists."));
        }
        if new != old {
            if let Some(profile) = db.accounts.remove(old) {
                db.accounts.insert(new.clone(), profile);
            }
            if db.settings.active_profile.as_deref() == Some(old) {
                db.settings.active_profile = Some(new);
            }
            self.store.save(&db)?;
        }
        Ok(self.public_state(&db))
    }

    fn remove(&self, arg: &Value) -> Result<Value> {
        let name = arg_str(arg, "name");
        let mut db = self.store.load()?;
        if db.accounts.remove(name).is_none() {
            return Err(Error::app("profile_not_found", "Profile does not exist."));
        }
        if db.settings.active_profile.as_deref() == Some(name) {
            db.settings.active_profile = None;
        }
        self.store.save(&db)?;
        Ok(self.public_state(&db))
    }

    fn settings(&self, patch: &Value) -> Result<Value> {
        let mut db = self.store.load()?;
        if let Some(b) = patch.get("launchAfterSwitch").and_then(Value::as_bool) {
            db.settings.launch_after_switch = b;
        }
        if let Some(b) = patch.get("closeToTray").and_then(Value::as_bool) {
            db.settings.close_to_tray = b;
        }
        if let Some(b) = patch.get("confirmGameClose").and_then(Value::as_bool) {
            db.settings.confirm_game_close = b;
        }
        if let Some(s) = patch.get("epicPath").and_then(Value::as_str) {
            db.settings.epic_path = s.to_string();
        }
        if let Some(list) = patch.get("quickGames").and_then(Value::as_array) {
            let mut ids: Vec<String> = Vec::new();
            for id in list.iter().filter_map(Value::as_str).filter(|id| !id.is_empty()) {
                if !ids.iter().any(|known| known == id) && ids.len() < MAX_QUICK_GAMES {
                    ids.push(id.to_string());
                }
            }
            db.settings.quick_games = ids;
        }
        match patch.get("quickGame") {
            Some(Value::Null) => db.settings.quick_game = None,
            Some(Value::String(id)) => db.settings.quick_game = Some(id.clone()),
            _ => {}
        }
        // Only an offered game can be the chosen one.
        if db.settings.quick_game.as_ref().is_some_and(|id| !db.settings.quick_games.contains(id)) {
            db.settings.quick_game = None;
        }
        self.store.save(&db)?;
        Ok(self.public_state(&db))
    }

    fn set_avatar(&self, arg: &Value) -> Result<Value> {
        let name = arg_str(arg, "name");
        let mut db = self.store.load()?;
        let entry = db.accounts.get_mut(name).ok_or_else(|| Error::app("profile_not_found", "Profile does not exist."))?;
        match arg.get("avatar") {
            None | Some(Value::Null) => entry.avatar = None,
            Some(Value::String(s)) if valid_avatar(s) => entry.avatar = Some(s.clone()),
            _ => return Err(Error::app("image_invalid", "Invalid image.")),
        }
        self.store.save(&db)?;
        Ok(self.public_state(&db))
    }

    /// Pin / colour of a profile. Both fields are optional; `"hue": null` goes back to the automatic colour.
    fn set_meta(&self, arg: &Value) -> Result<Value> {
        let name = arg_str(arg, "name");
        let mut db = self.store.load()?;
        let entry = db.accounts.get_mut(name).ok_or_else(|| Error::app("profile_not_found", "Profile does not exist."))?;
        if let Some(pinned) = arg.get("pinned").and_then(Value::as_bool) {
            entry.pinned = pinned;
        }
        match arg.get("hue") {
            None => {}
            Some(Value::Null) => entry.hue = None,
            Some(v) => match v.as_u64() {
                Some(h) if h < 360 => entry.hue = Some(h as u16),
                _ => return Err(Error::app("color_invalid", "Invalid color.")),
            },
        }
        if let Some(value) = arg.get("note").and_then(Value::as_str) {
            let note: String = value.chars().filter(|c| !c.is_control()).take(80).collect();
            entry.note = note.trim().to_string();
        }
        self.store.save(&db)?;
        Ok(self.public_state(&db))
    }

    // ---- results of native dialogs (the dialogs themselves live in the shell) ----

    /// The user picked (or cancelled) `EpicGamesLauncher.exe` in the Browse dialog.
    pub fn apply_browse(&self, picked: Option<PathBuf>) -> Value {
        let _g = self.wait_lock();
        envelope((|| {
            let Some(path) = picked else { return Ok(Value::Null) };
            let mut db = self.store.load()?;
            db.settings.epic_path = path.to_string_lossy().into_owned();
            self.store.save(&db)?;
            Ok(self.public_state(&db))
        })())
    }

    /// The user picked (or cancelled) a picture; returns it as a data URL for cropping in the UI.
    pub fn load_image(&self, picked: Option<PathBuf>) -> Value {
        envelope((|| {
            let Some(path) = picked else { return Ok(Value::Null) };
            if std::fs::metadata(&path)?.len() > MAX_IMAGE_BYTES {
                return Err(Error::app("image_too_large", "Image is too large (max 15 MB)."));
            }
            let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            let mime = match ext.as_str() {
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "webp" => "image/webp",
                "gif" => "image/gif",
                "bmp" => "image/bmp",
                _ => return Err(Error::app("image_type_unsupported", "Unsupported image type.")),
            };
            Ok(Value::String(format!("data:{mime};base64,{}", STANDARD.encode(std::fs::read(&path)?))))
        })())
    }
}

/// Older versions kept their data in `%USERPROFILE%\EpicAccountManager`. The first time the
/// new folder has no `accounts.json`, everything is copied over (the old folder is left alone).
fn migrate_legacy_data(platform: &dyn Platform, store: &Store) {
    let Some(old) = platform.legacy_data_dir() else { return };
    if old == store.dir() || !old.join("accounts.json").is_file() || store.dir().join("accounts.json").exists() {
        return;
    }
    let _ = snapshot::copy_dir(&old, store.dir());
}

fn valid_avatar(s: &str) -> bool {
    let Some(body) = s.strip_prefix(PNG_PREFIX) else { return false };
    !body.is_empty() && s.len() <= MAX_AVATAR_LEN && body.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
}
