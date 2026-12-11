//! Closing the Epic Games Launcher without closing the games it started.
//!
//! A game started from the Launcher is a child of the Launcher process, so killing the whole
//! process tree (`taskkill /T`) takes the game down with it. Killing by image name is no better:
//! `msedgewebview2.exe` belongs to every WebView2 app on the PC, this app's own window included.
//! So the running processes are listed first, sorted into what is what, and each group is closed
//! on purpose.

use crate::error::{Error, Result};
use crate::games;
use crate::platform::{Platform, ProcessInfo};
use std::collections::HashSet;

pub const LAUNCHER_EXE: &str = "EpicGamesLauncher.exe";

/// Direct children of the Launcher that are part of the Launcher itself: its WebView2 (current
/// Launchers) and `EpicWebHelper.exe` (older, CEF based ones). They keep the session folders
/// locked, so they are closed together with it. Every other direct child is treated as a game,
/// including ones this list does not know yet: asking about a helper is safer than killing a game.
const HELPER_EXES: &[&str] = &["msedgewebview2.exe", "EpicWebHelper.exe"];

/// What to do with a game that is running when the Launcher has to be closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameChoice {
    /// Nothing chosen yet: refuse with `game_running` so the UI can ask the user.
    Ask,
    /// Close the game together with the Launcher.
    Close,
    /// Close only the Launcher; the game keeps running.
    Keep,
}

impl GameChoice {
    /// The `game` argument of `save` and `switch`; anything unknown means "ask".
    pub fn from_arg(value: Option<&str>) -> Self {
        match value {
            Some("close") => GameChoice::Close,
            Some("keep") => GameChoice::Keep,
            _ => GameChoice::Ask,
        }
    }
}

/// A game started by the Launcher: the root of its process subtree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub pid: u32,
    pub name: String,
}

/// The Launcher's processes, sorted by what has to happen to each.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tree {
    /// `EpicGamesLauncher.exe` processes.
    pub launchers: Vec<u32>,
    /// Roots of the Launcher's own helper subtrees.
    pub helpers: Vec<u32>,
    /// Roots of the subtrees of games.
    pub games: Vec<Game>,
}

impl Tree {
    pub fn scan(processes: &[ProcessInfo]) -> Tree {
        let named = |p: &ProcessInfo, exe: &str| p.name.eq_ignore_ascii_case(exe);
        let launchers: Vec<u32> = processes.iter().filter(|p| named(p, LAUNCHER_EXE)).map(|p| p.pid).collect();
        let launcher_set: HashSet<u32> = launchers.iter().copied().collect();

        let mut tree = Tree { launchers, ..Tree::default() };
        for p in processes {
            // Only direct children of a Launcher; another Launcher process is not a game.
            if !launcher_set.contains(&p.parent) || launcher_set.contains(&p.pid) {
                continue;
            }
            if HELPER_EXES.iter().any(|exe| named(p, exe)) {
                tree.helpers.push(p.pid);
            } else {
                tree.games.push(Game { pid: p.pid, name: p.name.clone() });
            }
        }
        tree
    }

    /// Names of the running games for the question to the user, without repeats.
    pub fn game_names(&self) -> String {
        let mut names: Vec<&str> = Vec::new();
        for game in &self.games {
            if !names.contains(&game.name.as_str()) {
                names.push(&game.name);
            }
        }
        names.join(", ")
    }
}

/// Arguments for `taskkill`: `/T` also ends everything the process started.
pub fn taskkill_args(pid: u32, tree: bool) -> Vec<String> {
    let mut args = vec!["/F".to_string()];
    if tree {
        args.push("/T".to_string());
    }
    args.push("/PID".to_string());
    args.push(pid.to_string());
    args
}

/// The question about running games, for the UI to put to the user.
pub fn game_running(names: String) -> Error {
    Error::app_detail("game_running", format!("A game started by the Launcher is running: {names}."), names)
}

/// Close the Launcher so its session folders can be changed.
///
/// * Nothing is closed when a game is running and `choice` is [`GameChoice::Ask`]: the call
///   fails with `game_running` so the UI can ask, and is made again with the answer.
/// * The Launcher goes first (without `/T`, which would take the game along), then its helpers
///   with their subtrees. A game is only closed, with its subtree, on [`GameChoice::Close`].
/// * Does nothing when the Launcher is not running.
pub fn close(platform: &dyn Platform, choice: GameChoice) -> Result<()> {
    let tree = Tree::scan(&platform.processes()?);
    if tree.launchers.is_empty() {
        return Ok(());
    }
    if !tree.games.is_empty() && choice == GameChoice::Ask {
        return Err(game_running(tree.game_names()));
    }

    for pid in &tree.launchers {
        platform.kill_process(*pid, false);
    }
    for pid in &tree.helpers {
        platform.kill_process(*pid, true);
    }
    if choice == GameChoice::Close {
        for game in &tree.games {
            platform.kill_process(game.pid, true);
        }
    }
    platform.wait_launcher_exit();
    Ok(())
}

