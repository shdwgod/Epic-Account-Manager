use crate::crypto::Protector;
use crate::error::Result;
use crate::model::Token;
use std::path::{Path, PathBuf};

/// One running process, as the OS lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    /// The process that started this one (it may have exited since).
    pub parent: u32,
    /// Executable file name, for example `EpicGamesLauncher.exe`.
    pub name: String,
}

/// A picture as the OS draws it: `width * height` RGBA pixels, top row first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Everything the core logic needs from the operating system. The Windows
/// implementation lives in `winplat`; tests use an in-memory fake.
pub trait Platform: Protector + Send + Sync {
    /// Current Epic token from Windows Credential Manager, if any.
    fn read_token(&self) -> Option<Token>;
    fn write_token(&self, username: &str, blob_hex: &str) -> Result<()>;
    /// Remove the Epic entry. Not having one is not an error.
    fn delete_token(&self) -> Result<()>;

    fn epic_running(&self) -> bool;
    /// Snapshot of every running process; the core decides from it what to close.
    fn processes(&self) -> Result<Vec<ProcessInfo>>;
    /// Full path of the program a process runs, when the OS lets us see it.
    fn process_image(&self, pid: u32) -> Option<String>;
    /// Force-close one process; with `tree` also everything it started.
    fn kill_process(&self, pid: u32, tree: bool);
    /// Wait (bounded) until the launcher is gone and the OS has let go of its files.
    fn wait_launcher_exit(&self);
    fn start_epic(&self, exe: &Path) -> Result<()>;
    /// Auto-detect `EpicGamesLauncher.exe` in the usual install locations.
    fn find_epic_exe(&self) -> Option<PathBuf>;

    /// `%LOCALAPPDATA%\EpicAccountManager`
    fn data_dir(&self) -> PathBuf;
    /// Where older versions kept their data (`%USERPROFILE%\EpicAccountManager`); it is
    /// copied into `data_dir` once, the first time the new location is empty.
    fn legacy_data_dir(&self) -> Option<PathBuf> {
        None
    }
    /// `%LOCALAPPDATA%\com.epicgames.eglv2`
    fn epic_data_dir(&self) -> PathBuf;
    /// The classic Launcher's list of installed games, when it has one.
    fn classic_installed_file(&self) -> Option<PathBuf> {
        None
    }
    /// The icon embedded in a program, when it has one.
    fn executable_icon(&self, _exe: &Path) -> Option<Icon> {
        None
    }
    /// Hand an address to the shell, which starts whatever is registered for its scheme.
    fn open_uri(&self, uri: &str) -> Result<()>;
    /// Open a folder in the file manager.
    fn open_folder(&self, dir: &Path) -> Result<()>;
}
