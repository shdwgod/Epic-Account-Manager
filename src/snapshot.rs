//! Capture / restore of the Epic Launcher session folder
//! (`%LOCALAPPDATA%\com.epicgames.eglv2\auth`) plus the "clear and back up" step.

use crate::error::{Error, Result};
use crate::model::Opened;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::collections::BTreeMap;
use std::fs;
use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

const SNAPSHOT_DIRS: &[&str] = &["auth"];
const CLEAR_ITEMS: &[&str] = &["auth", "EBWebView"];
/// Where the Launcher keeps the signed-in account's details, next to the DPAPI access token.
const AUTH_JSON: &[&str] = &["auth/auth.json", "auth.json"];
const SNAPSHOT_MAX: usize = 8 * 1024 * 1024;
const KEEP_BACKUPS: usize = 3;
/// How long moving a session folder is retried: right after the Launcher is closed, Windows
/// can still hold handles on its folders for a moment.
const MOVE_RETRY: Duration = Duration::from_secs(5);
const MOVE_RETRY_STEP: Duration = Duration::from_millis(250);

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let ty = entry.file_type()?;
        if ty.is_dir() {
            walk_files(&path, out)?;
        } else if ty.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn rel_key(epic_data: &Path, file: &Path) -> String {
    file.strip_prefix(epic_data)
        .unwrap_or(file)
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Serialize the credential blob (if the Launcher has one) and the session files into the
/// JSON payload that gets encrypted as a profile.
pub fn capture(epic_data: &Path, cred_hex: Option<&str>) -> Result<String> {
    let mut files = BTreeMap::new();
    let mut total = 0usize;
    for d in SNAPSHOT_DIRS {
        let dir = epic_data.join(d);
        if !dir.exists() {
            continue;
        }
        let mut list = Vec::new();
        walk_files(&dir, &mut list)?;
        for f in list {
            let buf = fs::read(&f)?;
            total += buf.len();
            if total > SNAPSHOT_MAX {
                return Err(Error::app("session_too_large", "Epic session folder is too large to snapshot."));
            }
            files.insert(rel_key(epic_data, &f), STANDARD.encode(buf));
        }
    }
    Ok(serde_json::to_string(&Opened { cred: cred_hex.map(str::to_string), files: Some(files) })?)
}

/// A snapshot key is only accepted if every path segment is a plain name,
/// so a tampered profile can never write outside the Epic data folder.
fn safe_relative(rel: &str) -> Option<PathBuf> {
    if rel.is_empty() {
        return None;
    }
    let mut out = PathBuf::new();
    for seg in rel.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." || seg.contains(['\\', ':']) {
            return None;
        }
        out.push(seg);
    }
    Some(out)
}

pub fn restore(epic_data: &Path, files: &BTreeMap<String, String>) -> Result<()> {
    for (rel, b64) in files {
        let Some(rel_path) = safe_relative(rel) else { continue };
        let target = epic_data.join(rel_path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, STANDARD.decode(b64)?)?;
    }
    Ok(())
}

/// Does the Launcher's `auth.json` hold a session it sealed itself (`prod.encrypted_tokens.data`)?
///
/// Launcher 0.127 and later does that when the session is too long for one Windows Credential
/// Manager entry, and then there is no credential at all. The token is DPAPI-sealed and is
/// never decrypted here: it is only copied along with the rest of the `auth` folder.
pub fn has_sealed_token(epic_data: &Path) -> bool {
    AUTH_JSON.iter().any(|rel| fs::read_to_string(epic_data.join(rel)).is_ok_and(|text| sealed_token_in_json(&text)))
}

fn sealed_token_in_json(text: &str) -> bool {
    let Ok(root) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) else { return false };
    root.get("prod")
        .and_then(|env| env.get("encrypted_tokens")?.get("data")?.as_str())
        .is_some_and(|data| !data.trim().is_empty())
}

/// The signed-in account's email from the Launcher's `auth.json`.
pub fn read_email(epic_data: &Path) -> Option<String> {
    AUTH_JSON.iter().find_map(|rel| email_from_json(&fs::read_to_string(epic_data.join(rel)).ok()?))
}

/// The email stored in a previously captured Launcher session.
pub fn read_email_from_snapshot(files: &BTreeMap<String, String>) -> Option<String> {
    AUTH_JSON.iter().find_map(|rel| {
        let encoded = files.get(*rel)?;
        let decoded = STANDARD.decode(encoded).ok()?;
        email_from_json(std::str::from_utf8(&decoded).ok()?)
    })
}