/// The processes whose program sits in one of the game folders `dirs`.
///
/// A game left running by an earlier switch outlived the Launcher that started it, so nothing the
/// Launcher's process tree reaches leads to it any more. Its program still sits in the game folder.
pub fn processes_in(platform: &dyn Platform, dirs: &[&str]) -> Result<Vec<u32>> {
    if dirs.is_empty() {
        return Ok(Vec::new());
    }
    let own = std::process::id();
    let inside = |pid| platform.process_image(pid).is_some_and(|image| dirs.iter().any(|dir| games::is_inside(&image, dir)));
    Ok(platform.processes()?.into_iter().map(|process| process.pid).filter(|&pid| pid != own && inside(pid)).collect())
}

/// Close everything that runs from one of the game folders `dirs`, with what it started.
pub fn close_in_folders(platform: &dyn Platform, dirs: &[&str]) -> Result<()> {
    for pid in processes_in(platform, dirs)? {
        platform.kill_process(pid, true);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proc(pid: u32, parent: u32, name: &str) -> ProcessInfo {
        ProcessInfo { pid, parent, name: name.to_string() }
    }

    #[test]
    fn processes_are_sorted_into_launcher_helpers_and_games() {
        let list = vec![
            proc(1, 0, "System"),
            proc(100, 1, "EpicGamesLauncher.exe"),
            proc(101, 100, "msedgewebview2.exe"),
            proc(102, 101, "msedgewebview2.exe"), // grandchild: belongs to its helper's subtree
            proc(103, 100, "EpicWebHelper.exe"),
            proc(110, 100, "FortniteLauncher.exe"),
            proc(111, 110, "FortniteClient-Win64-Shipping.exe"), // grandchild of the game
            proc(200, 1, "msedgewebview2.exe"),                  // another app's WebView2
            proc(300, 1, "notepad.exe"),
        ];
        let tree = Tree::scan(&list);
        assert_eq!(tree.launchers, vec![100]);
        assert_eq!(tree.helpers, vec![101, 103]);
        assert_eq!(tree.games, vec![Game { pid: 110, name: "FortniteLauncher.exe".into() }]);
    }

    #[test]
    fn names_are_matched_without_regard_to_case() {
        let list = vec![proc(100, 1, "epicgameslauncher.EXE"), proc(101, 100, "MSEdgeWebView2.exe")];
        let tree = Tree::scan(&list);
        assert_eq!((tree.launchers.len(), tree.helpers.len(), tree.games.len()), (1, 1, 0));
    }

    #[test]
    fn an_unknown_child_counts_as_a_game_and_a_second_launcher_does_not() {
        let list = vec![
            proc(100, 1, "EpicGamesLauncher.exe"),
            proc(101, 100, "EpicGamesLauncher.exe"),
            proc(102, 100, "mystery.exe"),
        ];
        let tree = Tree::scan(&list);
        assert_eq!(tree.launchers, vec![100, 101]);
        assert_eq!(tree.games.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), vec!["mystery.exe"]);
    }

    #[test]
    fn without_a_launcher_nothing_is_a_game() {
        let list = vec![proc(110, 99, "FortniteLauncher.exe"), proc(101, 99, "msedgewebview2.exe")];
        assert_eq!(Tree::scan(&list), Tree::default());
    }

    #[test]
    fn game_names_are_listed_once() {
        let tree = Tree {
            games: vec![
                Game { pid: 1, name: "A.exe".into() },
                Game { pid: 2, name: "B.exe".into() },
                Game { pid: 3, name: "A.exe".into() },
            ],
            ..Tree::default()
        };
        assert_eq!(tree.game_names(), "A.exe, B.exe");
    }

    #[test]
    fn taskkill_only_takes_the_subtree_when_asked() {
        assert_eq!(taskkill_args(42, false), ["/F", "/PID", "42"]);
        assert_eq!(taskkill_args(42, true), ["/F", "/T", "/PID", "42"]);
    }

    #[test]
    fn the_game_argument_defaults_to_asking() {
        assert_eq!(GameChoice::from_arg(None), GameChoice::Ask);
        assert_eq!(GameChoice::from_arg(Some("")), GameChoice::Ask);
        assert_eq!(GameChoice::from_arg(Some("yes please")), GameChoice::Ask);
        assert_eq!(GameChoice::from_arg(Some("keep")), GameChoice::Keep);
        assert_eq!(GameChoice::from_arg(Some("close")), GameChoice::Close);
    }
}
