//! End-to-end behaviour of the command layer on a fake OS.

use eam::app::App;
use eam::crypto::{self, Protector};
use eam::error::Result;
use eam::model::Token;
use eam::platform::{Icon, Platform, ProcessInfo};
use eam::snapshot;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The Launcher's process id in the fake process list.
const LAUNCHER_PID: u32 = 1000;

struct Fake {
    root: PathBuf,
    token: Mutex<Option<Token>>,
    icon: Mutex<Option<Icon>>,
    running: Mutex<bool>,
    /// How many times the Launcher process itself was killed.
    kills: Mutex<u32>,
    starts: Mutex<u32>,
    exe: Option<PathBuf>,
    /// Processes besides the Launcher (helpers, games, other apps).
    others: Mutex<Vec<ProcessInfo>>,
    /// Every `kill_process` call as `(pid, whole tree?)`, in order.
    killed: Mutex<Vec<(u32, bool)>>,
    /// Make the process list fail, as if the OS refused to give it.
    listing_fails: Mutex<bool>,
    /// How long the Launcher takes to exit once it was killed.
    exit_delay: Mutex<Duration>,
    /// Writing this credential blob fails; any other one is written as usual.
    rejected_blob: Mutex<Option<String>>,
    /// Leave a file where the `auth` folder belongs when a write is rejected.
    block_auth_on_reject: Mutex<bool>,
    /// Where a process runs from, for the ones that have a known path.
    images: Mutex<std::collections::HashMap<u32, String>>,
    /// Every address handed to the shell, in order.
    opened: Mutex<Vec<String>>,
    /// Make handing an address to the shell fail, as if nothing were registered for its scheme.
    open_fails: Mutex<bool>,
}

impl Fake {
    fn new(root: &Path, with_exe: bool) -> Arc<Self> {
        let exe = root.join("EpicGamesLauncher.exe");
        if with_exe {
            fs::write(&exe, "").unwrap();
        }
        Arc::new(Fake {
            root: root.to_path_buf(),
            token: Mutex::new(None),
            icon: Mutex::new(None),
            running: Mutex::new(false),
            kills: Mutex::new(0),
            starts: Mutex::new(0),
            exe: with_exe.then_some(exe),
            others: Mutex::new(Vec::new()),
            killed: Mutex::new(Vec::new()),
            listing_fails: Mutex::new(false),
            exit_delay: Mutex::new(Duration::ZERO),
            rejected_blob: Mutex::new(None),
            block_auth_on_reject: Mutex::new(false),
            images: Mutex::new(Default::default()),
            opened: Mutex::new(Vec::new()),
            open_fails: Mutex::new(false),
        })
    }

    /// A running process besides the Launcher.
    fn spawn(&self, pid: u32, parent: u32, name: &str) {
        self.others.lock().unwrap().push(ProcessInfo { pid, parent, name: name.to_string() });
    }

    /// A running process that Windows reports a program path for.
    fn spawn_from(&self, pid: u32, parent: u32, name: &str, image: &str) {
        self.spawn(pid, parent, name);
        self.images.lock().unwrap().insert(pid, image.to_string());
    }

    /// Install a game: a folder on disk and a record in the Preview Launcher's list.
    fn install_game(&self, artifact: &str) -> PathBuf {
        let dir = self.root.join("Games").join(artifact);
        fs::create_dir_all(&dir).unwrap();
        let record = json!({
            "installationId": artifact, "complete": true, "dir": dir.to_string_lossy(), "namespace": "ns",
            "itemId": format!("item-{artifact}"), "artifactId": artifact, "launchExecutable": "Game.exe",
            "writtenAt": "2026-12-09T13:00:00Z",
        });
        let file = self.epic_data_dir().join("installations.jsonl");
        fs::create_dir_all(self.epic_data_dir()).unwrap();
        let mut text = fs::read_to_string(&file).unwrap_or_else(|_| "{\"version\":1}\n".to_string());
        text.push_str(&format!("{record}\n"));
        fs::write(&file, text).unwrap();
        dir
    }

    fn opened(&self) -> Vec<String> {
        self.opened.lock().unwrap().clone()
    }

    /// Is the process (other than the Launcher) still running?
    fn alive(&self, pid: u32) -> bool {
        self.others.lock().unwrap().iter().any(|p| p.pid == pid)
    }

    fn killed(&self) -> Vec<(u32, bool)> {
        self.killed.lock().unwrap().clone()
    }

    /// The Launcher is running with its WebView2 (and a Launcher-unrelated WebView2 of another app).
    fn launcher_with_helpers(&self) {
        *self.running.lock().unwrap() = true;
        self.spawn(2001, LAUNCHER_PID, "msedgewebview2.exe");
        self.spawn(2002, 2001, "msedgewebview2.exe");
        self.spawn(2003, LAUNCHER_PID, "EpicWebHelper.exe");
        self.spawn(4000, 1, "other-app.exe");
        self.spawn(4001, 4000, "msedgewebview2.exe");
    }

    /// Fortnite was started from the Launcher: `FortniteLauncher.exe` with the game below it.
    fn game_started_from_launcher(&self) {
        self.spawn(3000, LAUNCHER_PID, "FortniteLauncher.exe");
        self.spawn(3001, 3000, "FortniteClient-Win64-Shipping.exe");
    }

    /// Pretend the user signed in to `user` in the launcher. The launcher writes the
    /// account's display name to `auth/auth.json` (left out when `display` is `None`).
    fn sign_in(&self, user: &str, display: Option<&str>, blob_hex: &str, session_marker: &str) {
        *self.token.lock().unwrap() = Some(Token { username: "credentials".into(), blob_hex: blob_hex.into() });
        let auth = self.epic_data_dir().join("auth");
        let _ = fs::remove_dir_all(&auth);
        fs::create_dir_all(&auth).unwrap();
        fs::write(auth.join("session.dat"), session_marker).unwrap();
        if let Some(name) = display {
            let json = json!({ "prod": { "account_info": { "email": user, "display_name": name, "country": "PL" } } });
            fs::write(auth.join("auth.json"), json.to_string()).unwrap();
        }
    }

    /// Launcher 0.127+ with a session too long for Credential Manager: no credential, the
    /// session sits sealed in `auth/auth.json`.
    fn sign_in_sealed(&self, user: &str, display: &str, session_marker: &str) {
        *self.token.lock().unwrap() = None;
        let auth = self.epic_data_dir().join("auth");
        let _ = fs::remove_dir_all(&auth);
        fs::create_dir_all(&auth).unwrap();
        fs::write(auth.join("session.dat"), session_marker).unwrap();
        let json = json!({ "prod": {
            "account_info": { "email": user, "display_name": display, "country": "PL" },
            "encrypted_tokens": { "scheme": "dpapi", "data": format!("sealed-{session_marker}") },
        } });
        fs::write(auth.join("auth.json"), json.to_string()).unwrap();
    }

    fn sign_out(&self) {
        *self.token.lock().unwrap() = None;
        let _ = fs::remove_dir_all(self.epic_data_dir().join("auth"));
    }

    fn session(&self) -> String {
        fs::read_to_string(self.epic_data_dir().join("auth/session.dat")).unwrap_or_default()
    }
}

impl Protector for Fake {
    fn protect(&self, d: &[u8]) -> Result<Vec<u8>> {
        Ok(d.iter().map(|b| b ^ 0x5a).collect())
    }
    fn unprotect(&self, d: &[u8]) -> Result<Vec<u8>> {
        self.protect(d)
    }
}

