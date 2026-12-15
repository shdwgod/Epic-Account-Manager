# Changelog

## 2.4.0 (Release)

- **One automatic check at startup** and manual checks in Settings with release dates, GitHub links and verified downloads for each edition ([#10](https://github.com/shdwgod/Epic-Account-Manager/issues/10)).
- **Portable storage** beside the EXE, including profiles, settings, backups, downloads and WebView2 data. See the [migration guide](README.md#moving-from-a-zip-through-v235) before upgrading an older ZIP.
- Profile edits now save together. The account list clears a hidden filter when fewer than six profiles remain.

## 2.3.5 (Release)

### Added
- **Tray icon** with quick account switching. Left-click opens the window; right-click lists the saved accounts in the same order as the home screen. A switch from the tray opens the window only when it has something to ask or report.
- The tray icon's tooltip names the signed-in account under the app name.
- **Keep running in the tray** setting (off by default): closing the window hides it instead of exiting.
- **Quick launch games.** Settings lists the games installed in the Epic Games Launcher (Preview `installations.jsonl`); each is shown with its icon and can be offered for quick launch. A launch bar under the accounts and at the bottom of the tray menu chooses one of the offered games, or none. With a game chosen, every account switch asks before closing a running game (the question can be turned off in Settings) (also a copy an earlier switch left running, found by its folder), switches the account and starts the chosen game for the new account through the Launcher's own `com.epicgames.launcher://` address.
- A game that cannot be started, or is no longer installed, is a warning after a completed switch, not a failed switch.


### Changed
- **Animations throughout the app.** Views slide between Home and Settings; dialogs, menus and toasts animate in and out (a dialog shakes on a validation error); tiles glide to their new place when accounts are pinned, sorted or searched, grow in when added and shrink away when deleted, and lean towards the pointer on hover; switches spring, live status dots pulse, the background glow drifts, and the tray menu lists its accounts one by one.
- **The tray menu is a custom popup** instead of the native Windows menu: accounts with the time of last use, an active-account indicator and an edit button, plus Add account, Settings and Quit. It opens next to the tray icon on right-click and closes when it loses focus. If the popup cannot be created, the native menu is used.
- **The installer defaults to a per-user installation**, so a new installation does not require administrator rights. An all-users installation remains available and requires administrator rights. Updates preserve the previous installation mode.
- **App icon**

### Fixed
- **The tray popup no longer depends on a system-wide hook that is always on.** The foreground-window hook is now installed only while the popup is open and removed when it closes, and a refusal from Windows no longer stops the app from starting (the popup then closes on its own focus events). A click elsewhere within the first moments after the popup opened is no longer missed.
- A switch that fails after the old session was cleared now puts the previous session and credential back and reopens the Launcher. If even that fails, the error names the backup folder.

## 2.3.0

### Security
- Updated `wry` to 0.58 and `tao` to 0.38. This moves the Linux-only `gtk`/`glib` dependencies off the vulnerable `glib` 0.18 (GHSA-wrw7-89jp-8q8g, fixed in 0.20); the lock file now has `glib` 0.22. The Windows build never compiled that code.

### Added
- **Polish** (`pl`) interface language. The language list in Settings is built from the catalogs in `ui/locales/`, and the first start now picks the system language whenever a catalog exists for it (it used to know only Spanish).

### Changed
- **No more passwords.** Profiles are protected by Windows DPAPI only; the password option, strength meter and the "Require a password" setting are gone. Profiles saved with a password by an older version can no longer be opened: sign in to the account and use *Update saved session* once.
- **Saving is one click.** The save dialog is gone; a new profile is named after the account's Epic display name, read from the Launcher's `auth.json` (`prod.account_info.display_name`). A duplicate name gets a ` (2)` suffix, and without `auth.json` the account id is used. Re-saving the same account refreshes its existing profile and keeps a name you chose.
- The status banner shows the display name of an account that is not saved yet.
- **Data folder moved** to `%LOCALAPPDATA%\EpicAccountManager` (profiles, backups and the WebView2 cache are all there now). Data from the old `%USERPROFILE%\EpicAccountManager` is copied over automatically the first time the new folder has no `accounts.json`.

- **Settings** redesigned as grouped rows (launch behaviour, Launcher location with its status, saved accounts folder); the version/disclaimer and shortcut footers are gone.

- **New home screen, profile-picker style.** Accounts are big tiles in the middle of the window. Hovering (or tabbing to) a tile lifts it, rings it in white, shows a **Switch** cue and tints the background with the account's colour; the tiles rise in once on start. The last tile saves the account the Launcher is signed in to (or explains how to add one). **Manage accounts** turns every tile into an edit button, and *Edit profile* now has *Delete profile* in it. Pin, update and delete are still in the tile's ⋯ menu and the right-click menu.
- No app name in the top bar (the window title already has it). The Launcher state, the signed-in account and its actions sit in one capsule under the title instead of a card; the active account carries an **Active** badge.
- Accounts get a stable, distinct colour of their own (change it in *Edit profile*, **Auto** goes back to the default). The list view, the layout switch and the sort box are gone; **Order accounts by** moved to Settings, and search (6+ accounts) is a search icon in the top bar.
- Buttons are pills, the main action is white, and the UI dev mock data uses English names only.
- **Settings is now a page** instead of a pop-up: big rows, the whole "Open Launcher after switching" row toggles, and the Launcher path is shown in full with a clear status (found automatically / your own file / not found). `Esc` or **Back** returns to the accounts.

### Fixed
- **Epic Games Launcher 0.127 and later.** When a session is too long for one Windows Credential Manager entry, the Launcher seals it in `auth.json` (`prod.encrypted_tokens.data`) and there is no credential at all. Saving failed with "No Epic Games token found" and no account could be saved or switched. An account is now saved when it has the credential, the sealed token, or both. Switching to an account without a credential deletes the credential left by the previous one, so it cannot be used by mistake. The sealed token is never decrypted. A profile saved this way is refused by older builds of this app instead of being half-restored. (Same problem as TcNo-Acc-Switcher#574 / #576.)
- **Switching no longer closes a running game.** The Launcher used to be closed by image name, which also took down anything that depends on it. The app now lists the running processes first and closes the Launcher (without its process tree), its own WebView2 helpers (with theirs) and nothing else. Another app's `msedgewebview2.exe` is never touched, and neither is a game.
- **A game that is running is asked about**, before anything is closed: *Leave the game running*, *Close the game too* or *Cancel*. This applies to switching and to saving, and the UI dev server can pretend a game is running with `?game`. The backend answers `game_running` until `save` / `switch` get `game: "keep"` or `game: "close"`. If the process list cannot be read the command fails with `process_list_failed` and nothing is changed.
- Moving the session folders into the backup is retried for up to 5 seconds while Windows may still hold them (the Launcher's WebView2 keeps `EBWebView` locked for a moment), instead of giving up after the first failed rename. Errors that waiting cannot fix go straight to the copy-and-delete fallback.
- **Commands no longer overwrite each other's changes.** Renaming, deleting, editing a profile and changing settings used to read `accounts.json` and write it back on their own, so one made while a switch was waiting for the Launcher to exit could be lost. They now wait for a running `save` / `switch` to finish; a second `save` / `switch` is still refused with `busy`.
- **A switch stops when the old session cannot be moved out of the way** (the Launcher's `auth` folder is still locked). Nothing has been written at that point, so the app answers `session_locked`, starts the Launcher again if it was running, and leaves the previous account signed in instead of mixing two sessions. A folder whose move failed half-way is put back from the copy.
- Deleting a profile that does not exist is now an error (`profile_not_found`) instead of a silent success.

### Removed
- The `setLock` command and the `password` argument of `save` / `switch`.
- **All the password code**: the scrypt / HMAC / SHA-256 encryption layer (`ETM2` and the v1 XOR format), the `wrong_password` error and its texts, and the `scrypt`, `hmac`, `sha2` and `getrandom` dependencies (15 fewer crates in `Cargo.lock`, a smaller exe, no half-second key derivation). Only the DPAPI-only `ETM0` format (profile version 4) is read and written. Password-free profiles of the Electron version keep opening, which the Node compatibility test still checks.
- Profiles saved with a password (v1-v3) are shown with a warning and refused with `profile_legacy_password` before anything is closed. Saving the same account again replaces such a profile in place (found by its email) and keeps its name, pin, colour and picture.

### Development
- `node ui-dev/check-locales.mjs` (and a CI step) checks that every language has the same texts and `{placeholders}` as English, that every error and warning code the Rust core can send has a text, and that every `'group.key'` used in `ui/renderer.js` exists.
- `dist/` is ignored by git.

## 2.1.0

### UI
- Completely redesigned interface: profile tiles (or a compact list), live status banner, search, sorting, pinning, per-profile colours.
- Single-step save dialog with password strength meter; detects when the signed-in account is already saved and warns before replacing a profile with a different account.
- Errors (for example a wrong password) are shown inside the dialog instead of closing it.
- Keyboard shortcuts: `Ctrl+F`, `Ctrl+N`, `Ctrl+,`, arrow keys; right-click profile menu.
- The UI recovers from backend errors instead of failing silently.

### Build and release
- Reworked GitHub Actions workflow: separate UI check, test + build and release jobs, `--locked` builds, tag/version consistency check, SHA-256 checksums.
- The executable is named `Epic Account Manager.exe`; releases ship it in `Epic-Account-Manager-vX.Y.Z-windows.zip` because GitHub rewrites spaces in asset names to dots.
- The exe's version resource now carries the proper product and original file name.

### Core
- New `setMeta` command (pin and colour); re-saving a profile keeps its picture, pin, colour and last-used time.
- A Launcher that cannot be started after a successful switch is now a warning, not a failed switch.
- The UI is served from an asset table; the exposed state includes the app version.

## 2.0.0
- Rewrite in Rust with a WebView2 window (no Electron, no Node.js).
