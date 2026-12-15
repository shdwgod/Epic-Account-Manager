//! Windows implementation of [`Platform`].

use crate::crypto::{unhex, Protector};
use crate::error::{Error, Result};
use crate::launcher;
use crate::model::Token;
use crate::platform::{Icon, Platform, ProcessInfo};
use crate::win_ffi;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const EPIC_TARGET: &str = "LegacyGeneric:target=credentials.com.epicgames.eglv2.prod";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DETACHED_PROCESS: u32 = 0x0000_0008;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

pub struct WinPlatform {
    data: PathBuf,
    legacy: Option<PathBuf>,
}

impl WinPlatform {
    pub fn new() -> std::io::Result<Self> {
        if cfg!(feature = "portable") {
            Self::portable(&std::env::current_exe()?)
        } else {
            Ok(Self {
                data: local_app_data().join("EpicAccountManager"),
                legacy: Some(home_dir().join("EpicAccountManager")),
            })
        }
    }

    pub(crate) fn portable(exe: &Path) -> std::io::Result<Self> {
        let folder = exe.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
        let data = folder.join("Data");
        // Never fall back to another copy's profiles or WebView storage.
        std::fs::create_dir_all(data.join("WebView2"))?;
        tempfile::tempfile_in(&data)?;
        tempfile::tempfile_in(data.join("WebView2"))?;
        Ok(Self { data, legacy: None })
    }

    pub fn webview_dir(&self) -> PathBuf {
        self.data.join("WebView2")
    }
}

fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key).filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn home_dir() -> PathBuf {
    env_path("USERPROFILE").unwrap_or_else(|| PathBuf::from("."))
}

fn local_app_data() -> PathBuf {
    env_path("LOCALAPPDATA").unwrap_or_else(|| home_dir().join("AppData").join("Local"))
}