impl Platform for Fake {
    fn executable_icon(&self, _exe: &Path) -> Option<Icon> {
        self.icon.lock().unwrap().clone()
    }
    fn read_token(&self) -> Option<Token> {
        self.token.lock().unwrap().clone()
    }
    fn write_token(&self, username: &str, blob_hex: &str) -> Result<()> {
        if self.rejected_blob.lock().unwrap().as_deref() == Some(blob_hex) {
            if *self.block_auth_on_reject.lock().unwrap() {
                fs::write(self.epic_data_dir().join("auth"), "in the way").unwrap();
            }
            return Err(eam::error::Error::app("credential_write_failed", "Could not write the credential."));
        }
        *self.token.lock().unwrap() = Some(Token { username: username.into(), blob_hex: blob_hex.into() });
        Ok(())
    }
    fn delete_token(&self) -> Result<()> {
        *self.token.lock().unwrap() = None;
        Ok(())
    }
    fn epic_running(&self) -> bool {
        *self.running.lock().unwrap()
    }
    fn processes(&self) -> Result<Vec<ProcessInfo>> {
        if *self.listing_fails.lock().unwrap() {
            return Err(eam::error::Error::app("process_list_failed", "Could not list the running processes."));
        }
        let mut list = Vec::new();
        if *self.running.lock().unwrap() {
            list.push(ProcessInfo { pid: LAUNCHER_PID, parent: 1, name: "EpicGamesLauncher.exe".into() });
        }
        list.extend(self.others.lock().unwrap().iter().cloned());
        Ok(list)
    }
    fn process_image(&self, pid: u32) -> Option<String> {
        self.images.lock().unwrap().get(&pid).cloned()
    }
    fn open_uri(&self, uri: &str) -> Result<()> {
        if *self.open_fails.lock().unwrap() {
            return Err(eam::error::Error::app("game_launcher_unregistered", "Nothing is registered for the address."));
        }
        self.opened.lock().unwrap().push(uri.to_string());
        Ok(())
    }
    fn kill_process(&self, pid: u32, tree: bool) {
        self.killed.lock().unwrap().push((pid, tree));
        if pid == LAUNCHER_PID {
            *self.kills.lock().unwrap() += 1;
            *self.running.lock().unwrap() = false;
        }
        // Like taskkill: with `/T` everything below the process goes too, without it only the process.
        let mut others = self.others.lock().unwrap();
        let mut gone = HashSet::from([pid]);
        if tree {
            let mut pending = vec![pid];
            while let Some(parent) = pending.pop() {
                for child in others.iter().filter(|p| p.parent == parent) {
                    if gone.insert(child.pid) {
                        pending.push(child.pid);
                    }
                }
            }
        }
        others.retain(|p| !gone.contains(&p.pid));
    }
    fn wait_launcher_exit(&self) {
        std::thread::sleep(*self.exit_delay.lock().unwrap());
    }
    fn start_epic(&self, _exe: &Path) -> Result<()> {
        *self.starts.lock().unwrap() += 1;
        *self.running.lock().unwrap() = true;
        Ok(())
    }
    fn find_epic_exe(&self) -> Option<PathBuf> {
        self.exe.clone()
    }
    fn data_dir(&self) -> PathBuf {
        self.root.join("EpicAccountManager")
    }
    fn legacy_data_dir(&self) -> Option<PathBuf> {
        Some(self.root.join("old-data"))
    }
    fn epic_data_dir(&self) -> PathBuf {
        self.root.join("com.epicgames.eglv2")
    }
    fn open_folder(&self, _dir: &Path) -> Result<()> {
        Ok(())
    }
}

fn setup() -> (tempfile::TempDir, Arc<Fake>, App) {
    let dir = tempfile::tempdir().unwrap();
    let fake = Fake::new(dir.path(), true);
    let app = App::new(fake.clone());
    (dir, fake, app)
}

fn ok(v: Value) -> Value {
    assert_eq!(v["ok"], json!(true), "expected ok, got {v}");
    v["data"].clone()
}

fn err(v: Value) -> String {
    assert_eq!(v["ok"], json!(false), "expected error, got {v}");
    v["error"]["message"].as_str().unwrap().to_string()
}

/// The code is the stable identifier the UI translates (`errors.*` in
/// `ui/locales/`); the message stays as the English fallback.
fn err_kind(v: Value) -> (String, String) {
    assert_eq!(v["ok"], json!(false), "expected error, got {v}");
    let error = &v["error"];
    (
        error["code"].as_str().unwrap().to_string(),
        error["message"].as_str().unwrap().to_string(),
    )
}

/// Save the account the launcher is signed in to (the profile is named automatically).
fn save(app: &App) -> Value {
    app.call("save", &json!({}))
}

/// Refresh an existing profile.
fn save_as(app: &App, name: &str) -> Value {
    app.call("save", &json!({ "name": name }))
}

fn switch(app: &App, name: &str) -> Value {
    app.call("switch", &json!({ "name": name }))
}

/// Switch and tell the core what to do with a running game (`"keep"` or `"close"`).
fn switch_with_game(app: &App, name: &str, game: &str) -> Value {
    app.call("switch", &json!({ "name": name, "game": game }))
}

fn profile<'a>(state: &'a Value, name: &str) -> &'a Value {
    state["profiles"].as_array().unwrap().iter().find(|p| p["name"] == name).unwrap_or_else(|| panic!("no profile {name}"))
}

fn names(state: &Value) -> Vec<&str> {
    state["profiles"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect()
}

#[test]
fn save_without_launcher_token_fails_cleanly() {
    let (_d, _fake, app) = setup();
    let (code, msg) = err_kind(save(&app));
    assert_eq!(code, "no_epic_token");
    assert!(msg.starts_with("No Epic Games token found."), "{msg}");
}

#[test]
fn account_with_a_sealed_session_is_saved_without_a_credential() {
    let (_d, fake, app) = setup();
    fake.sign_in_sealed("alice@x", "Alice", "A");
    assert!(fake.read_token().is_none());

    let st = ok(save(&app));
    assert_eq!(names(&st), vec!["Alice"]);
    assert_eq!(profile(&st, "Alice")["username"], json!("alice@x"));
    assert_eq!(profile(&st, "Alice")["legacy"], json!(false));
    assert_eq!(fake.read_token().map(|t| t.blob_hex), None, "saving does not invent a credential");

    // Credential-less launcher folders that have no sealed token are still not a session.
    fake.sign_in("bob@x", Some("Bob"), "b2b2", "B");
    fake.sign_out();
    let (code, _) = err_kind(save(&app));
    assert_eq!(code, "no_epic_token");
}

#[test]
fn switching_between_a_credential_account_and_a_sealed_one_leaves_no_stale_credential() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    fake.sign_in_sealed("bob@x", "Bob", "B");
    ok(save(&app));

    // Alice has a credential, Bob has none: switching to Bob must remove Alice's.
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(switch(&app, "Bob"));
    assert!(fake.read_token().is_none(), "Alice's credential must not survive");
    assert_eq!(fake.session(), "B");
    assert!(snapshot::has_sealed_token(&fake.epic_data_dir()));

    // And back: Alice's credential and session return.
    ok(switch(&app, "Alice"));
    assert_eq!(fake.read_token().unwrap().blob_hex, "a1a1");
    assert_eq!(fake.session(), "A");
}

#[test]
fn two_sealed_accounts_switch_both_ways() {
    let (_d, fake, app) = setup();
    fake.sign_in_sealed("alice@x", "Alice", "A");
    ok(save(&app));
    fake.sign_in_sealed("bob@x", "Bob", "B");
    ok(save(&app));

    ok(switch(&app, "Alice"));
    assert_eq!(fake.session(), "A");
    assert!(fake.read_token().is_none());
    ok(switch(&app, "Bob"));
    assert_eq!(fake.session(), "B");
    assert!(fake.read_token().is_none());
}

