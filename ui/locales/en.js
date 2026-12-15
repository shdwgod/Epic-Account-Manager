'use strict';

/* English messages. Keys are nested so `t('group.key')` resolves them. */
window.LOCALES = window.LOCALES || {};
window.LOCALES.en = {
  "common": {
    "cancel": "Cancel",
    "done": "Done",
    "delete": "Delete"
  },
  "page": {
    "title": "Choose an account"
  },
  "bar": {
    "save": "Save current account",
    "settings": "Settings"
  },
  "toolbar": {
    "search": "Search accounts"
  },
  "session": {
    "checking": "Checking the Launcher…",
    "active": "Signed in as {name}",
    "unsaved": "Signed in as {id}, not saved yet",
    "out": "The Launcher isn’t signed in",
    "running": "Launcher running",
    "closed": "Launcher closed",
    "notFound": "Launcher not found",
    "saveThis": "Save this account",
    "refresh": "Update saved session"
  },
  "tile": {
    "switch": "Switch to {name}",
    "more": "More options",
    "used": "Used {when}",
    "neverUsed": "Not used yet",
    "active": "Active",
    "legacy": "Saved with a password by an older version. Sign in to this account and use “Update saved session”.",
    "legacyShort": "Save it again",
    "switchCue": "Switch",
    "pinned": "Pinned",
    "add": "Add account",
    "saveNamed": "Save {name}"
  },
  "menu": {
    "edit": "Edit profile",
    "pin": "Pin to front",
    "unpin": "Unpin",
    "refresh": "Update saved session"
  },
  "empty": {
    "title": "No saved accounts yet",
    "text": "Sign in to the Epic Games Launcher, then save the account here. Repeat for every account you use.",
    "step1": "Sign in to the Launcher with “Remember me” ticked.",
    "step2": "Come back here and save the account. It is named after your Epic display name.",
    "step3": "Sign out, sign in to the next account and save it too.",
    "none": "No accounts match “{q}”",
    "clear": "Clear search"
  },
  "add": {
    "title": "Add an account"
  },
  "save": {
    "name": "Profile name",
    "busy": "Closing Epic and saving the profile…",
    "done": "Saved “{name}”",
    "updated": "Updated “{name}”",
    "wrongAccount": "The Launcher is signed in to another account. Sign in to “{name}” first.",
    "needSignIn": "The Launcher isn’t signed in. Sign in first."
  },
  "name": {
    "enter": "Enter a name.",
    "taken": "A profile with this name already exists."
  },
  "switch": {
    "busy": "Switching to {name}…",
    "busySub": "Closing the Launcher and restoring the session.",
    "done": "Switched to “{name}”"
  },
  "edit": {
    "title": "Edit profile",
    "picture": "Picture",
    "choose": "Choose picture…",
    "remove": "Remove picture",
    "color": "Colour",
    "note": "Account note",
    "notePlaceholder": "e.g. Daily, Smurf, Ranked grind",
    "auto": "Auto",
    "confirm": "Save changes",
    "done": "Profile updated",
    "imageError": "Could not read this image."
  },
  "game": {
    "title": "A game is running",
    "text": "The game {game} was started by the Launcher. The Launcher must close before switching accounts. Keep the game running or close it?",
    "keep": "Leave the game running",
    "close": "Close Game"
  },
  "delete": {
    "title": "Delete profile",
    "text": "Delete “{name}”? This cannot be undone.",
    "done": "Deleted “{name}”"
  },
  "pin": {
    "on": "“{name}” pinned",
    "off": "“{name}” unpinned"
  },
  "updates": {
    "title": "Updates",
    "portable": "Portable",
    "installed": "Installed",
    "current": "Version {version} · {variant}",
    "manual": "Checks GitHub once at startup and on request. Results are cached for five minutes. Downloads are manual.",
    "notice": "Version {version} is available in Settings → Updates.",
    "check": "Check for updates",
    "checking": "Checking…",
    "available": "Version {version} is available. Published {date}.",
    "latest": "You’re up to date. Latest release is {version}, published {date}.",
    "missing": "No verified package is available for this build. See the release on GitHub.",
    "download": "Download and verify",
    "downloading": "Downloading…",
    "release": "View on GitHub",
    "folder": "Open download folder",
    "replace": "ZIP verified. Quit the app from the tray, then replace only the EXE with the one from the ZIP. Keep the Data folder.",
    "install": "Installer verified. Quit the app from the tray and run the downloaded installer.",
    "data": "Profiles and settings are in Data beside the EXE. Windows ties saved sessions to this user and PC.",
    "migrate": "Moving from an older portable ZIP?",
    "copy": "Before saving any profiles, quit all copies of the app, including the tray icon. Copy this file from the old version.",
    "destination": "Paste it into Data next to this EXE. Never overwrite an existing accounts.json. Reopen the app with the same Windows account on the same PC."
  },
  "settings": {
    "title": "Settings",
    "back": "Back",
    "general": "General",
    "launch": "Open Epic Games Launcher after switching",
    "launchText": "Starts the Launcher with the new account already signed in.",
    "tray": "Keep running in the tray",
    "trayText": "Closing the window hides it. Switch accounts or quit from the tray icon.",
    "order": "Order accounts by",
    "orderText": "Pinned accounts always stay in front.",
    "launcherSection": "Epic Games Launcher",
    "status": {
      "auto": "Found automatically",
      "custom": "Using the file you chose",
      "missing": "Launcher not found"
    },
    "notFound": "Launcher not found",
    "missingHelp": "Choose EpicGamesLauncher.exe so this app can start it.",
    "choose": "Choose file…",
    "auto": "Use automatic",
    "dataSection": "Your data",
    "dataTitle": "Saved accounts",
    "dataText": "Stored only on this PC and protected by Windows.",
    "openData": "Open folder",
    "language": "Language",
    "languageText": "Language of the interface. Account names do not change.",
    "gamesSection": "Quick launch games",
    "gamesHelp": "Offered in the main window and the tray menu. The chosen game starts with the new account after every switch.",
    "confirmClose": "Ask before closing a game",
    "confirmCloseText": "When off, a running game is closed without asking.",
    "gamesNone": "No installed games found. Install a game in the Epic Games Launcher and it will appear here.",
    "gameActive": "Starts after every switch",
    "gameToggle": "Quick launch: {name}"
  },
  "launch": {
    "title": "Start after switching"
  },
  "tray": {
    "open": "Open",
    "quit": "Quit",
    "accounts": "Accounts",
    "actions": "Actions",
    "game": "Game",
    "noGame": "None",
    "launch": "Launch:"
  },
  "sort": {
    "used": "Last used",
    "name": "Name",
    "saved": "Recently saved"
  },
  "rel": {
    "now": "just now"
  },
  "app": {
    "apiMissing": "This window must run inside Epic Account Manager.",
    "fatal": "Something went wrong: {msg}"
  },
  "lang": {
    "en": "English",
    "es": "Español",
    "pl": "Polski"
  },
  "dialog": {
    "pickLauncher": "Select EpicGamesLauncher.exe",
    "pickImage": "Choose a picture",
    "imageFilter": "Images"
},
  "warn": {
    "clear_failed": "Could not reset: {items} (file in use?).",
    "launch_failed": "The account switched, but the launcher did not start: {message}",
    "game_launch_failed": "The account switched, but the game did not start: {message}",
    "game_not_found": "The account switched, but the chosen game is not installed any more."
},
  "errors": {
    "update_network": "Cannot reach GitHub. Check your connection and try again.",
    "update_limit": "GitHub has limited requests. Try again later.",
    "update_unverified": "The package, architecture or SHA-256 checksum could not be verified. No update was installed.",
    "update_invalid": "No valid stable release was found. Check again later.",
    "update_storage": "Cannot save the update. Check free space and the Updates folder. If the drive cannot store the Windows Internet zone, use GitHub in your browser.",
    "update_open": "Could not open the release page in your browser.",
    "update_expired": "Check for updates again before downloading.",
    "update_busy": "An update request is already in progress.",
    "busy": "Another operation is in progress.",
    "launcher_not_found": "Epic Games Launcher not found. Set its path in Settings.",
    "launcher_start_failed": "Could not start the Epic Games Launcher: {detail}",
    "profile_not_found": "Profile does not exist.",
    "profile_legacy_password": "This profile was saved with a password by an older version. Sign in to that account and save it again.",
    "profile_corrupted": "Corrupted profile.",
    "no_epic_token": "No Epic Games token found. Sign in to the Launcher first (with \"Remember me\" enabled).",
    "account_unidentified": "Could not identify the Epic account. Sign in again and wait for the Launcher to finish loading, then try again.",
    "account_mismatch": "The Launcher is signed in to a different Epic account. Switch to the matching account before updating this profile.",
    "account_unverified": "Could not verify which Epic account this profile belongs to. The profile was not changed.",
    "name_required": "Enter a name.",
    "name_taken": "A profile with this name already exists.",
    "image_invalid": "Invalid image.",
    "image_too_large": "Image is too large (max 15 MB).",
    "image_type_unsupported": "Unsupported image type.",
    "color_invalid": "Invalid color.",
    "session_too_large": "Epic session folder is too large to snapshot.",
    "dpapi_encrypt_failed": "Windows DPAPI encryption failed.",
    "dpapi_decrypt_failed": "Cannot decrypt this profile (saved by a different Windows user or PC?).",
    "credential_write_failed": "Could not write the credential to Windows Credential Manager.",
    "credential_delete_failed": "Could not remove the old credential from Windows Credential Manager.",
    "game_running": "A game started by the Launcher is running: {detail}.",
    "process_list_failed": "Could not list the running processes, so the Launcher was not closed.",
    "session_locked": "The Launcher's session files are still in use ({detail}), so nothing was changed. Make sure the Launcher is closed completely and try again.",
    "rollback_failed": "The switch failed and the previous session could not be restored. It is kept in {detail}.",
    "game_launcher_unregistered": "The Epic Games Launcher is not registered to open games. Start it once and try again.",
    "game_launch_failed": "Windows could not start the game (code {detail})."
}
};