fn email_from_json(text: &str) -> Option<String> {
    let root: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let root = root.as_object()?;
    let pick = |env: &Value| -> Option<String> {
        let email = env.get("account_info")?.get("email")?.as_str()?.trim();
        (!email.is_empty()).then(|| email.to_string())
    };
    root.get("prod").and_then(pick).or_else(|| root.values().find_map(pick))
}

pub fn read_display_name(epic_data: &Path) -> Option<String> {
    AUTH_JSON.iter().find_map(|rel| display_name_from_json(&fs::read_to_string(epic_data.join(rel)).ok()?))
}

fn display_name_from_json(text: &str) -> Option<String> {
    let root: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let root = root.as_object()?;
    let pick = |env: &Value| -> Option<String> {
        let name = env.get("account_info")?.get("display_name")?.as_str()?.trim();
        (!name.is_empty()).then(|| name.chars().take(64).collect())
    };
    root.get("prod").and_then(pick).or_else(|| root.values().find_map(pick))
}

/// Recursive copy (existing files are overwritten).
pub fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
}

/// Errors that waiting cannot fix: a target that already exists, a folder that is missing,
/// another volume. Anything else (in practice a lock held by a closing process) may pass.
fn is_transient(error: &std::io::Error) -> bool {
    use std::io::ErrorKind::*;
    !matches!(
        error.kind(),
        NotFound | AlreadyExists | DirectoryNotEmpty | CrossesDevices | NotADirectory | IsADirectory | InvalidInput
    )
}

/// Run `attempt` until it works, trying again every `step` for up to `retry_for` as long as the
/// error may go away by itself. Any other error is returned at once.
fn retry_transient(
    retry_for: Duration,
    step: Duration,
    mut attempt: impl FnMut() -> std::io::Result<()>,
) -> std::io::Result<()> {
    let give_up = Instant::now() + retry_for;
    loop {
        match attempt() {
            Err(error) if is_transient(&error) && Instant::now() < give_up => std::thread::sleep(step),
            other => return other,
        }
    }
}

/// Move a folder by renaming it, retrying while Windows may still hold it. If it cannot be
/// renamed (another volume, a lock that does not go away) it is copied and the original removed.
fn move_dir(src: &Path, target: &Path, retry_for: Duration) -> std::io::Result<()> {
    move_dir_with(src, target, retry_for, &|dir| fs::remove_dir_all(dir))
}