#[test]
fn refreshing_an_unknown_profile_is_rejected_before_closing_the_launcher() {
    let (_d, fake, app) = setup();
    fake.sign_in("a@x", Some("A"), "aa", "A");
    let (code, msg) = err_kind(save_as(&app, "Ghost"));
    assert_eq!(code, "profile_not_found");
    assert_eq!(msg, "Profile does not exist.");
    assert_eq!(*fake.kills.lock().unwrap(), 0);
}

#[test]
fn profile_is_named_after_the_epic_display_name() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("shdwlol"), "a1a1", "A");
    let st = ok(save(&app));
    assert_eq!(names(&st), vec!["shdwlol"]);
    assert_eq!(st["saved"], json!("shdwlol"));
    assert_eq!(profile(&st, "shdwlol")["username"], json!("alice@x"));
    assert_eq!(profile(&st, "shdwlol")["legacy"], json!(false));
    assert!(profile(&st, "shdwlol").get("locked").is_none(), "passwords are gone");
    assert!(st["settings"].get("requirePassword").is_none());
}

#[test]
fn saving_without_an_email_fails_without_creating_an_unidentifiable_profile() {
    let (_d, fake, app) = setup();
    fake.sign_in("carol@x", None, "c3c3", "C");
    *fake.running.lock().unwrap() = true;
    let (code, message) = err_kind(save(&app));
    assert_eq!(code, "account_unidentified");
    assert!(message.contains("Could not identify the Epic account"), "{message}");
    assert_eq!(*fake.starts.lock().unwrap(), 1);
    assert!(names(&ok(app.call("state", &json!({})))).is_empty());
}

#[test]
fn same_display_name_on_another_account_gets_a_suffix() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Sam"), "a1a1", "A");
    ok(save(&app));
    fake.sign_in("bob@x", Some("Sam"), "b2b2", "B");
    let st = ok(save(&app));
    assert_eq!(names(&st), vec!["Sam", "Sam (2)"]);
    assert_eq!(profile(&st, "Sam (2)")["username"], json!("bob@x"));

    // Saving the same accounts again refreshes them instead of adding more profiles.
    fake.sign_in("bob@x", Some("Sam"), "b3b3", "B2");
    let st = ok(save(&app));
    assert_eq!(names(&st), vec!["Sam", "Sam (2)"]);
    fake.sign_in("alice@x", Some("Sam"), "a4a4", "A2");
    let st = ok(save(&app));
    assert_eq!(names(&st), vec!["Sam", "Sam (2)"]);
    assert_eq!(st["saved"], json!("Sam"));
}

#[test]
fn refreshing_a_profile_for_a_different_epic_account_is_rejected() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    fake.sign_in("bob@x", Some("Bob"), "b2b2", "B");

    let message = err(save_as(&app, "Alice"));
    assert!(message.contains("different Epic account"), "{message}");
    assert_eq!(profile(&ok(app.call("state", &json!({}))), "Alice")["username"], json!("alice@x"));
    assert_eq!(fake.read_token().unwrap().username, "credentials");
}

#[test]
fn resaving_keeps_a_name_the_user_chose() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    ok(app.call("rename", &json!({ "oldName": "Alice", "newName": "Main" })));
    fake.sign_in("alice@x", Some("Alice"), "a2a2", "A2");
    let st = ok(save(&app));
    assert_eq!(names(&st), vec!["Main"]);
    let st = ok(save_as(&app, "Main"));
    assert_eq!(names(&st), vec!["Main"]);
}

#[test]
fn status_reports_the_display_name() {
    let (_d, fake, app) = setup();
    let status = ok(app.call("status", &json!({})));
    assert_eq!(status["username"], Value::Null);
    assert_eq!(status["displayName"], Value::Null);

    fake.sign_in("alice@x", Some("shdwlol"), "a1a1", "A");
    let status = ok(app.call("status", &json!({})));
    assert_eq!(status["username"], json!("alice@x"));
    assert_eq!(status["displayName"], json!("shdwlol"));
}

#[test]
fn status_uses_auth_email_not_the_generic_credential_username() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@example.com", Some("Alice"), "a1a1", "A");
    ok(save(&app));

    fake.sign_in("bob@example.com", Some("Bob"), "b2b2", "B");
    let status = ok(app.call("status", &json!({})));
    assert_eq!(status["username"], json!("bob@example.com"));
    assert_eq!(status["displayName"], json!("Bob"));
    assert_eq!(status["activeProfile"], Value::Null);

    let saved = ok(save(&app));
    assert_eq!(names(&saved), vec!["Alice", "Bob"]);
    assert_eq!(saved["saved"], json!("Bob"));
    assert_eq!(profile(&saved, "Alice")["username"], json!("alice@example.com"));
    assert_eq!(profile(&saved, "Bob")["username"], json!("bob@example.com"));
    assert_eq!(fake.read_token().unwrap().username, "credentials");

    fake.sign_out();
    let status = ok(app.call("status", &json!({})));
    assert_eq!(status["username"], Value::Null);
    assert_eq!(status["displayName"], Value::Null);
    assert_eq!(status["activeProfile"], Value::Null);
}



#[test]
fn legacy_profiles_with_generic_credential_username_keep_their_identity() {
    let (_d, fake, app) = setup();
    fake.sign_in("player@example.com", Some("Player"), "a1a1", "SESSION-PLAYER");
    let p: &dyn Protector = &*fake;
    let snapshot = snapshot::capture(&fake.epic_data_dir(), Some("a1a1")).unwrap();
    let enc = crypto::encrypt_open(p, &snapshot).unwrap();
    fs::create_dir_all(fake.data_dir()).unwrap();
    fs::write(
        fake.data_dir().join("accounts.json"),
        json!({
            "accounts": {
                "Player": { "v": 4, "username": "credentials", "token_encrypted": enc }
            },
            "settings": { "active_profile": "Player" }
        }).to_string(),
    ).unwrap();

    let status = ok(app.call("status", &json!({})));
    assert_eq!(status["username"], json!("player@example.com"));
    assert_eq!(status["activeProfile"], json!("Player"));

    ok(switch(&app, "Player"));
    assert_eq!(fake.read_token().unwrap().username, "credentials");
    assert_eq!(fake.session(), "SESSION-PLAYER");

    let saved = ok(save(&app));
    assert_eq!(names(&saved), vec!["Player"]);
    assert_eq!(profile(&saved, "Player")["username"], json!("player@example.com"));
    let persisted: Value = serde_json::from_str(&fs::read_to_string(fake.data_dir().join("accounts.json")).unwrap()).unwrap();
    assert_eq!(persisted["accounts"]["Player"]["credential_username"], json!("credentials"));
}
#[test]
fn save_then_switch_restores_credential_and_session() {
    let (_d, fake, app) = setup();

    fake.sign_in("alice@x", Some("Alice"), "a1a1", "SESSION-ALICE");
    ok(save(&app));
    fake.sign_in("bob@x", Some("Bob"), "b2b2", "SESSION-BOB");
    ok(save(&app));

    // Currently Bob; switch to Alice.
    let st = ok(switch(&app, "Alice"));
    let tok = fake.read_token().unwrap();
    assert_eq!((tok.username.as_str(), tok.blob_hex.as_str()), ("credentials", "a1a1"));
    assert_eq!(fake.session(), "SESSION-ALICE");
    assert!(profile(&st, "Alice")["lastUsed"].is_string());
    assert_eq!(*fake.starts.lock().unwrap(), 1, "launcher restarted after switch");
    assert!(st.get("warning").is_none());

    // Bob's old session was backed up, not deleted.
    let backups: Vec<_> = fs::read_dir(fake.data_dir().join("backup")).unwrap().flatten().collect();
    assert_eq!(backups.len(), 1);
    assert_eq!(fs::read_to_string(backups[0].path().join("auth/session.dat")).unwrap(), "SESSION-BOB");

    // And back to Bob.
    ok(switch(&app, "Bob"));
    assert_eq!(fake.session(), "SESSION-BOB");
    assert_eq!(fake.read_token().unwrap().username, "credentials");

    assert_eq!(err(switch(&app, "Ghost")), "Profile does not exist.");
}

