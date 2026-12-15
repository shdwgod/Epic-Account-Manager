<div align="center">

<img src="docs/logo.png" alt="Epic Account Manager" width="120" />

# Epic Account Manager

**Switch between your Epic Games accounts in one click.**

![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-WebView2-DEA584?logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-green)

<a href="https://github.com/shdwgod/Epic-Account-Manager/releases/latest">
  <img src="https://img.shields.io/badge/Download-for%20Windows-5b7cff?style=for-the-badge&logo=windows&logoColor=white" alt="Download for Windows" height="46" />
</a>

<br /><br />

<img src="docs/preview.png" alt="Epic Account Manager" width="900" />

</div>

<br />

## Features

- **One click** to switch between any number of saved accounts
- **No passwords to type**: sessions are saved with Windows DPAPI
- **Profile picker UI** with colours, pictures, pinning and search
- **Native Windows installer**: Start Menu and optional desktop shortcuts, clean uninstall, no Node.js or Electron
- **Safe**: the previous session is backed up before every switch
- **Games stay open**: only the Launcher is closed. If a game started from it is running, you choose whether it stays open or is closed too
- **Tray icon**: switch accounts from its right-click menu, and optionally keep the app running there when you close the window

> Works with the new **Preview Launcher** only.

## Getting started

1. Sign in to the Epic Games Launcher and tick **Remember me**.
2. Open the app and press **Save this account**.
3. Sign out, sign in to the next account and save it too.
4. From now on, click an account to switch to it.