/// Run a console tool without flashing a window and return its stdout.
fn run(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

impl Protector for WinPlatform {
    fn protect(&self, data: &[u8]) -> Result<Vec<u8>> {
        win_ffi::dpapi_protect(data)
    }
    fn unprotect(&self, data: &[u8]) -> Result<Vec<u8>> {
        win_ffi::dpapi_unprotect(data)
    }
}

impl Platform for WinPlatform {
    fn read_token(&self) -> Option<Token> {
        win_ffi::read_credential(EPIC_TARGET)
    }

    fn write_token(&self, username: &str, blob_hex: &str) -> Result<()> {
        win_ffi::write_credential(EPIC_TARGET, username, &unhex(blob_hex)?)
    }

    fn delete_token(&self) -> Result<()> {
        win_ffi::delete_credential(EPIC_TARGET)
    }

    fn epic_running(&self) -> bool {
        run("tasklist", &["/FI", "IMAGENAME eq EpicGamesLauncher.exe", "/NH"])
            .to_lowercase()
            .contains("epicgameslauncher.exe")
    }

    fn processes(&self) -> Result<Vec<ProcessInfo>> {
        win_ffi::process_snapshot()
    }

    fn process_image(&self, pid: u32) -> Option<String> {
        win_ffi::process_image(pid)
    }

    fn kill_process(&self, pid: u32, tree: bool) {
        let args = launcher::taskkill_args(pid, tree);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        run("taskkill", &args);
    }

    fn wait_launcher_exit(&self) {
        let deadline = Instant::now() + Duration::from_secs(8);
        while Instant::now() < deadline {
            if !self.epic_running() {
                // Windows needs a moment to let go of the files the Launcher had open.
                std::thread::sleep(Duration::from_millis(600));
                return;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    fn start_epic(&self, exe: &Path) -> Result<()> {
        Command::new(exe)
            .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| {
                Error::app_detail(
                    "launcher_start_failed",
                    format!("Could not start the Epic Games Launcher: {e}"),
                    e.to_string(),
                )
            })
    }

    fn find_epic_exe(&self) -> Option<PathBuf> {
        let rel = Path::new("Epic Games").join("Launcher").join("Portal").join("Binaries");
        let pf86 = env_path("ProgramFiles(x86)").unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
        let pf = env_path("ProgramFiles").unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
        let local = env_path("LOCALAPPDATA").unwrap_or_default();
        [
            pf86.join(&rel).join("Win32").join("EpicGamesLauncher.exe"),
            pf86.join(&rel).join("Win64").join("EpicGamesLauncher.exe"),
            pf.join(&rel).join("Win64").join("EpicGamesLauncher.exe"),
            local.join("Epic Games").join("Launcher").join("EpicGamesLauncher.exe"),
        ]
        .into_iter()
        .find(|p| p.exists())
    }

    fn data_dir(&self) -> PathBuf {
        self.data.clone()
    }

    fn legacy_data_dir(&self) -> Option<PathBuf> {
        self.legacy.clone()
    }

    fn epic_data_dir(&self) -> PathBuf {
        local_app_data().join("com.epicgames.eglv2")
    }

    fn executable_icon(&self, exe: &Path) -> Option<Icon> {
        win_ffi::executable_icon(exe.to_str()?)
    }

    fn open_uri(&self, uri: &str) -> Result<()> {
        win_ffi::open_uri(uri)
    }

    fn open_folder(&self, dir: &Path) -> Result<()> {
        Command::new("explorer.exe")
            .arg(dir)
            .spawn()
            .map(|_| ())
            .map_err(|e| Error::unexpected(format!("could not open the folder: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use serde_json::json;
    use std::{fs, sync::Arc};

    #[test]
    fn portable_data_moves_with_the_executable_and_survives_replacement() {
        let root = tempfile::tempdir().unwrap();
        let original = root.path().join("Original folder");
        let moved = root.path().join("Przeniesiony folder");
        let name = "Epic Account Manager.exe";
        fs::create_dir(&original).unwrap();
        fs::write(original.join(name), "old").unwrap();
        let platform = WinPlatform::portable(&original.join(name)).unwrap();
        assert_eq!(platform.data_dir(), original.join("Data"));
        assert_eq!(platform.legacy_data_dir(), None);
        fs::write(platform.webview_dir().join("mock"), "preferences").unwrap();
        fs::create_dir(platform.data_dir().join("backup")).unwrap();
        fs::write(platform.data_dir().join("backup/mock"), "backup").unwrap();
        fs::write(platform.data_dir().join("accounts.json"), r#"{"accounts":{"Sample":{"v":4,"username":"demo","token_encrypted":"fake"}}}"#).unwrap();
        let app = App::new(Arc::new(platform));
        assert_eq!(app.call("settings", &json!({"closeToTray":true}))["ok"], true);
        drop(app);
        fs::write(original.join(name), "new").unwrap();
        fs::rename(&original, &moved).unwrap();
        let platform = WinPlatform::portable(&moved.join(name)).unwrap();
        assert_eq!(fs::read_to_string(platform.webview_dir().join("mock")).unwrap(), "preferences");
        assert_eq!(fs::read_to_string(platform.data_dir().join("backup/mock")).unwrap(), "backup");
        let app = App::new(Arc::new(platform));
        let state = app.call("state", &json!({}));
        assert_eq!(state["data"]["profiles"][0]["name"], "Sample");
        assert_eq!(state["data"]["settings"]["closeToTray"], true);
        assert!(!original.exists());
    }

    #[test]
    fn portable_does_not_fall_back_when_data_is_blocked() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("Data"), "keep").unwrap();
        assert!(WinPlatform::portable(&root.path().join("App.exe")).is_err());
        assert_eq!(fs::read_to_string(root.path().join("Data")).unwrap(), "keep");
    }

    #[test]
    #[cfg(not(feature = "portable"))]
    fn installed_paths_stay_compatible() {
        let platform = WinPlatform::new().unwrap();
        assert_eq!(platform.data_dir(), local_app_data().join("EpicAccountManager"));
        assert_eq!(platform.webview_dir(), platform.data_dir().join("WebView2"));
        assert_eq!(platform.legacy_data_dir(), Some(home_dir().join("EpicAccountManager")));
    }
}