#[test]
fn profiles_saved_with_a_password_must_be_saved_again() {
    let (_d, fake, app) = setup();
    fake.sign_in("bob@x", Some("Bob"), "b2b2", "SESSION-BOB");

    // A v3 profile as written by an older version. Its contents are never read: the version
    // alone is enough to refuse it.
    fs::create_dir_all(fake.data_dir()).unwrap();
    fs::write(
        fake.data_dir().join("accounts.json"),
        json!({ "accounts": { "Old": { "v": 3, "username": "old@x", "token_encrypted": "00ff" } }, "settings": { "require_password": true } }).to_string(),
    )
    .unwrap();

    let st = ok(app.call("state", &json!({})));
    assert_eq!(profile(&st, "Old")["legacy"], json!(true));

    let (code, msg) = err_kind(switch(&app, "Old"));
    assert_eq!(code, "profile_legacy_password");
    assert!(msg.contains("saved with a password") && msg.contains("save it again"), "{msg}");
    assert_eq!(*fake.kills.lock().unwrap(), 0, "the launcher must not be closed");
    assert_eq!(fake.read_token().unwrap().username, "credentials");
    assert_eq!(fake.session(), "SESSION-BOB");

    // Signing in and saving again replaces it with a password-free profile.
    fake.sign_in("old@x", Some("Old"), "a1a1", "SESSION-OLD");
    let st = ok(save_as(&app, "Old"));
    assert_eq!(profile(&st, "Old")["legacy"], json!(false));
    ok(switch(&app, "Old"));
    assert_eq!(fake.session(), "SESSION-OLD");
}

#[test]
fn saving_the_account_again_replaces_an_old_profile_in_place() {
    let (_d, fake, app) = setup();
    fake.sign_in("old@x", Some("Some Other Name"), "a1a1", "SESSION-OLD");

    // An old password-protected profile that the user customised.
    fs::create_dir_all(fake.data_dir()).unwrap();
    fs::write(
        fake.data_dir().join("accounts.json"),
        json!({
            "accounts": { "Old": { "v": 3, "username": "old@x", "token_encrypted": "00ff", "pinned": true, "hue": 40, "avatar": "data:image/png;base64,iVBORw0KGgo=" } },
            "settings": {}
        }).to_string(),
    )
    .unwrap();
    assert_eq!(profile(&ok(app.call("state", &json!({}))), "Old")["legacy"], json!(true));

    // No name given: the account is recognised by its email and the profile is replaced, not duplicated.
    let st = ok(save(&app));
    assert_eq!(names(&st), vec!["Old"], "no second profile next to the old one");
    let old = profile(&st, "Old");
    assert_eq!(old["legacy"], json!(false));
    assert_eq!(old["pinned"], json!(true), "pin is kept");
    assert_eq!(old["hue"], json!(40), "colour is kept");
    assert_eq!(old["avatar"], json!("data:image/png;base64,iVBORw0KGgo="), "picture is kept");

    fake.sign_in("bob@x", Some("Bob"), "b2b2", "SESSION-BOB");
    ok(switch(&app, "Old"));
    assert_eq!(fake.session(), "SESSION-OLD");
}

#[test]
fn data_from_the_old_folder_is_migrated_once() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Fake::new(dir.path(), true);
    {
        let app = App::new(fake.clone());
        fake.sign_in("alice@x", Some("Alice"), "a1a1", "SESSION-ALICE");
        ok(save(&app));
    }
    // Pretend this is what an older version left behind.
    fs::rename(fake.data_dir(), dir.path().join("old-data")).unwrap();
    assert!(!fake.data_dir().exists());

    let app = App::new(fake.clone());
    assert!(fake.data_dir().join("accounts.json").is_file());
    assert!(dir.path().join("old-data/accounts.json").is_file(), "the old folder is left alone");
    let st = ok(app.call("state", &json!({})));
    assert_eq!(names(&st), vec!["Alice"]);
    fake.sign_in("bob@x", Some("Bob"), "b2b2", "SESSION-BOB");
    ok(switch(&app, "Alice"));
    assert_eq!(fake.session(), "SESSION-ALICE");

    // Once the new folder has data, the old one is never copied again.
    ok(app.call("remove", &json!({ "name": "Alice" })));
    let app = App::new(fake.clone());
    let st = ok(app.call("state", &json!({})));
    assert!(names(&st).is_empty(), "{st}");
}

#[test]
fn launch_after_switch_can_be_disabled() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    ok(app.call("settings", &json!({ "launchAfterSwitch": false })));
    ok(switch(&app, "Alice"));
    assert_eq!(*fake.starts.lock().unwrap(), 0);
}

#[test]
fn saving_while_launcher_runs_restarts_it() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    *fake.running.lock().unwrap() = true;
    ok(save(&app));
    assert_eq!(*fake.starts.lock().unwrap(), 1);
}

#[test]
fn rename_remove_and_active_profile_tracking() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    fake.sign_in("bob@x", Some("Bob"), "b2b2", "B");
    ok(save(&app));

    let (code, msg) = err_kind(app.call("rename", &json!({ "oldName": "Alice", "newName": "Bob" })));
    assert_eq!(code, "name_taken");
    assert_eq!(msg, "A profile with this name already exists.");
    let (code, msg) = err_kind(app.call("rename", &json!({ "oldName": "Alice", "newName": " " })));
    assert_eq!(code, "name_required");
    assert_eq!(msg, "Enter a name.");
    let (code, msg) = err_kind(app.call("rename", &json!({ "oldName": "Zed", "newName": "Q" })));
    assert_eq!(code, "profile_not_found");
    assert_eq!(msg, "Profile does not exist.");

    let st = ok(app.call("rename", &json!({ "oldName": "Bob", "newName": "robert" })));
    assert_eq!(names(&st), vec!["Alice", "robert"], "case-insensitive sort");
    let status = ok(app.call("status", &json!({})));
    assert_eq!(status["activeProfile"], json!("robert"), "active marker follows the rename");

    ok(app.call("remove", &json!({ "name": "robert" })));
    let status = ok(app.call("status", &json!({})));
    assert_eq!(status["username"], json!("bob@x"));
    assert_eq!(status["activeProfile"], Value::Null);
}

#[test]
fn profile_edits_are_saved_together_or_not_at_all() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    let before = ok(app.call("state", &json!({})));
    let mut edit = json!({
        "name": "Alice", "newName": " Main ", "avatar": "data:image/png;base64,AAAA",
        "note": "  Ranked  ", "hue": 360
    });
    assert_eq!(err_kind(app.call("setMeta", &edit)).0, "color_invalid");
    assert_eq!(ok(app.call("state", &json!({}))), before);

    edit["hue"] = json!(0);
    ok(app.call("setMeta", &edit));
    let after = ok(app.call("state", &json!({})));
    assert_eq!(names(&after), ["Main"]);
    let main = profile(&after, "Main");
    assert_eq!(main["avatar"], edit["avatar"]);
    assert_eq!(main["note"], "Ranked");
    assert_eq!(main["hue"], 0);
    assert_eq!(ok(app.call("status", &json!({})))["activeProfile"], "Main");
}

