//! The games the Launcher has installed, and the URI that starts one.
//!
//! The Preview Launcher lists its installations in `installations.jsonl` next to the session
//! folder: JSON Lines, a metadata line first and then one record per write. The file is a log, so
//! the same installation appears many times and only its newest complete record counts. The
//! classic Launcher keeps a plain JSON list in `LauncherInstalled.dat`.

use chrono::{DateTime, FixedOffset};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const INSTALLATIONS_FILE: &str = "installations.jsonl";

/// One game that can be started: what the settings list shows and what a quick launch needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledGame {
    /// `namespace:itemId:artifactId`. Unlike the installation id it survives a reinstall, so it is
    /// what a saved choice refers to.
    pub id: String,
    pub name: String,
    /// The installation folder as the Launcher recorded it.
    pub dir: String,
    pub uri: String,
    /// The program that starts the game, for its icon. The classic list does not record it.
    pub exe: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    installation_id: Option<String>,
    complete: Option<bool>,
    dir: Option<String>,
    namespace: Option<String>,
    item_id: Option<String>,
    artifact_id: Option<String>,
    launch_executable: Option<String>,
    parent_installation_id: Option<String>,
    written_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ClassicList {
    #[serde(default)]
    installation_list: Vec<ClassicEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ClassicEntry {
    install_location: Option<String>,
    namespace_id: Option<String>,
    item_id: Option<String>,
    artifact_id: Option<String>,
}

fn text(value: &Option<String>) -> &str {
    value.as_deref().map(str::trim).unwrap_or("")
}

fn game(namespace: &str, item_id: &str, artifact_id: &str, dir: &str) -> Option<InstalledGame> {
    if dir.is_empty() {
        return None;
    }
    Some(InstalledGame {
        id: format!("{namespace}:{item_id}:{artifact_id}"),
        name: display_name(dir, artifact_id),
        dir: dir.to_string(),
        uri: launch_uri(namespace, item_id, artifact_id)?,
        exe: None,
    })
}

impl Record {
    fn written_at(&self) -> Option<DateTime<FixedOffset>> {
        DateTime::parse_from_rfc3339(text(&self.written_at)).ok()
    }

    fn into_game(self) -> Option<InstalledGame> {
        // Without an executable it is not something that starts (redistributables, add-ons).
        if text(&self.launch_executable).is_empty() {
            return None;
        }
        let game = game(text(&self.namespace), text(&self.item_id), text(&self.artifact_id), text(&self.dir))?;
        let exe = Some(Path::new(&game.dir).join(text(&self.launch_executable)));
        Some(InstalledGame { exe, ..game })
    }
}

/// Everything except RFC 3986's unreserved characters is percent-encoded.
fn encode(part: &str) -> String {
    let mut out = String::with_capacity(part.len());
    for byte in part.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The Launcher's own address for starting an installed game. `None` when an identifier is missing.
pub fn launch_uri(namespace: &str, item_id: &str, artifact_id: &str) -> Option<String> {
    let parts = [namespace, item_id, artifact_id];
    if parts.iter().any(|part| part.trim().is_empty()) {
        return None;
    }
    let [namespace, item_id, artifact_id] = parts.map(encode);
    Some(format!("com.epicgames.launcher://apps/{namespace}%3A{item_id}%3A{artifact_id}?action=launch&silent=true"))
}

fn components(path: &str) -> Vec<&str> {
    path.split(['/', '\\']).filter(|part| !part.is_empty()).collect()
}

/// The game folder's name, which is how the Launcher's own library names it on disk.
fn display_name(dir: &str, artifact_id: &str) -> String {
    components(dir).last().map(|name| name.to_string()).unwrap_or_else(|| artifact_id.to_string())
}

fn normalized(path: &str) -> String {
    components(path).join("\\").to_lowercase()
}

/// Is `path` the folder `dir` or something below it? A whole drive is never a game folder, and a
/// folder that merely starts with the same letters is not inside.
pub fn is_inside(path: &str, dir: &str) -> bool {
    let dir = normalized(dir);
    // `d:` alone, or nothing at all: closing "everything on the drive" is never what a game means.
    if dir.is_empty() || (dir.len() == 2 && dir.ends_with(':')) {
        return false;
    }
    let path = normalized(path);
    path == dir || path.strip_prefix(&dir).is_some_and(|rest| rest.starts_with('\\'))
}

/// Launchable games from the contents of `installations.jsonl`, sorted by name.
pub fn parse_installations(contents: &str) -> Vec<InstalledGame> {
    let mut newest: HashMap<String, (usize, Record)> = HashMap::new();
    for (line, raw) in contents.trim_start_matches('\u{feff}').lines().enumerate() {
        let Ok(record) = serde_json::from_str::<Record>(raw) else { continue };
        let id = text(&record.installation_id).to_string();
        // The metadata line has no installation id; an incomplete record is a download in progress.
        if id.is_empty() || record.complete != Some(true) || !text(&record.parent_installation_id).is_empty() {
            continue;
        }
        let replaces = match newest.get(&id) {
            None => true,
            Some((_, kept)) => match (record.written_at(), kept.written_at()) {
                (Some(new), Some(old)) => new >= old,
                (Some(_), None) => true,
                (None, Some(_)) => false,
                (None, None) => true,
            },
        };
        if replaces {
            newest.insert(id, (line, record));
        }
    }

    let mut records: Vec<(usize, Record)> = newest.into_values().collect();
    records.sort_by_key(|(line, _)| *line);
    unique_sorted(records.into_iter().filter_map(|(_, record)| record.into_game()))
}

/// Launchable games from the classic Launcher's `LauncherInstalled.dat`.
pub fn parse_classic(contents: &str) -> Vec<InstalledGame> {
    let Ok(list) = serde_json::from_str::<ClassicList>(contents.trim_start_matches('\u{feff}')) else {
        return Vec::new();
    };
    unique_sorted(list.installation_list.iter().filter_map(|entry| {
        game(text(&entry.namespace_id), text(&entry.item_id), text(&entry.artifact_id), text(&entry.install_location))
    }))
}

fn unique_sorted(games: impl Iterator<Item = InstalledGame>) -> Vec<InstalledGame> {
    let mut seen = std::collections::HashSet::new();
    let mut games: Vec<InstalledGame> = games.filter(|game| seen.insert(game.id.clone())).collect();
    games.sort_by_key(|game| game.name.to_lowercase());
    games
}

/// Every installed game: the Preview Launcher's list first, then whatever only the classic one
/// knows. Games whose folder is gone are left out.
pub fn discover(epic_data_dir: &Path, classic_file: Option<&Path>) -> Vec<InstalledGame> {
    let read = |path: &Path| fs::read_to_string(path).unwrap_or_default();
    let mut games = parse_installations(&read(&epic_data_dir.join(INSTALLATIONS_FILE)));
    if let Some(classic) = classic_file {
        let known: std::collections::HashSet<String> = games.iter().map(|game| game.id.clone()).collect();
        games.extend(parse_classic(&read(classic)).into_iter().filter(|game| !known.contains(&game.id)));
    }
    games.retain(|game| Path::new(&game.dir).is_dir());
    games.sort_by_key(|game| game.name.to_lowercase());
    games
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn record(id: &str, written: &str, extra: Value) -> String {
        let mut value = json!({
            "installationId": id, "complete": true, "dir": "D:\\Games\\Epic Games\\Fortnite", "namespace": "fn",
            "itemId": "4fe75bbc5a674f4f9b356b5c90567da5", "artifactId": "Fortnite",
            "launchExecutable": "FortniteGame/Binaries/Win64/FortniteBootstrapper.exe", "writtenAt": written,
        });
        for (key, field) in extra.as_object().unwrap() {
            value[key] = field.clone();
        }
        value.to_string()
    }

    fn file(lines: &[String]) -> String {
        let meta = json!({ "version": 1, "writtenAt": "2026-12-09T20:32:43Z", "entries": lines.len() }).to_string();
        std::iter::once(meta).chain(lines.iter().cloned()).collect::<Vec<_>>().join("\n")
    }

    fn one(lines: &[String]) -> InstalledGame {
        let games = parse_installations(&file(lines));
        assert_eq!(games.len(), 1, "{games:?}");
        games.into_iter().next().unwrap()
    }

    #[test]
    fn a_record_becomes_a_launchable_game() {
        let game = one(&[record("A", "2026-12-09T13:09:17Z", json!({}))]);
        assert_eq!(game.id, "fn:4fe75bbc5a674f4f9b356b5c90567da5:Fortnite");
        assert_eq!(game.name, "Fortnite");
        assert_eq!(game.dir, "D:\\Games\\Epic Games\\Fortnite");
        assert_eq!(game.exe, Some(Path::new(&game.dir).join("FortniteGame/Binaries/Win64/FortniteBootstrapper.exe")));
        assert_eq!(game.uri, "com.epicgames.launcher://apps/fn%3A4fe75bbc5a674f4f9b356b5c90567da5%3AFortnite?action=launch&silent=true");
    }

    #[test]
    fn the_metadata_line_is_not_a_game() {
        assert!(parse_installations(&file(&[])).is_empty());
        assert!(parse_installations("").is_empty());
    }

    #[test]
    fn the_newest_record_of_an_installation_wins_whatever_the_order() {
        let new = record("A", "2026-12-09T13:00:00Z", json!({ "dir": "D:\\Games\\New" }));
        let old = record("A", "2026-12-01T13:00:00Z", json!({ "dir": "D:\\Games\\Old" }));
        assert_eq!(one(&[old.clone(), new.clone()]).name, "New");
        assert_eq!(one(&[new, old]).name, "New");
    }

    #[test]
    fn times_are_compared_as_times_not_as_text() {
        let newer = record("A", "2026-12-09T23:30:00-02:00", json!({ "dir": "D:\\Games\\Newer" }));
        let older = record("A", "2026-12-10T00:30:00Z", json!({ "dir": "D:\\Games\\Older" }));
        // 23:30 at -02:00 is 01:30 UTC, after 00:30 UTC although its text sorts before it.
        assert_eq!(one(&[newer, older]).name, "Newer");
    }

    #[test]
    fn equal_times_go_to_the_line_written_last() {
        let first = record("A", "2026-12-09T13:00:00Z", json!({ "dir": "D:\\Games\\First" }));
        let last = record("A", "2026-12-09T13:00:00Z", json!({ "dir": "D:\\Games\\Last" }));
        assert_eq!(one(&[first, last]).name, "Last");
    }

    #[test]
    fn an_incomplete_record_never_makes_a_game_and_never_hides_a_complete_one() {
        let pending = record("A", "2026-12-09T13:00:00Z", json!({ "complete": false }));
        assert!(parse_installations(&file(&[pending.clone()])).is_empty());
        let done = record("A", "2026-12-01T13:00:00Z", json!({ "dir": "D:\\Games\\Done" }));
        assert_eq!(one(&[done, pending]).name, "Done");
        let missing = record("B", "2026-12-09T13:00:00Z", json!({ "complete": null }));
        assert!(parse_installations(&file(&[missing])).is_empty());
    }

    #[test]
    fn child_components_are_not_games() {
        let child = record("B", "2026-12-09T13:00:00Z", json!({ "parentInstallationId": "A", "artifactId": "Dlc" }));
        let parent = record("A", "2026-12-09T13:00:00Z", json!({}));
        assert_eq!(one(&[parent, child]).name, "Fortnite");
    }

    #[test]
    fn an_empty_parent_id_is_not_a_parent() {
        assert_eq!(one(&[record("A", "2026-12-09T13:00:00Z", json!({ "parentInstallationId": "" }))]).name, "Fortnite");
    }

    #[test]
    fn missing_optional_fields_are_fine() {
        let line = json!({
            "installationId": "A", "complete": true, "dir": "D:\\G\\Thing", "namespace": "ns", "itemId": "it",
            "artifactId": "Thing", "launchExecutable": "Thing.exe",
        })
        .to_string();
        assert_eq!(one(&[line]).name, "Thing");
    }

    #[test]
    fn a_record_without_an_identifier_is_dropped() {
        for field in ["namespace", "itemId", "artifactId"] {
            let line = record("A", "2026-12-09T13:00:00Z", json!({ field: "  " }));
            assert!(parse_installations(&file(&[line])).is_empty(), "{field}");
        }
        let no_exe = record("A", "2026-12-09T13:00:00Z", json!({ "launchExecutable": "" }));
        assert!(parse_installations(&file(&[no_exe])).is_empty());
        let no_dir = record("A", "2026-12-09T13:00:00Z", json!({ "dir": "" }));
        assert!(parse_installations(&file(&[no_dir])).is_empty());
    }

    #[test]
    fn damaged_lines_cost_only_themselves() {
        let good = record("A", "2026-12-09T13:00:00Z", json!({}));
        let contents = format!("{{\"version\":1}}\n{{ not json\n\n[1,2]\n{good}\n{{\"installationId\":");
        assert_eq!(parse_installations(&contents).len(), 1);
    }

    #[test]
    fn a_byte_order_mark_and_windows_line_endings_are_tolerated() {
        let good = record("A", "2026-12-09T13:00:00Z", json!({}));
        let contents = format!("\u{feff}{{\"version\":1}}\r\n{good}\r\n");
        assert_eq!(parse_installations(&contents).len(), 1);
    }

    #[test]
    fn two_installations_of_one_title_are_listed_once() {
        let a = record("A", "2026-12-09T13:00:00Z", json!({}));
        let b = record("B", "2026-12-10T13:00:00Z", json!({ "dir": "E:\\Games\\Fortnite" }));
        assert_eq!(parse_installations(&file(&[a, b])).len(), 1);
    }

    #[test]
    fn games_are_sorted_by_name_without_regard_to_case() {
        let lines: Vec<String> = [("A", "zeta"), ("B", "Alpha"), ("C", "beta")]
            .iter()
            .map(|(id, name)| record(id, "2026-12-09T13:00:00Z", json!({ "artifactId": name, "dir": format!("D:\\G\\{name}") })))
            .collect();
        let names: Vec<String> = parse_installations(&file(&lines)).into_iter().map(|game| game.name).collect();
        assert_eq!(names, ["Alpha", "beta", "zeta"]);
    }

    #[test]
    fn the_name_comes_from_the_folder_whatever_the_separators() {
        assert_eq!(display_name("D:\\Games\\Epic Games\\Rocket League\\", "RL"), "Rocket League");
        assert_eq!(display_name("D:/Games/Epic Games/Rocket League", "RL"), "Rocket League");
        assert_eq!(display_name("", "RL"), "RL");
    }

    #[test]
    fn the_uri_is_built_from_the_identifiers() {
        assert_eq!(
            launch_uri("fn", "abc", "Fortnite").unwrap(),
            "com.epicgames.launcher://apps/fn%3Aabc%3AFortnite?action=launch&silent=true"
        );
    }

    #[test]
    fn identifiers_are_percent_encoded() {
        let uri = launch_uri("a b", "c:d", "e/f?g&h=i#j%").unwrap();
        assert!(uri.starts_with("com.epicgames.launcher://apps/a%20b%3Ac%3Ad%3Ae%2Ff%3Fg%26h%3Di%23j%25?"), "{uri}");
        assert_eq!(uri.matches('?').count(), 1);
        assert_eq!(uri.matches('&').count(), 1);
    }

    #[test]
    fn a_missing_identifier_gives_no_uri() {
        assert_eq!(launch_uri("", "b", "c"), None);
        assert_eq!(launch_uri("a", " ", "c"), None);
        assert_eq!(launch_uri("a", "b", ""), None);
    }

    #[test]
    fn paths_compare_without_regard_to_case_separator_or_trailing_slash() {
        assert!(is_inside("d:/games/epic games/fortnite/FortniteGame/Binaries/Win64/x.exe", "D:\\Games\\Epic Games\\Fortnite\\"));
        assert!(is_inside("D:\\Games\\Epic Games\\Fortnite", "d:\\games\\epic games\\fortnite"));
    }

    #[test]
    fn a_folder_with_a_similar_name_is_not_inside() {
        assert!(!is_inside("D:\\Games\\Fortnite2\\x.exe", "D:\\Games\\Fortnite"));
        assert!(!is_inside("D:\\Games", "D:\\Games\\Fortnite"));
    }

    #[test]
    fn a_whole_drive_is_never_a_game_folder() {
        for dir in ["D:\\", "D:", "", "/"] {
            assert!(!is_inside("D:\\anything\\x.exe", dir), "{dir:?}");
        }
    }

    #[test]
    fn classic_entries_become_games() {
        let dat = json!({ "InstallationList": [
            { "InstallLocation": "C:\\Program Files\\Epic Games\\Fortnite", "NamespaceId": "fn", "ItemId": "i1", "ArtifactId": "Fortnite", "AppVersion": "1" },
            { "InstallLocation": "", "NamespaceId": "x", "ItemId": "y", "ArtifactId": "Z" },
            { "InstallLocation": "C:\\G\\NoIds", "NamespaceId": "x" },
        ] })
        .to_string();
        let games = parse_classic(&dat);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "fn:i1:Fortnite");
        assert_eq!(games[0].name, "Fortnite");
    }

    #[test]
    fn a_damaged_classic_file_gives_no_games() {
        assert!(parse_classic("nonsense").is_empty());
        assert!(parse_classic("{}").is_empty());
    }

    #[test]
    fn only_folders_that_exist_are_listed_and_preview_wins_over_classic() {
        let root = tempfile::tempdir().unwrap();
        let epic = root.path().join("epic");
        fs::create_dir_all(&epic).unwrap();
        let there = root.path().join("Games").join("There");
        fs::create_dir_all(&there).unwrap();
        let gone = root.path().join("Games").join("Gone");
        let dir_of = |path: &Path| path.to_string_lossy().into_owned();

        let lines = [
            record("A", "2026-12-09T13:00:00Z", json!({ "artifactId": "There", "dir": dir_of(&there) })),
            record("B", "2026-12-09T13:00:00Z", json!({ "artifactId": "Gone", "dir": dir_of(&gone) })),
        ];
        fs::write(epic.join(INSTALLATIONS_FILE), file(&lines)).unwrap();
        let classic = root.path().join("LauncherInstalled.dat");
        let dat = json!({ "InstallationList": [
            { "InstallLocation": dir_of(&there), "NamespaceId": "fn", "ItemId": "4fe75bbc5a674f4f9b356b5c90567da5", "ArtifactId": "There" },
            { "InstallLocation": dir_of(&there), "NamespaceId": "other", "ItemId": "o", "ArtifactId": "Classic" },
        ] });
        fs::write(&classic, dat.to_string()).unwrap();

        let games = discover(&epic, Some(&classic));
        let ids: Vec<&str> = games.iter().map(|game| game.id.as_str()).collect();
        assert_eq!(ids, ["fn:4fe75bbc5a674f4f9b356b5c90567da5:There", "other:o:Classic"]);
        assert!(discover(&root.path().join("nothing"), None).is_empty());
    }
}