/// [`move_dir`] with the removal of the original passed in, so a failing removal can be tested.
fn move_dir_with(
    src: &Path,
    target: &Path,
    retry_for: Duration,
    remove: &dyn Fn(&Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    if retry_transient(retry_for, MOVE_RETRY_STEP, || fs::rename(src, target)).is_ok() {
        return Ok(());
    }
    copy_dir(src, target)?;
    if let Err(error) = remove(src) {
        // Part of the original may be gone by now. Put it back from the copy, so that a move that
        // failed leaves the folder as it was.
        let _ = copy_dir(target, src);
        return Err(error);
    }
    Ok(())
}

/// Did clearing the session leave the Launcher's `auth` folder behind? Then the old session is
/// still in place and a new one must not be written on top of it.
pub fn auth_left_behind(failed: &[String]) -> bool {
    failed.iter().any(|item| item == "auth")
}

/// What [`clear_session`] did, so that a switch that fails afterwards can be undone.
pub struct Cleared {
    pub backup: PathBuf,
    /// Items that could not be moved (usually: files still in use).
    pub failed: Vec<String>,
}

impl Cleared {
    /// Put the previous session back, dropping whatever was written in its place.
    pub fn undo(&self, epic_data: &Path) -> std::io::Result<()> {
        for item in CLEAR_ITEMS {
            // An item that could not be moved never left; its copy in the backup may be partial.
            if self.failed.iter().any(|failed| failed == item) {
                continue;
            }
            let current = epic_data.join(item);
            if current.exists() {
                fs::remove_dir_all(&current)?;
            }
            let saved = self.backup.join(item);
            if saved.exists() {
                move_dir(&saved, &current, MOVE_RETRY)?;
            }
        }
        Ok(())
    }
}

/// Move the launcher's current session folders into `<data_dir>/backup/<utc-stamp>`
/// (never deleting them outright) and keep only the last few backups.
pub fn clear_session(epic_data: &Path, data_dir: &Path) -> Cleared {
    let backup_root = data_dir.join("backup");
    let stamp = chrono::Utc::now().format("%Y-%m-%dT%H-%M-%S-%3fZ").to_string();
    let dest = backup_root.join(stamp);
    let mut failed = Vec::new();

    for item in CLEAR_ITEMS {
        let src = epic_data.join(item);
        if !src.exists() {
            continue;
        }
        let moved = (|| -> std::io::Result<()> {
            fs::create_dir_all(&dest)?;
            move_dir(&src, &dest.join(item), MOVE_RETRY)
        })();
        if moved.is_err() {
            failed.push((*item).to_string());
        }
    }

    if let Ok(read) = fs::read_dir(&backup_root) {
        let mut names: Vec<String> = read.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names.reverse();
        for old in names.into_iter().skip(KEEP_BACKUPS) {
            let _ = fs::remove_dir_all(backup_root.join(old));
        }
    }
    Cleared { backup: dest, failed }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(p: &Path, content: &str) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, content).unwrap();
    }

    #[test]
    fn display_name_is_read_from_auth_json() {
        let epic = tempfile::tempdir().unwrap();
        assert_eq!(read_display_name(epic.path()), None, "no file");

        write(&epic.path().join("auth/auth.json"), r#"{ "prod": { "account_info": { "email": "x", "display_name": "  shdwlol ", "country": "PL" } } }"#);
        assert_eq!(read_display_name(epic.path()).as_deref(), Some("shdwlol"));

        // BOM, other environment names and the file next to the auth folder also work.
        let other = tempfile::tempdir().unwrap();
        write(&other.path().join("auth.json"), "\u{feff}{ \"gamedev\": { \"account_info\": { \"display_name\": \"Dev\" } } }");
        assert_eq!(read_display_name(other.path()).as_deref(), Some("Dev"));
    }

    #[test]
    fn email_is_read_from_auth_json_and_session_snapshots() {
        let epic = tempfile::tempdir().unwrap();
        let auth = r#"{ "prod": { "account_info": { "email": " player@example.com ", "display_name": "Player" } } }"#;
        write(&epic.path().join("auth/auth.json"), auth);
        assert_eq!(read_email(epic.path()).as_deref(), Some("player@example.com"));

        let files = BTreeMap::from([("auth/auth.json".to_string(), STANDARD.encode(auth))]);
        assert_eq!(read_email_from_snapshot(&files).as_deref(), Some("player@example.com"));
    }

    #[test]
    fn display_name_ignores_unusable_files() {
        assert_eq!(display_name_from_json("not json"), None);
        assert_eq!(display_name_from_json("[]"), None);
        assert_eq!(display_name_from_json(r#"{ "prod": { "account_info": { "display_name": "   " } } }"#), None);
        assert_eq!(display_name_from_json(r#"{ "prod": { "account_info": {} } }"#), None);
        assert_eq!(display_name_from_json(r#"{ "prod": { "account_info": { "display_name": 5 } } }"#), None);
        let long = "a".repeat(200);
        let json = format!(r#"{{ "prod": {{ "account_info": {{ "display_name": "{long}" }} }} }}"#);
        assert_eq!(display_name_from_json(&json).unwrap().len(), 64);
    }

    #[test]
    fn capture_then_restore_roundtrip() {
        let epic = tempfile::tempdir().unwrap();
        write(&epic.path().join("auth/a.dat"), "AAA");
        write(&epic.path().join("auth/sub/b.dat"), "BBB");
        write(&epic.path().join("other/ignored.dat"), "NO");

        let json = capture(epic.path(), Some("cafe")).unwrap();
        let opened: Opened = serde_json::from_str(&json).unwrap();
        assert_eq!(opened.cred.as_deref(), Some("cafe"));
        let files = opened.files.unwrap();
        assert_eq!(files.keys().cloned().collect::<Vec<_>>(), vec!["auth/a.dat", "auth/sub/b.dat"]);

        let fresh = tempfile::tempdir().unwrap();
        restore(fresh.path(), &files).unwrap();
        assert_eq!(fs::read_to_string(fresh.path().join("auth/sub/b.dat")).unwrap(), "BBB");
        assert!(!fresh.path().join("other").exists());
    }

    #[test]
    fn capture_without_a_credential_leaves_the_field_out() {
        let epic = tempfile::tempdir().unwrap();
        write(&epic.path().join("auth/a.dat"), "AAA");

        let json = capture(epic.path(), None).unwrap();
        assert!(!json.contains("\"cred\""), "{json}");
        let opened: Opened = serde_json::from_str(&json).unwrap();
        assert_eq!(opened.cred, None);
        assert_eq!(opened.files.unwrap().len(), 1);

        // Payloads written before this change carry the credential and still parse.
        let old: Opened = serde_json::from_str(r#"{ "cred": "cafe", "files": {} }"#).unwrap();
        assert_eq!(old.cred.as_deref(), Some("cafe"));
    }

    #[test]
    fn sealed_token_is_found_in_auth_json() {
        let sealed = r#"{ "prod": { "account_info": { "email": "x" }, "encrypted_tokens": { "scheme": "dpapi", "data": "AQAAANCM" } } }"#;
        assert!(sealed_token_in_json(sealed));
        assert!(sealed_token_in_json(&format!("\u{feff}{sealed}")), "BOM");

        for text in [
            "not json",
            "[]",
            r#"{ "prod": { "account_info": { "email": "x" } } }"#,
            r#"{ "prod": { "encrypted_tokens": {} } }"#,
            r#"{ "prod": { "encrypted_tokens": { "data": "  " } } }"#,
            r#"{ "prod": { "encrypted_tokens": { "data": 5 } } }"#,
            // Only the production environment counts, like the account lookup prefers it.
            r#"{ "gamedev": { "encrypted_tokens": { "data": "AQAAANCM" } } }"#,
        ] {
            assert!(!sealed_token_in_json(text), "{text}");
        }

        let epic = tempfile::tempdir().unwrap();
        assert!(!has_sealed_token(epic.path()), "no file");
        write(&epic.path().join("auth/auth.json"), sealed);
        assert!(has_sealed_token(epic.path()));
        let next_to = tempfile::tempdir().unwrap();
        write(&next_to.path().join("auth.json"), sealed);
        assert!(has_sealed_token(next_to.path()), "the file next to the auth folder also counts");
    }

    #[test]
    fn restore_rejects_path_traversal() {
        let root = tempfile::tempdir().unwrap();
        let epic = root.path().join("epic");
        fs::create_dir_all(&epic).unwrap();
        let mut files = BTreeMap::new();
        let evil = STANDARD.encode("pwned");
        for key in ["../escaped.txt", "auth/../../escaped.txt", "/abs.txt", "C:/win.txt", "a\\b.txt", "auth//x", ""] {
            files.insert(key.to_string(), evil.clone());
        }
        files.insert("auth/ok.txt".to_string(), STANDARD.encode("fine"));
        restore(&epic, &files).unwrap();
        assert!(!root.path().join("escaped.txt").exists());
        assert!(!epic.join("abs.txt").exists());
        assert_eq!(fs::read_to_string(epic.join("auth/ok.txt")).unwrap(), "fine");
    }

    #[test]
    fn oversized_snapshot_is_refused() {
        let epic = tempfile::tempdir().unwrap();
        fs::create_dir_all(epic.path().join("auth")).unwrap();
        fs::write(epic.path().join("auth/big.bin"), vec![0u8; SNAPSHOT_MAX + 1]).unwrap();
        let err = capture(epic.path(), Some("00")).unwrap_err();
        assert!(err.message().contains("too large"));
    }

    fn io_error(kind: std::io::ErrorKind) -> std::io::Error {
        std::io::Error::from(kind)
    }

    #[test]
    fn a_transient_error_is_retried_until_it_passes() {
        let mut attempts = 0;
        let result = retry_transient(Duration::from_secs(5), Duration::from_millis(1), || {
            attempts += 1;
            if attempts < 4 { Err(io_error(std::io::ErrorKind::PermissionDenied)) } else { Ok(()) }
        });
        assert!(result.is_ok());
        assert_eq!(attempts, 4);
    }

    #[test]
    fn retrying_gives_up_after_the_time_is_up() {
        let started = Instant::now();
        let mut attempts = 0;
        let result = retry_transient(Duration::from_millis(60), Duration::from_millis(10), || {
            attempts += 1;
            Err(io_error(std::io::ErrorKind::PermissionDenied))
        });
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
        assert!(attempts > 1, "it tried more than once: {attempts}");
        assert!(started.elapsed() >= Duration::from_millis(60));
    }

    #[test]
    fn errors_that_waiting_cannot_fix_are_returned_at_once() {
        for kind in [std::io::ErrorKind::NotFound, std::io::ErrorKind::AlreadyExists, std::io::ErrorKind::DirectoryNotEmpty] {
            let mut attempts = 0;
            let result = retry_transient(Duration::from_secs(5), Duration::from_millis(1), || {
                attempts += 1;
                Err(io_error(kind))
            });
            assert_eq!(result.unwrap_err().kind(), kind);
            assert_eq!(attempts, 1, "{kind:?} is not worth waiting for");
        }
    }

    #[test]
    fn move_dir_renames_when_it_can() {
        let root = tempfile::tempdir().unwrap();
        write(&root.path().join("from/a.dat"), "A");
        move_dir(&root.path().join("from"), &root.path().join("to"), Duration::from_secs(5)).unwrap();
        assert!(!root.path().join("from").exists());
        assert_eq!(fs::read_to_string(root.path().join("to/a.dat")).unwrap(), "A");
    }

    #[test]
    fn move_dir_falls_back_to_copy_without_waiting_when_the_target_exists() {
        let root = tempfile::tempdir().unwrap();
        write(&root.path().join("from/a.dat"), "A");
        write(&root.path().join("to/keep.dat"), "K"); // a non-empty target cannot be renamed onto
        let started = Instant::now();
        move_dir(&root.path().join("from"), &root.path().join("to"), Duration::from_secs(5)).unwrap();
        assert!(started.elapsed() < Duration::from_secs(2), "no point in retrying that: {:?}", started.elapsed());
        assert!(!root.path().join("from").exists(), "the original is removed after the copy");
        assert_eq!(fs::read_to_string(root.path().join("to/a.dat")).unwrap(), "A");
        assert_eq!(fs::read_to_string(root.path().join("to/keep.dat")).unwrap(), "K");
    }

    #[test]
    fn a_move_that_cannot_finish_leaves_the_folder_whole() {
        let root = tempfile::tempdir().unwrap();
        let from = root.path().join("from");
        write(&from.join("a.dat"), "A");
        write(&from.join("sub/b.dat"), "B");
        write(&root.path().join("to/keep.dat"), "K"); // a non-empty target: straight to copy-and-delete

        // The removal gets as far as deleting one file, then a lock stops it.
        let result = move_dir_with(&from, &root.path().join("to"), Duration::from_secs(5), &|dir| {
            fs::remove_file(dir.join("a.dat"))?;
            Err(io_error(std::io::ErrorKind::PermissionDenied))
        });

        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read_to_string(from.join("a.dat")).unwrap(), "A", "the file that was already deleted is back");
        assert_eq!(fs::read_to_string(from.join("sub/b.dat")).unwrap(), "B");
    }

    #[test]
    fn auth_left_behind_only_counts_the_auth_folder() {
        assert!(auth_left_behind(&["auth".to_string()]));
        assert!(auth_left_behind(&["EBWebView".to_string(), "auth".to_string()]));
        assert!(!auth_left_behind(&["EBWebView".to_string()]));
        assert!(!auth_left_behind(&[]));
    }

    #[test]
    fn move_dir_reports_a_missing_folder() {
        let root = tempfile::tempdir().unwrap();
        assert!(move_dir(&root.path().join("nope"), &root.path().join("to"), Duration::from_secs(5)).is_err());
    }

    #[test]
    fn clear_moves_into_backup_and_prunes_old() {
        let epic = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        write(&epic.path().join("auth/a.dat"), "A");
        write(&epic.path().join("EBWebView/x.bin"), "X");
        for old in ["2020-01-01T00-00-00-000Z", "2021-01-01T00-00-00-000Z", "2022-01-01T00-00-00-000Z"] {
            fs::create_dir_all(data.path().join("backup").join(old)).unwrap();
        }

        let cleared = clear_session(epic.path(), data.path());
        assert!(cleared.failed.is_empty());
        assert!(!epic.path().join("auth").exists() && !epic.path().join("EBWebView").exists());

        let mut left: Vec<_> = fs::read_dir(data.path().join("backup")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left.len(), KEEP_BACKUPS, "only the newest backups survive: {left:?}");
        assert!(!left.contains(&"2020-01-01T00-00-00-000Z".to_string()));
        let newest = left.last().unwrap();
        assert_eq!(fs::read_to_string(data.path().join("backup").join(newest).join("auth/a.dat")).unwrap(), "A");
    }
}