#[test]
fn avatar_validation() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    let good = "data:image/png;base64,iVBORw0KGgo=";
    let st = ok(app.call("setAvatar", &json!({ "name": "Alice", "avatar": good })));
    assert_eq!(profile(&st, "Alice")["avatar"], json!(good));
    for bad in ["data:image/jpeg;base64,AAAA", "data:image/png;base64,", "data:image/png;base64,<script>", "http://evil/x.png"] {
        let (code, msg) = err_kind(app.call("setAvatar", &json!({ "name": "Alice", "avatar": bad })));
        assert_eq!(code, "image_invalid", "{bad}");
        assert_eq!(msg, "Invalid image.", "{bad}");
    }
    let huge = format!("data:image/png;base64,{}", "A".repeat(500_000));
    let (code, msg) = err_kind(app.call("setAvatar", &json!({ "name": "Alice", "avatar": huge })));
    assert_eq!(code, "image_invalid");
    assert_eq!(msg, "Invalid image.");
    let (code, _) = err_kind(app.call("setAvatar", &json!({ "name": "Nobody", "avatar": good })));
    assert_eq!(code, "profile_not_found");
    // re-saving keeps the picture
    ok(save(&app));
    let st = ok(app.call("state", &json!({})));
    assert_eq!(profile(&st, "Alice")["avatar"], json!(good));
    let st = ok(app.call("setAvatar", &json!({ "name": "Alice", "avatar": null })));
    assert_eq!(profile(&st, "Alice")["avatar"], Value::Null);
}

#[test]
fn launcher_missing_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Fake::new(dir.path(), false);
    let app = App::new(fake.clone());
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    let (code, msg) = err_kind(app.call("launch", &json!({})));
    assert_eq!(code, "launcher_not_found");
    assert_eq!(msg, "Epic Games Launcher not found. Set its path in Settings.");
    let st = ok(app.call("state", &json!({})));
    assert_eq!(st["settings"]["resolvedEpicPath"], json!(""));
}

#[test]
fn browse_and_image_dialog_results() {
    let (d, _fake, app) = setup();
    assert_eq!(ok(app.apply_browse(None)), Value::Null);
    let exe = d.path().join("MyLauncher.exe");
    fs::write(&exe, "").unwrap();
    let st = ok(app.apply_browse(Some(exe.clone())));
    assert_eq!(st["settings"]["epicPath"], json!(exe.to_string_lossy()));
    assert_eq!(st["settings"]["resolvedEpicPath"], json!(exe.to_string_lossy()));

    assert_eq!(ok(app.load_image(None)), Value::Null);
    let png = d.path().join("pic.PNG");
    fs::write(&png, [1u8, 2, 3]).unwrap();
    assert_eq!(ok(app.load_image(Some(png))), json!("data:image/png;base64,AQID"));
    let txt = d.path().join("notes.txt");
    fs::write(&txt, "x").unwrap();
    assert_eq!(err(app.load_image(Some(txt))), "Unsupported image type.");
}

#[test]
fn unknown_command_is_an_error_not_a_panic() {
    let (_d, _fake, app) = setup();
    let (code, msg) = err_kind(app.call("format-c-drive", &json!({})));
    assert_eq!(code, "unexpected");
    assert!(msg.starts_with("Unexpected error:"));
    let (code, msg) = err_kind(app.call("setLock", &json!({ "name": "A", "newPassword": "secret1" })));
    assert_eq!(code, "unexpected", "passwords are gone");
    assert!(msg.starts_with("Unexpected error:"));
}

#[test]
fn pin_and_colour_are_stored_validated_and_survive_edits() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    let st = ok(save(&app));
    assert_eq!(profile(&st, "Alice")["pinned"], json!(false));
    assert_eq!(profile(&st, "Alice")["hue"], Value::Null);
    assert!(st["version"].is_string(), "the UI shows the app version");

    let st = ok(app.call("setMeta", &json!({ "name": "Alice", "pinned": true, "hue": 215 })));
    assert_eq!(profile(&st, "Alice")["pinned"], json!(true));
    assert_eq!(profile(&st, "Alice")["hue"], json!(215));

    // Fields that are not sent stay as they are.
    let st = ok(app.call("setMeta", &json!({ "name": "Alice", "hue": 40 })));
    assert_eq!(profile(&st, "Alice")["pinned"], json!(true));
    assert_eq!(profile(&st, "Alice")["hue"], json!(40));

    // Renaming and re-saving keep the customisation.
    ok(app.call("rename", &json!({ "oldName": "Alice", "newName": "Main" })));
    ok(save(&app));
    let st = ok(app.call("state", &json!({})));
    assert_eq!(profile(&st, "Main")["pinned"], json!(true));
    assert_eq!(profile(&st, "Main")["hue"], json!(40));

    // `null` goes back to the automatic colour; bad input is rejected.
    let st = ok(app.call("setMeta", &json!({ "name": "Main", "hue": null, "pinned": false })));
    assert_eq!(profile(&st, "Main")["hue"], Value::Null);
    assert_eq!(profile(&st, "Main")["pinned"], json!(false));
    for bad in [json!(360), json!(-5), json!("red"), json!(12.5)] {
        assert_eq!(err(app.call("setMeta", &json!({ "name": "Main", "hue": bad }))), "Invalid color.");
    }
    assert_eq!(err(app.call("setMeta", &json!({ "name": "Nobody", "pinned": true }))), "Profile does not exist.");
}

#[test]
fn resaving_keeps_last_used_time() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "A");
    ok(save(&app));
    let st = ok(switch(&app, "Alice"));
    let used = profile(&st, "Alice")["lastUsed"].clone();
    assert!(used.is_string());
    let st = ok(save(&app));
    assert_eq!(profile(&st, "Alice")["lastUsed"], used, "refreshing the session must not erase the history");
}

#[test]
fn switch_still_succeeds_when_the_launcher_cannot_be_started() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Fake::new(dir.path(), false); // no EpicGamesLauncher.exe anywhere
    let app = App::new(fake.clone());
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "SESSION-ALICE");
    ok(save(&app));
    fake.sign_in("bob@x", Some("Bob"), "b2b2", "SESSION-BOB");

    let st = ok(switch(&app, "Alice"));
    assert_eq!(fake.session(), "SESSION-ALICE", "the session was switched");
    assert_eq!(fake.read_token().unwrap().username, "credentials");
    assert_eq!(st["warnings"][0]["code"], json!("launch_failed"));
    assert_eq!(st["warnings"][0]["error"]["code"], json!("launcher_not_found"));
    assert_eq!(
        st["warnings"][0]["error"]["message"],
        json!("Epic Games Launcher not found. Set its path in Settings."),
        "the English fallback travels with the code"
    );
    assert!(profile(&st, "Alice")["lastUsed"].is_string(), "the switch is recorded");
    let status = ok(app.call("status", &json!({})));
    assert_eq!(status["activeProfile"], json!("Alice"));
}

// ---- closing the Launcher: helpers, games, and the question about a running game ----------

/// Two saved accounts, the Launcher signed in to Bob.
fn two_accounts() -> (tempfile::TempDir, Arc<Fake>, App) {
    let (d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "SESSION-ALICE");
    ok(save(&app));
    fake.sign_in("bob@x", Some("Bob"), "b2b2", "SESSION-BOB");
    ok(save(&app));
    fake.killed.lock().unwrap().clear();
    (d, fake, app)
}

#[test]
fn switching_closes_the_launcher_and_its_helpers_but_nothing_else() {
    let (_d, fake, app) = two_accounts();
    fake.launcher_with_helpers();

    ok(switch(&app, "Alice"));

    // The Launcher without `/T`, then each helper root with its subtree, in that order.
    assert_eq!(fake.killed(), vec![(LAUNCHER_PID, false), (2001, true), (2003, true)]);
    assert!(!fake.alive(2001) && !fake.alive(2002) && !fake.alive(2003), "the Launcher's WebView2 is gone");
    assert!(fake.alive(4000) && fake.alive(4001), "another app's WebView2 is left alone");
    assert_eq!(fake.session(), "SESSION-ALICE");
}