Download **Epic-Account-Manager_Setup.exe** from [Releases](https://github.com/shdwgod/Epic-Account-Manager/releases) and follow the installer. By default, Setup installs the app for the current Windows user without administrator rights. You can choose an all-users installation instead, which requires administrator rights. When updating an existing installation, Setup automatically keeps its previous installation mode. It creates a Start Menu shortcut and can optionally create a desktop shortcut. If the Microsoft Edge WebView2 Runtime is missing, setup installs it from Microsoft's official bootstrapper. **Portable_Epic-Account-Manager.zip** is also available for users who prefer not to install the app.

**Shortcuts:** `Ctrl+N` save account · `Ctrl+,` settings · `Esc` close a dialog or settings · right-click a tile for more

## Portable edition

Extract **Portable_Epic-Account-Manager.zip** to a writable folder before opening the EXE. The folder can be moved after you quit from the tray and WebView2 has closed. Keep the EXE and its **Data** directory together. The EXE selects portable mode at build time, even if you rename it or launch it from a different working directory. If Data is unwritable, startup stops.

- `Data/accounts.json` holds the profiles and core settings. `Data/backup` holds the last three session backups. `Data/WebView2` includes the browser cache and UI preferences. Verified downloads go to `Data/Updates`.
- Treat the whole directory as private. Windows DPAPI binds saved sessions to your Windows account and computer. Sign in again on another PC or Windows account. Avoid sharing the directory or storing it on an unprotected drive.
- Windows x64, the WebView2 Runtime and the Preview Launcher are still required. The Launcher continues to use its own Windows credentials, session and installation data. Windows and the runtime can maintain system records outside the folder. Both editions share one running instance to avoid concurrent changes to the Launcher.
- If the Launcher itself moves, select its new path in Settings.

### Moving from a ZIP through v2.3.5

Earlier ZIPs shared the installed edition's data directory. Portable builds start separately and never import those profiles automatically.

1. Quit both editions, including the tray icon. Before saving profiles in the new edition, copy `%LOCALAPPDATA%\EpicAccountManager\accounts.json` into `Data` beside the new portable EXE. Create Data if needed.
2. Keep the original file. Never overwrite an existing destination file. If you already have profiles in both places, keep them separate and save the desired accounts individually using the Launcher.
3. Reopen the portable app under the same Windows account on the same PC. The old backups and WebView2 preferences stay with the original copy.

## Checking for updates

At startup the app checks the [latest stable GitHub release](https://github.com/shdwgod/Epic-Account-Manager/releases/latest) once in the background. A notification and a dot on Settings indicate a newer version. Offline startup stays quiet. Use **Settings → Updates → Check for updates** to check manually. Successful results are cached in memory for five minutes. It displays the version, publication date and release link. **Download and verify** saves the matching package in `Updates/vX.Y.Z` under the app's data folder. You control when to download and install the update.

- **Installed** — quit the app and run the verified setup file. The installer preserves the installation mode.
- **Portable** — quit the app and replace only the EXE with the one from the verified ZIP. Leave Data in place.
- If a drive cannot store the Windows Internet zone marker, use **View on GitHub** and download through your browser. If verification fails, stop and check the release before proceeding.

The Rust client uses Windows HTTPS, fixed GitHub repository paths and a restricted GitHub asset redirect. It checks the release version, distribution, Windows x64 target, file size, GitHub asset SHA-256 digests and the matching entry in `SHA256SUMS.txt`. A GitHub digest and checksum from the same release do not establish an independent publisher signature. This project publishes unsigned binaries.

## Build from source

Needs Windows 10/11 and [Rust](https://rustup.rs) (stable, MSVC).

```bash
cargo run --release     # run
cargo build --release   # target/release/epic-account-manager.exe
cargo test --locked
cargo test --locked --features portable
cargo build --release --locked --features portable
```

Run `./package.ps1` in PowerShell 7 from a Windows x64 MSVC environment with Inno Setup 6.7.3. Use `-Iscc <path>` for a custom compiler location. The script downloads the Microsoft WebView2 bootstrapper if needed, verifies its signature and builds both variants. It checks PE machine type, version and edition before packaging only the portable EXE into the ZIP. Both cargo builds use the same target filename, so use the separate files in `dist/`.

For a release, the tag must equal `v` followed by the Cargo version. Publish the installer, portable ZIP and generated `SHA256SUMS.txt` together. The first line of the checksums file records the version and architecture. CI checks the packages against the updater before publishing.

```bash
cargo test --release --locked --lib updates::tests::packaged_release_is_accepted -- --ignored --exact
# Optional live test against the public GitHub release. Downloads stay in memory.
cargo test --locked --lib updates::tests::public_github_transport -- --ignored --exact
```

The UI is plain HTML, CSS and JS in `ui/`. To work on it in a browser with a fake backend:

```bash
node ui-dev/serve.mjs   # http://localhost:5173  (?empty&portable&update, ?offline, ?update&corrupt)
node --test ui-dev/ui.test.mjs  # profile sorting, search and translations
node ui-dev/check-locales.mjs   # every language has the same texts and every error code is translated
```

## How it works

The Launcher keeps you signed in with a Windows Credential Manager entry plus session files in `%LOCALAPPDATA%\com.epicgames.eglv2\auth`. Saving takes an encrypted snapshot of both. Launcher 0.127 and later can skip the Credential Manager entry: when the session is too long for it, the Launcher seals the session in `auth.json` instead. Such an account is saved from the session files alone, and switching to it removes the credential of the account you leave. Switching closes the Launcher and its own helper processes (its WebView2), backs up the current session, restores the chosen snapshot and (optionally) starts the Launcher again. The process list is read first: the Launcher is closed on its own, never together with the games it started, which are children of its process. If one is running, the app asks before it closes anything and you pick *Leave the game running*, *Close the game too* or *Cancel*.

The installed edition stores its data in `%LOCALAPPDATA%\EpicAccountManager`: `accounts.json`, the last 3 session backups and the WebView2 cache.

## Security

- Profiles are encrypted with **Windows DPAPI**: they can't be read on another PC or by another Windows user.
- Anyone using your unlocked Windows account can switch to a saved profile, so use the app on a PC you trust.
- There is no telemetry. Startup and manual update requests send the application version to GitHub. No account data is included. The installer contacts Microsoft only if the WebView2 Runtime is missing. The UI runs under a strict Content-Security-Policy.

## Troubleshooting

| Problem | Fix |
| --- | --- |
| The Launcher opens the old account | Sign in to that account, then use **Update saved session** (saved tokens can expire). |
| An account shows a warning | It was saved with a password by an older version. Sign in to it and use **Update saved session**. |
| Launcher not found | Open **Settings** and choose `EpicGamesLauncher.exe`. |
| SmartScreen warns about the `.exe` | Check the source and verify the checksum. If in doubt, stop and review the release. |

## Disclaimer

Unofficial community project, **not affiliated with, endorsed by, or sponsored by Epic Games, Inc.** *Epic Games* and the *Epic Games Launcher* are trademarks of Epic Games, Inc.

## License

[MIT](LICENSE)
