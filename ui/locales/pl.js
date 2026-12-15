'use strict';

/* Polski messages. Keys are nested so `t('group.key')` resolves them. */
window.LOCALES = window.LOCALES || {};
window.LOCALES.pl = {
  "common": {
    "cancel": "Anuluj",
    "done": "Gotowe",
    "delete": "Usuń"
  },
  "page": {
    "title": "Wybierz konto"
  },
  "bar": {
    "save": "Zapisz bieżące konto",
    "settings": "Ustawienia"
  },
  "toolbar": {
    "search": "Szukaj kont"
  },
  "session": {
    "checking": "Sprawdzanie Launchera…",
    "active": "Zalogowano jako {name}",
    "unsaved": "Zalogowano jako {id}, jeszcze nie zapisano",
    "out": "Launcher nie jest zalogowany",
    "running": "Launcher działa",
    "closed": "Launcher jest zamknięty",
    "notFound": "Nie znaleziono Launchera",
    "saveThis": "Zapisz to konto",
    "refresh": "Zaktualizuj zapisaną sesję"
  },
  "tile": {
    "switch": "Przełącz na {name}",
    "more": "Więcej opcji",
    "used": "Użyto {when}",
    "neverUsed": "Jeszcze nie używano",
    "active": "Aktywne",
    "legacy": "Zapisane z hasłem w starszej wersji. Zaloguj się na to konto i użyj „Zaktualizuj zapisaną sesję”.",
    "legacyShort": "Zapisz ponownie",
    "switchCue": "Przełącz",
    "pinned": "Przypięte",
    "add": "Dodaj konto",
    "saveNamed": "Zapisz {name}"
  },
  "menu": {
    "edit": "Edytuj profil",
    "pin": "Przypnij na początku",
    "unpin": "Odepnij",
    "refresh": "Zaktualizuj zapisaną sesję"
  },
  "empty": {
    "title": "Brak zapisanych kont",
    "text": "Zaloguj się w Epic Games Launcherze, a potem zapisz konto tutaj. Powtórz to dla każdego konta, którego używasz.",
    "step1": "Zaloguj się w Launcherze z zaznaczoną opcją „Zapamiętaj mnie”.",
    "step2": "Wróć tutaj i zapisz konto. Profil dostanie nazwę z Twojej nazwy wyświetlanej w Epic.",
    "step3": "Wyloguj się, zaloguj na kolejne konto i je też zapisz.",
    "none": "Brak kont pasujących do „{q}”",
    "clear": "Wyczyść wyszukiwanie"
  },
  "add": {
    "title": "Dodaj konto"
  },
  "save": {
    "name": "Nazwa profilu",
    "busy": "Zamykanie Epic i zapisywanie profilu…",
    "done": "Zapisano „{name}”",
    "updated": "Zaktualizowano „{name}”",
    "wrongAccount": "Launcher jest zalogowany na inne konto. Najpierw zaloguj się na „{name}”.",
    "needSignIn": "Launcher nie jest zalogowany. Najpierw się zaloguj."
  },
  "name": {
    "enter": "Wpisz nazwę.",
    "taken": "Profil o tej nazwie już istnieje."
  },
  "switch": {
    "busy": "Przełączanie na {name}…",
    "busySub": "Zamykanie Launchera i przywracanie sesji.",
    "done": "Przełączono na „{name}”"
  },
  "edit": {
    "title": "Edytuj profil",
    "picture": "Obraz",
    "choose": "Wybierz obraz…",
    "remove": "Usuń obraz",
    "color": "Kolor",
    "note": "Komentarz do konta",
    "notePlaceholder": "np. Daily, Smurf, Ranked grind",
    "auto": "Auto",
    "confirm": "Zapisz zmiany",
    "done": "Zaktualizowano profil",
    "imageError": "Nie można odczytać tego obrazu."
  },
  "game": {
    "title": "Gra jest uruchomiona",
    "text": "Gra {game} została uruchomiona przez Launcher. Aby przełączyć konto, Launcher musi zostać zamknięty. Pozostawić grę uruchomioną czy ją zamknąć?",
    "keep": "Zostaw grę uruchomioną",
    "close": "Zamknij grę"
  },
  "delete": {
    "title": "Usuń profil",
    "text": "Usunąć „{name}”? Tej operacji nie można cofnąć.",
    "done": "Usunięto „{name}”"
  },
  "pin": {
    "on": "Przypięto „{name}”",
    "off": "Odpięto „{name}”"
  },
  "updates": {
    "title": "Aktualizacje",
    "portable": "Przenośna",
    "installed": "Zainstalowana",
    "current": "Wersja {version} · {variant}",
    "manual": "Aplikacja sprawdza GitHub raz przy uruchomieniu i na żądanie. Wynik pamięta przez pięć minut. Pobieranie jest ręczne.",
    "notice": "Dostępna jest wersja {version}. Otwórz Ustawienia → Aktualizacje.",
    "check": "Sprawdź aktualizacje",
    "checking": "Sprawdzanie…",
    "available": "Dostępna jest wersja {version}. Data wydania to {date}.",
    "latest": "Masz aktualną wersję. Ostatnie wydanie to {version} z dnia {date}.",
    "missing": "Brak zweryfikowanego pliku dla tej wersji aplikacji. Sprawdź wydanie na GitHubie.",
    "download": "Pobierz i zweryfikuj",
    "downloading": "Pobieranie…",
    "release": "Zobacz na GitHubie",
    "folder": "Otwórz folder pobierania",
    "replace": "Archiwum ZIP zweryfikowane. Zamknij aplikację także w zasobniku i zastąp tylko plik EXE tym z archiwum. Zachowaj folder Data.",
    "install": "Instalator zweryfikowany. Zamknij aplikację także w zasobniku i uruchom pobrany instalator.",
    "data": "Profile i ustawienia są w folderze Data obok EXE. Zapisane sesje są powiązane z tym użytkownikiem Windows i komputerem.",
    "migrate": "Masz profile ze starszego ZIP-a?",
    "copy": "Przed zapisaniem pierwszego profilu zamknij wszystkie kopie aplikacji, także w zasobniku. Skopiuj poniższy plik ze starej wersji.",
    "destination": "Wklej go do folderu Data obok nowego EXE. Nie nadpisuj istniejącego accounts.json. Otwórz aplikację na tym samym koncie Windows i komputerze."
  },
  "settings": {
    "title": "Ustawienia",
    "back": "Wstecz",
    "general": "Ogólne",
    "launch": "Otwórz Epic Games Launcher po przełączeniu",
    "launchText": "Uruchamia Launcher z już zalogowanym nowym kontem.",
    "tray": "Działaj w zasobniku",
    "trayText": "Zamknięcie okna tylko je chowa. Konta przełączysz i aplikację zamkniesz z ikony w zasobniku.",
    "order": "Sortuj konta według",
    "orderText": "Przypięte konta zawsze zostają na początku.",
    "launcherSection": "Epic Games Launcher",
    "status": {
      "auto": "Znaleziono automatycznie",
      "custom": "Używany jest wybrany plik",
      "missing": "Nie znaleziono Launchera"
    },
    "notFound": "Nie znaleziono Launchera",
    "missingHelp": "Wskaż plik EpicGamesLauncher.exe, aby aplikacja mogła go uruchomić.",
    "choose": "Wybierz plik…",
    "auto": "Użyj automatycznego",
    "dataSection": "Twoje dane",
    "dataTitle": "Zapisane konta",
    "dataText": "Przechowywane tylko na tym komputerze i chronione przez Windows.",
    "openData": "Otwórz folder",
    "language": "Język",
    "languageText": "Język interfejsu. Nazwy kont się nie zmieniają.",
    "gamesSection": "Gry szybkiego uruchamiania",
    "gamesHelp": "Pojawiają się w oknie głównym i w menu zasobnika. Wybrana gra uruchamia się z nowym kontem po każdym przełączeniu.",
    "confirmClose": "Pytaj przed zamknięciem gry",
    "confirmCloseText": "Po wyłączeniu uruchomiona gra jest zamykana bez pytania.",
    "gamesNone": "Nie znaleziono zainstalowanych gier. Zainstaluj grę w Epic Games Launcherze, a pojawi się tutaj.",
    "gameActive": "Uruchamia się po każdym przełączeniu",
    "gameToggle": "Szybkie uruchamianie: {name}"
  },
  "launch": {
    "title": "Uruchom po przełączeniu"
  },
  "tray": {
    "open": "Otwórz",
    "quit": "Zakończ",
    "accounts": "Konta",
    "actions": "Akcje",
    "game": "Gra",
    "noGame": "Brak",
    "launch": "Uruchom:"
  },
  "sort": {
    "used": "Ostatnio używane",
    "name": "Nazwa",
    "saved": "Ostatnio zapisane"
  },
  "rel": {
    "now": "przed chwilą"
  },
  "app": {
    "apiMissing": "To okno musi działać wewnątrz Epic Account Manager.",
    "fatal": "Coś poszło nie tak: {msg}"
  },
  "lang": {
    "en": "English",
    "es": "Español",
    "pl": "Polski"
  },
  "dialog": {
    "pickLauncher": "Wybierz EpicGamesLauncher.exe",
    "pickImage": "Wybierz obraz",
    "imageFilter": "Obrazy"
  },
  "warn": {
    "clear_failed": "Nie udało się zresetować: {items} (plik w użyciu?).",
    "launch_failed": "Konto zostało przełączone, ale Launcher się nie uruchomił: {message}",
    "game_launch_failed": "Konto zostało przełączone, ale gra się nie uruchomiła: {message}",
    "game_not_found": "Konto zostało przełączone, ale wybrana gra nie jest już zainstalowana."
  },
  "errors": {
    "update_network": "Nie można połączyć się z GitHubem. Sprawdź połączenie i spróbuj ponownie.",
    "update_limit": "GitHub ograniczył liczbę zapytań. Spróbuj ponownie później.",
    "update_unverified": "Nie udało się potwierdzić zgodności pakietu, architektury lub sumy SHA-256. Niczego nie zainstalowano.",
    "update_invalid": "Nie znaleziono prawidłowego stabilnego wydania. Spróbuj ponownie później.",
    "update_storage": "Nie można zapisać aktualizacji. Sprawdź wolne miejsce i folder Updates. Jeśli dysk nie obsługuje oznaczania plików z Internetu, pobierz plik z GitHuba przez przeglądarkę.",
    "update_open": "Nie udało się otworzyć strony wydania w przeglądarce.",
    "update_expired": "Przed pobraniem sprawdź ponownie dostępność aktualizacji.",
    "update_busy": "Trwa już sprawdzanie lub pobieranie aktualizacji.",
    "busy": "Trwa inna operacja.",
    "launcher_not_found": "Nie znaleziono Epic Games Launchera. Ustaw jego ścieżkę w Ustawieniach.",
    "launcher_start_failed": "Nie udało się uruchomić Epic Games Launchera: {detail}",
    "profile_not_found": "Profil nie istnieje.",
    "profile_legacy_password": "Ten profil został zapisany z hasłem w starszej wersji. Zaloguj się na to konto i zapisz je ponownie.",
    "profile_corrupted": "Uszkodzony profil.",
    "no_epic_token": "Nie znaleziono tokenu Epic Games. Najpierw zaloguj się w Launcherze (z włączoną opcją „Zapamiętaj mnie”).",
    "account_unidentified": "Nie udało się rozpoznać konta Epic. Zaloguj się ponownie, poczekaj, aż Launcher się załaduje, i spróbuj jeszcze raz.",
    "account_mismatch": "Launcher jest zalogowany na inne konto Epic. Przełącz się na pasujące konto, zanim zaktualizujesz ten profil.",
    "account_unverified": "Nie udało się ustalić, do jakiego konta Epic należy ten profil. Profil nie został zmieniony.",
    "name_required": "Wpisz nazwę.",
    "name_taken": "Profil o tej nazwie już istnieje.",
    "image_invalid": "Nieprawidłowy obraz.",
    "image_too_large": "Obraz jest za duży (maks. 15 MB).",
    "image_type_unsupported": "Nieobsługiwany typ obrazu.",
    "color_invalid": "Nieprawidłowy kolor.",
    "session_too_large": "Folder sesji Epic jest za duży, aby zrobić jego migawkę.",
    "dpapi_encrypt_failed": "Szyfrowanie Windows DPAPI nie powiodło się.",
    "dpapi_decrypt_failed": "Nie można odszyfrować tego profilu (zapisał go inny użytkownik Windows lub inny komputer?).",
    "credential_write_failed": "Nie udało się zapisać poświadczenia w Menedżerze poświadczeń systemu Windows.",
    "credential_delete_failed": "Nie udało się usunąć starego poświadczenia z Menedżera poświadczeń systemu Windows.",
    "game_running": "Działa gra uruchomiona przez Launcher: {detail}.",
    "process_list_failed": "Nie udało się pobrać listy uruchomionych procesów, więc Launcher nie został zamknięty.",
    "session_locked": "Pliki sesji Launchera są nadal używane ({detail}), więc nic nie zmieniono. Upewnij się, że Launcher jest całkowicie zamknięty, i spróbuj ponownie.",
    "rollback_failed": "Przełączenie się nie udało i nie można przywrócić poprzedniej sesji. Jej kopia jest w {detail}.",
    "game_launcher_unregistered": "Epic Games Launcher nie jest zarejestrowany do otwierania gier. Uruchom go raz i spróbuj ponownie.",
    "game_launch_failed": "Windows nie mógł uruchomić gry (kod {detail})."
  }
};