#[test]
fn a_running_game_is_asked_about_before_anything_is_closed() {
    let (_d, fake, app) = two_accounts();
    fake.launcher_with_helpers();
    fake.game_started_from_launcher();

    let answer = switch(&app, "Alice");
    let (code, message) = err_kind(answer.clone());
    assert_eq!(code, "game_running");
    assert!(message.contains("FortniteLauncher.exe"), "{message}");
    assert_eq!(answer["error"]["detail"], json!("FortniteLauncher.exe"));

    assert!(fake.killed().is_empty(), "nothing is closed until the user answers");
    assert!(*fake.running.lock().unwrap());
    assert_eq!(fake.session(), "SESSION-BOB", "the session is untouched");
    assert_eq!(fake.read_token().unwrap().blob_hex, "b2b2");
}

#[test]
fn an_answer_that_is_not_keep_or_close_still_asks() {
    let (_d, fake, app) = two_accounts();
    fake.launcher_with_helpers();
    fake.game_started_from_launcher();
    for game in ["", "maybe", "CLOSE"] {
        let (code, _) = err_kind(switch_with_game(&app, "Alice", game));
        assert_eq!(code, "game_running", "{game:?}");
    }
    assert!(fake.killed().is_empty());
}

#[test]
fn keeping_the_game_closes_only_the_launcher_side() {
    let (_d, fake, app) = two_accounts();
    fake.launcher_with_helpers();
    fake.game_started_from_launcher();

    ok(switch_with_game(&app, "Alice", "keep"));

    assert_eq!(fake.killed(), vec![(LAUNCHER_PID, false), (2001, true), (2003, true)]);
    assert!(fake.alive(3000) && fake.alive(3001), "the game keeps running");
    assert_eq!(fake.session(), "SESSION-ALICE");
    assert_eq!(*fake.starts.lock().unwrap(), 1, "the Launcher is started again");
}

#[test]
fn closing_the_game_ends_its_whole_process_tree() {
    let (_d, fake, app) = two_accounts();
    fake.launcher_with_helpers();
    fake.game_started_from_launcher();

    ok(switch_with_game(&app, "Alice", "close"));

    assert_eq!(fake.killed(), vec![(LAUNCHER_PID, false), (2001, true), (2003, true), (3000, true)]);
    assert!(!fake.alive(3000) && !fake.alive(3001), "the game and the process below it are gone");
    assert!(fake.alive(4000), "unrelated processes are left alone");
    assert_eq!(fake.session(), "SESSION-ALICE");
}

#[test]
fn a_child_of_the_launcher_that_is_not_known_counts_as_a_game() {
    let (_d, fake, app) = two_accounts();
    fake.launcher_with_helpers();
    fake.spawn(3100, LAUNCHER_PID, "SomethingNew.exe");

    let answer = switch(&app, "Alice");
    assert_eq!(err_kind(answer.clone()).0, "game_running");
    assert_eq!(answer["error"]["detail"], json!("SomethingNew.exe"));
    assert!(fake.killed().is_empty());
}

#[test]
fn saving_asks_about_a_running_game_too() {
    let (_d, fake, app) = setup();
    fake.sign_in("alice@x", Some("Alice"), "a1a1", "SESSION-ALICE");
    fake.launcher_with_helpers();
    fake.game_started_from_launcher();

    let (code, _) = err_kind(save(&app));
    assert_eq!(code, "game_running");
    assert!(fake.killed().is_empty(), "nothing is closed until the user answers");
    assert!(names(&ok(app.call("state", &json!({})))).is_empty(), "and nothing is saved");
    assert_eq!(*fake.starts.lock().unwrap(), 0);

    let st = ok(app.call("save", &json!({ "game": "keep" })));
    assert_eq!(names(&st), vec!["Alice"]);
    assert!(fake.alive(3000), "the game keeps running");
    assert_eq!(*fake.starts.lock().unwrap(), 1, "the Launcher that was running is started again");
}

#[test]
fn a_game_that_is_not_started_by_the_launcher_is_none_of_our_business() {
    let (_d, fake, app) = two_accounts();
    fake.launcher_with_helpers();
    fake.spawn(3200, 4000, "SomeGame.exe"); // child of another app

    ok(switch(&app, "Alice"));
    assert!(fake.alive(3200));
}

#[test]
fn nothing_is_closed_when_the_launcher_is_not_running() {
    let (_d, fake, app) = two_accounts();
    // A game whose Launcher has already exited: its parent is gone, so it is not "started by the Launcher".
    fake.spawn(3300, 9999, "FortniteLauncher.exe");

    ok(switch(&app, "Alice"));
    assert!(fake.killed().is_empty());
    assert!(fake.alive(3300));
    assert_eq!(*fake.starts.lock().unwrap(), 1);
}

#[test]
fn if_the_process_list_cannot_be_read_nothing_is_changed() {
    let (_d, fake, app) = two_accounts();
    *fake.running.lock().unwrap() = true;
    *fake.listing_fails.lock().unwrap() = true;

    let (code, _) = err_kind(switch(&app, "Alice"));
    assert_eq!(code, "process_list_failed");
    assert!(fake.killed().is_empty());
    assert_eq!(fake.session(), "SESSION-BOB");
    assert_eq!(fake.read_token().unwrap().blob_hex, "b2b2");
}

// ---- one operation at a time, and nothing half done ----------------------------------------

#[test]
fn a_rename_made_during_a_switch_is_not_lost() {
    let (_d, fake, app) = two_accounts();
    *fake.running.lock().unwrap() = true;
    *fake.exit_delay.lock().unwrap() = Duration::from_millis(400);
    let app = Arc::new(app);

    let switching = {
        let app = Arc::clone(&app);
        std::thread::spawn(move || switch(&app, "Alice"))
    };
    std::thread::sleep(Duration::from_millis(150)); // the switch is waiting for the Launcher to exit
    ok(app.call("rename", &json!({ "oldName": "Alice", "newName": "Main" })));
    ok(switching.join().unwrap());

    // Without a shared lock the switch would have written its old copy of the list over the rename.
    let st = ok(app.call("state", &json!({})));
    assert_eq!(names(&st), vec!["Bob", "Main"]);
    assert_eq!(ok(app.call("status", &json!({})))["activeProfile"], json!("Main"));
}

#[test]
fn a_second_save_or_switch_is_refused_while_one_is_running() {
    let (_d, fake, app) = two_accounts();
    *fake.running.lock().unwrap() = true;
    *fake.exit_delay.lock().unwrap() = Duration::from_millis(400);
    let app = Arc::new(app);

    let first = {
        let app = Arc::clone(&app);
        std::thread::spawn(move || switch(&app, "Alice"))
    };
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(err_kind(switch(&app, "Bob")).0, "busy");
    ok(first.join().unwrap());
}

#[test]
fn removing_a_profile_that_does_not_exist_is_an_error() {
    let (_d, _fake, app) = two_accounts();
    let (code, message) = err_kind(app.call("remove", &json!({ "name": "Ghost" })));
    assert_eq!(code, "profile_not_found");
    assert_eq!(message, "Profile does not exist.");
    assert_eq!(names(&ok(app.call("state", &json!({})))), vec!["Alice", "Bob"]);
}

#[test]
fn a_switch_stops_when_the_old_session_cannot_be_moved_out_of_the_way() {
    let (_d, fake, app) = two_accounts();
    *fake.running.lock().unwrap() = true;
    // A file where the backup folder should be: nothing can be moved into it.
    fs::write(fake.data_dir().join("backup"), "in the way").unwrap();

    let answer = switch(&app, "Alice");
    let (code, message) = err_kind(answer.clone());
    assert_eq!(code, "session_locked");
    assert!(message.contains("nothing was changed"), "{message}");
    assert_eq!(answer["error"]["detail"], json!("auth"));

    // Bob is still signed in with his own files, and the Launcher that was open is open again.
    assert_eq!(fake.session(), "SESSION-BOB");
    assert_eq!(fake.read_token().unwrap().blob_hex, "b2b2");
    assert_eq!(*fake.starts.lock().unwrap(), 1);
    let st = ok(app.call("state", &json!({})));
    assert_eq!(profile(&st, "Alice")["lastUsed"], Value::Null, "the switch is not recorded");
    assert_eq!(ok(app.call("status", &json!({})))["activeProfile"], json!("Bob"));
}

