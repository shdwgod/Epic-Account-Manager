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
  "manage": {
    "enter": "Manage accounts",
    "exit": "Done",
    "title": "Manage accounts"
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
    "edit": "Edit {name}",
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
    "auto": "Auto",
    "confirm": "Save changes",
    "done": "Profile updated",
    "imageError": "Could not read this image."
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
  "settings": {
    "title": "Settings",
    "back": "Back",
    "general": "General",
    "launch": "Open Epic Games Launcher after switching",
    "launchText": "Starts the Launcher with the new account already signed in.",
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
    "languageText": "Language of the interface. Account names do not change."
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
    "es": "Español"
  }
};