// ---- a switch that fails part-way ----------------------------------------------------------

#[test]
fn a_switch_that_cannot_write_the_credential_puts_the_old_account_back() {
    let (_d, fake, app) = two_accounts();
    *fake.running.lock().unwrap() = true;
    let cache = fake.epic_data_dir().join("EBWebView/cache.bin");
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::write(&cache, "BOB-CACHE").unwrap();
    *fake.rejected_blob.lock().unwrap() = Some("a1a1".into());

    assert_eq!(err_kind(switch(&app, "Alice")).0, "credential_write_failed");

    assert_eq!(fake.session(), "SESSION-BOB");
    assert_eq!(fs::read_to_string(&cache).unwrap(), "BOB-CACHE");
    assert_eq!(fake.read_token().unwrap().blob_hex, "b2b2");
    assert_eq!(*fake.starts.lock().unwrap(), 1, "the Launcher that was open is open again");
    let st = ok(app.call("state", &json!({})));
    assert_eq!(profile(&st, "Alice")["lastUsed"], Value::Null);
}

/// Replace the stored session of `name` with one whose second file cannot be decoded.
fn damage_profile(fake: &Fake, name: &str) {
    let payload = json!({ "cred": "a1a1", "files": { "auth/a.dat": "QUxJQ0U=", "auth/b.dat": "!!!" } });
    let file = fake.data_dir().join("accounts.json");
    let mut db: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    db["accounts"][name]["token_encrypted"] = json!(crypto::encrypt_open(fake, &payload.to_string()).unwrap());
    fs::write(file, db.to_string()).unwrap();
}

#[test]
fn a_damaged_profile_leaves_no_half_restored_session() {
    let (_d, fake, app) = two_accounts();
    damage_profile(&fake, "Alice");

    err(switch(&app, "Alice"));

    assert_eq!(fake.session(), "SESSION-BOB");
    assert!(!fake.epic_data_dir().join("auth/a.dat").exists(), "nothing of Alice is left");
    assert_eq!(fake.read_token().unwrap().blob_hex, "b2b2");
}

#[test]
fn a_failed_switch_from_a_signed_out_launcher_leaves_it_signed_out() {
    let (_d, fake, app) = two_accounts();
    fake.sign_out();
    damage_profile(&fake, "Alice");

    err(switch(&app, "Alice"));

    assert!(!fake.epic_data_dir().join("auth").exists());
    assert!(fake.read_token().is_none());
}

#[test]
fn a_session_that_cannot_be_put_back_is_reported_with_its_backup_folder() {
    let (_d, fake, app) = two_accounts();
    *fake.running.lock().unwrap() = true;
    *fake.rejected_blob.lock().unwrap() = Some("a1a1".into());
    *fake.block_auth_on_reject.lock().unwrap() = true;

    let answer = switch(&app, "Alice");

    assert_eq!(err_kind(answer.clone()).0, "rollback_failed");
    let backup = PathBuf::from(answer["error"]["detail"].as_str().unwrap());
    assert_eq!(fs::read_to_string(backup.join("auth/session.dat")).unwrap(), "SESSION-BOB");
    assert_eq!(*fake.starts.lock().unwrap(), 0, "the Launcher stays closed on a broken session");
}

// ---- staying in the tray -------------------------------------------------------------------

#[test]
fn closing_to_the_tray_is_off_until_it_is_turned_on() {
    let (_d, _fake, app) = setup();
    assert!(!app.close_to_tray());
    assert_eq!(ok(app.call("state", &json!({})))["settings"]["closeToTray"], json!(false));

    let st = ok(app.call("settings", &json!({ "closeToTray": true })));

    assert_eq!(st["settings"]["closeToTray"], json!(true));
    assert_eq!(st["settings"]["launchAfterSwitch"], json!(true), "other settings are left alone");
    assert!(app.close_to_tray());
}

#[test]
fn quitting_can_wait_for_a_running_switch_to_finish() {
    let (_d, fake, app) = two_accounts();
    *fake.running.lock().unwrap() = true;
    *fake.exit_delay.lock().unwrap() = Duration::from_millis(400);
    let app = Arc::new(app);

    let switching = {
        let app = Arc::clone(&app);
        std::thread::spawn(move || switch(&app, "Alice"))
    };
    std::thread::sleep(Duration::from_millis(150));
    app.wait_idle();

    assert_eq!(fake.session(), "SESSION-ALICE");
    assert_eq!(fake.read_token().unwrap().blob_hex, "a1a1");
    ok(switching.join().unwrap());
}

fn game_id(artifact: &str) -> String {
    if artifact.contains(':') {
        return artifact.to_string();
    }
    format!("ns:item-{artifact}:{artifact}")
}

/// Offer `games` for quick launch (artifact names or full ids) and pick one of them.
fn choose_quick_game(app: &App, games: &[&str], chosen: Option<&str>) -> Value {
    let games: Vec<String> = games.iter().map(|game| game_id(game)).collect();
    let chosen = chosen.map(game_id);
    ok(app.call("settings", &json!({ "quickGames": games, "quickGame": chosen })))
}

fn uri(artifact: &str) -> String {
    format!("com.epicgames.launcher://apps/ns%3Aitem-{artifact}%3A{artifact}?action=launch&silent=true")
}

#[test]
fn installed_games_are_listed_from_the_launchers_file() {
    let (_d, fake, app) = setup();
    assert_eq!(ok(app.call("games", &json!({}))), json!([]));
    fake.install_game("Zeta");
    fake.install_game("Alpha");
    let games = ok(app.call("games", &json!({})));
    assert_eq!(games, json!([{ "id": game_id("Alpha"), "name": "Alpha", "icon": null }, { "id": game_id("Zeta"), "name": "Zeta", "icon": null }]));
}

#[test]
fn a_games_icon_is_sent_as_a_png() {
    let (_d, fake, app) = setup();
    fake.install_game("Alpha");
    *fake.icon.lock().unwrap() = Some(Icon { width: 1, height: 1, rgba: vec![255, 0, 0, 255] });
    let games = ok(app.call("games", &json!({})));
    assert!(games[0]["icon"].as_str().unwrap().starts_with("data:image/png;base64,iVBORw0KGgo"), "{games}");
}

#[test]
fn the_quick_games_are_kept_and_only_an_offered_one_can_be_chosen() {
    let (_d, _fake, app) = setup();
    let st = ok(app.call("settings", &json!({ "quickGames": ["a", "b", "a", ""], "quickGame": "b" })));
    assert_eq!(st["settings"]["quickGames"], json!(["a", "b"]));
    assert_eq!(st["settings"]["quickGame"], json!("b"));

    let st = ok(app.call("settings", &json!({ "quickGame": "zzz" })));
    assert_eq!(st["settings"]["quickGame"], Value::Null, "not one of the offered games");

    ok(app.call("settings", &json!({ "quickGames": ["a", "b"], "quickGame": "a" })));
    let st = ok(app.call("settings", &json!({ "quickGames": ["b"] })));
    assert_eq!(st["settings"]["quickGame"], Value::Null, "taking a game off the list unchooses it");

    let st = ok(app.call("settings", &json!({ "launchAfterSwitch": false })));
    assert_eq!(st["settings"]["quickGames"], json!(["b"]), "other settings leave it alone");
}

#[test]
fn a_quick_switch_asks_before_closing_a_game_left_running() {
    let (_d, fake, app) = two_accounts();
    let exe = fake.install_game("Alpha").join("Game.exe").to_string_lossy().into_owned();
    choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    fake.spawn_from(3950, 99, "Game.exe", &exe);

    let answer = switch(&app, "Alice");
    assert_eq!(err_kind(answer.clone()).0, "game_running");
    assert_eq!(answer["error"]["detail"], json!("Alpha"));
    assert!(fake.alive(3950) && fake.killed().is_empty());
    assert_eq!(fake.session(), "SESSION-BOB");
}

#[test]
fn with_the_question_turned_off_a_quick_switch_closes_the_game_straight_away() {
    let (_d, fake, app) = two_accounts();
    let exe = fake.install_game("Alpha").join("Game.exe").to_string_lossy().into_owned();
    let state = choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    assert_eq!(state["settings"]["confirmGameClose"], json!(true));
    ok(app.call("settings", &json!({ "confirmGameClose": false })));
    fake.spawn_from(3955, 99, "Game.exe", &exe);

    ok(switch(&app, "Alice"));

    assert!(!fake.alive(3955));
    assert_eq!(fake.opened(), vec![uri("Alpha")]);
}

#[test]
fn keeping_a_running_quick_game_switches_without_starting_it_again() {
    let (_d, fake, app) = two_accounts();
    let exe = fake.install_game("Alpha").join("Game.exe").to_string_lossy().into_owned();
    choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    fake.spawn_from(3960, 99, "Game.exe", &exe);

    ok(switch_with_game(&app, "Alice", "keep"));

    assert!(fake.alive(3960));
    assert!(fake.opened().is_empty());
    assert_eq!(fake.session(), "SESSION-ALICE");
}

#[test]
fn switching_with_a_quick_game_closes_the_old_one_and_starts_the_new_one() {
    let (_d, fake, app) = two_accounts();
    let dir = fake.install_game("Alpha");
    choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    fake.launcher_with_helpers();
    fake.game_started_from_launcher();

    ok(switch_with_game(&app, "Alice", "close"));

    assert!(!fake.alive(3000) && !fake.alive(3001), "the old game is gone");
    assert_eq!(fake.session(), "SESSION-ALICE");
    assert_eq!(fake.opened(), vec![uri("Alpha")]);
    assert_eq!(*fake.starts.lock().unwrap(), 0, "the game's address starts the Launcher itself");
    assert!(dir.exists());
}

#[test]
fn a_game_left_running_by_an_earlier_switch_is_found_by_its_folder() {
    let (_d, fake, app) = two_accounts();
    let dir = fake.install_game("Alpha");
    choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    let exe = dir.join("Binaries").join("Game.exe").to_string_lossy().into_owned();
    // Its parent, the old Launcher, is gone.
    fake.spawn_from(3700, 99, "Game.exe", &exe);
    fake.spawn_from(3701, 3700, "Helper.exe", "C:\\Windows\\helper.exe");

    ok(switch_with_game(&app, "Alice", "close"));

    assert!(!fake.alive(3700) && !fake.alive(3701), "the game and what it started are closed");
    assert_eq!(fake.opened(), vec![uri("Alpha")]);
}

#[test]
fn a_game_in_another_folder_is_left_alone() {
    let (_d, fake, app) = two_accounts();
    fake.install_game("Alpha");
    fake.install_game("Beta");
    choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    let beta = fake.root.join("Games").join("Beta").join("Game.exe").to_string_lossy().into_owned();
    fake.spawn_from(3800, 99, "Game.exe", &beta);
    fake.spawn_from(3801, 99, "Game.exe", "C:\\elsewhere\\Game.exe");
    fake.spawn(3802, 99, "no-path.exe");

    ok(switch(&app, "Alice"));

    assert!(fake.alive(3800) && fake.alive(3801) && fake.alive(3802));
}

#[test]
fn every_offered_game_is_closed_not_only_the_chosen_one() {
    let (_d, fake, app) = two_accounts();
    fake.install_game("Alpha");
    let beta = fake.install_game("Beta").join("Game.exe").to_string_lossy().into_owned();
    choose_quick_game(&app, &["Alpha", "Beta"], Some("Alpha"));
    fake.spawn_from(3900, 99, "Game.exe", &beta);

    ok(switch_with_game(&app, "Alice", "close"));

    assert!(!fake.alive(3900), "the game chosen before is still one of the offered ones");
    assert_eq!(fake.opened(), vec![uri("Alpha")]);
}

#[test]
fn without_a_quick_game_nothing_changes() {
    let (_d, fake, app) = two_accounts();
    let dir = fake.install_game("Alpha");
    choose_quick_game(&app, &["Alpha"], None);
    fake.spawn_from(3700, 99, "Game.exe", &dir.join("Game.exe").to_string_lossy());
    fake.launcher_with_helpers();
    fake.game_started_from_launcher();

    let (code, _) = err_kind(switch(&app, "Alice"));
    assert_eq!(code, "game_running", "the game is still asked about");
    ok(switch_with_game(&app, "Alice", "keep"));

    assert!(fake.alive(3000) && fake.alive(3700), "nothing is closed on its own");
    assert!(fake.opened().is_empty());
    assert_eq!(*fake.starts.lock().unwrap(), 1, "the Launcher is started as before");
}

#[test]
fn a_chosen_game_that_is_gone_warns_and_falls_back_to_the_launcher() {
    let (_d, fake, app) = two_accounts();
    choose_quick_game(&app, &["ns:item-Gone:Gone"], Some("ns:item-Gone:Gone"));
    fake.launcher_with_helpers();
    fake.game_started_from_launcher();

    let (code, _) = err_kind(switch(&app, "Alice"));
    assert_eq!(code, "game_running", "no game to restart, so the running one is asked about");
    let st = ok(switch_with_game(&app, "Alice", "keep"));

    assert_eq!(st["warnings"][0]["code"], json!("game_not_found"));
    assert_eq!(*fake.starts.lock().unwrap(), 1);
    assert!(fake.opened().is_empty());
}

#[test]
fn a_game_that_cannot_be_started_is_a_warning_and_the_switch_still_counts() {
    let (_d, fake, app) = two_accounts();
    fake.install_game("Alpha");
    choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    *fake.open_fails.lock().unwrap() = true;

    let st = ok(switch(&app, "Alice"));

    assert_eq!(fake.session(), "SESSION-ALICE");
    assert_eq!(st["warnings"][0]["code"], json!("game_launch_failed"));
    assert_eq!(st["warnings"][0]["error"]["code"], json!("game_launcher_unregistered"));
    assert_eq!(*fake.starts.lock().unwrap(), 1, "the Launcher is opened instead");
    assert!(profile(&st, "Alice")["lastUsed"].is_string());
}

#[test]
fn a_quick_game_starts_even_when_opening_the_launcher_after_a_switch_is_off() {
    let (_d, fake, app) = two_accounts();
    fake.install_game("Alpha");
    choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    ok(app.call("settings", &json!({ "launchAfterSwitch": false })));

    ok(switch(&app, "Alice"));

    assert_eq!(fake.opened(), vec![uri("Alpha")]);
    assert_eq!(*fake.starts.lock().unwrap(), 0);
}

#[test]
fn a_failed_switch_does_not_start_a_game() {
    let (_d, fake, app) = two_accounts();
    fake.install_game("Alpha");
    choose_quick_game(&app, &["Alpha"], Some("Alpha"));
    *fake.rejected_blob.lock().unwrap() = Some("a1a1".into());

    assert!(!switch(&app, "Alice")["ok"].as_bool().unwrap());
    assert!(fake.opened().is_empty());
}
