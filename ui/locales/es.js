'use strict';

/* Español messages. Keys are nested so `t('group.key')` resolves them. */
window.LOCALES = window.LOCALES || {};
window.LOCALES.es = {
  "common": {
    "cancel": "Cancelar",
    "done": "Hecho",
    "delete": "Eliminar"
  },
  "page": {
    "title": "Elegir una cuenta"
  },
  "bar": {
    "save": "Guardar cuenta actual",
    "settings": "Ajustes"
  },
  "toolbar": {
    "search": "Buscar cuentas"
  },
  "session": {
    "checking": "Comprobando el Launcher…",
    "active": "Sesión iniciada como {name}",
    "unsaved": "Sesión iniciada como {id}, aún sin guardar",
    "out": "El Launcher no tiene sesión iniciada",
    "running": "Launcher en ejecución",
    "closed": "Launcher cerrado",
    "notFound": "Launcher no encontrado",
    "saveThis": "Guardar esta cuenta",
    "refresh": "Actualizar sesión guardada"
  },
  "tile": {
    "switch": "Cambiar a {name}",
    "more": "Más opciones",
    "used": "Usada {when}",
    "neverUsed": "Aún sin usar",
    "active": "Activa",
    "legacy": "Guardada con contraseña por una versión anterior. Inicia sesión en esta cuenta y usa «Actualizar sesión guardada».",
    "legacyShort": "Volver a guardarla",
    "switchCue": "Cambiar",
    "pinned": "Fijada",
    "add": "Añadir cuenta",
    "saveNamed": "Guardar {name}"
  },
  "menu": {
    "edit": "Editar perfil",
    "pin": "Fijar al principio",
    "unpin": "Quitar fijado",
    "refresh": "Actualizar sesión guardada"
  },
  "empty": {
    "title": "Aún no hay cuentas guardadas",
    "text": "Inicia sesión en Epic Games Launcher y guarda la cuenta aquí. Repite el proceso con cada cuenta que uses.",
    "step1": "Inicia sesión en el Launcher con «Recordarme» marcado.",
    "step2": "Vuelve aquí y guarda la cuenta. Se nombrará según tu nombre visible de Epic.",
    "step3": "Cierra sesión, inicia sesión con la siguiente cuenta y guárdala también.",
    "none": "Ninguna cuenta coincide con «{q}»",
    "clear": "Borrar búsqueda"
  },
  "add": {
    "title": "Añadir una cuenta"
  },
  "save": {
    "name": "Nombre del perfil",
    "busy": "Cerrando Epic y guardando el perfil…",
    "done": "Guardada «{name}»",
    "updated": "Actualizada «{name}»",
    "wrongAccount": "El Launcher tiene otra cuenta iniciada. Inicia sesión en «{name}» primero.",
    "needSignIn": "El Launcher no tiene sesión iniciada. Inicia sesión primero."
  },
  "name": {
    "enter": "Escribe un nombre.",
    "taken": "Ya existe un perfil con este nombre."
  },
  "switch": {
    "busy": "Cambiando a {name}…",
    "busySub": "Cerrando el Launcher y restaurando la sesión.",
    "done": "Cambiado a «{name}»"
  },
  "edit": {
    "title": "Editar perfil",
    "picture": "Imagen",
    "choose": "Elegir imagen…",
    "remove": "Quitar imagen",
    "color": "Color",
    "note": "Nota de la cuenta",
    "notePlaceholder": "p. ej. Daily, Smurf, Ranked grind",
    "auto": "Auto",
    "confirm": "Guardar cambios",
    "done": "Perfil actualizado",
    "imageError": "No se pudo leer esta imagen."
  },
  "game": {
    "title": "Hay un juego en ejecución",
    "text": "El juego {game} se inició desde el Launcher. Para cambiar de cuenta, es necesario cerrar el Launcher. ¿Quieres dejar el juego abierto o cerrarlo?",
    "keep": "Dejar el juego abierto",
    "close": "Cerrar juego"
  },
  "delete": {
    "title": "Eliminar perfil",
    "text": "¿Eliminar «{name}»? No se puede deshacer.",
    "done": "Eliminado «{name}»"
  },
  "pin": {
    "on": "«{name}» fijada",
    "off": "«{name}» sin fijar"
  },
  "settings": {
    "title": "Ajustes",
    "back": "Atrás",
    "general": "General",
    "launch": "Abrir Epic Games Launcher al cambiar de cuenta",
    "launchText": "Inicia el Launcher con la nueva cuenta ya conectada.",
    "tray": "Seguir en la bandeja del sistema",
    "trayText": "Al cerrar la ventana solo se oculta. Cambia de cuenta o sal desde el icono de la bandeja.",
    "order": "Ordenar cuentas por",
    "orderText": "Las cuentas fijadas siempre aparecen delante.",
    "launcherSection": "Epic Games Launcher",
    "status": {
      "auto": "Encontrado automáticamente",
      "custom": "Usando el archivo que elegiste",
      "missing": "Launcher no encontrado"
    },
    "notFound": "Launcher no encontrado",
    "missingHelp": "Elige EpicGamesLauncher.exe para que esta app pueda iniciarlo.",
    "choose": "Elegir archivo…",
    "auto": "Usar automático",
    "dataSection": "Tus datos",
    "dataTitle": "Cuentas guardadas",
    "dataText": "Solo se guardan en este PC y las protege Windows.",
    "openData": "Abrir carpeta",
    "language": "Idioma",
    "languageText": "Idioma de la interfaz. Los nombres de las cuentas no cambian.",
    "gamesSection": "Juegos de inicio rápido",
    "gamesHelp": "Se ofrecen en la ventana principal y en el menú de la bandeja. El juego elegido se abre con la nueva cuenta tras cada cambio.",
    "confirmClose": "Preguntar antes de cerrar un juego",
    "confirmCloseText": "Si se desactiva, el juego en ejecución se cierra sin preguntar.",
    "gamesNone": "No se encontraron juegos instalados. Instala un juego en Epic Games Launcher y aparecerá aquí.",
    "gameActive": "Se inicia tras cada cambio",
    "gameToggle": "Inicio rápido: {name}"
  },
  "launch": {
    "title": "Abrir tras el cambio"
  },
  "tray": {
    "open": "Abrir",
    "quit": "Salir",
    "accounts": "Cuentas",
    "actions": "Acciones",
    "game": "Juego",
    "noGame": "Ninguno",
    "launch": "Iniciar:"
  },
  "sort": {
    "used": "Último uso",
    "name": "Nombre",
    "saved": "Guardadas recientemente"
  },
  "rel": {
    "now": "ahora mismo"
  },
  "app": {
    "apiMissing": "Esta ventana debe ejecutarse dentro de Epic Account Manager.",
    "fatal": "Algo salió mal: {msg}"
  },
  "lang": {
    "en": "English",
    "es": "Español",
    "pl": "Polski"
  },
  "dialog": {
    "pickLauncher": "Selecciona EpicGamesLauncher.exe",
    "pickImage": "Elegir una imagen",
    "imageFilter": "Imágenes"
},
  "warn": {
    "clear_failed": "No se pudo restablecer: {items} (¿archivo en uso?).",
    "launch_failed": "La cuenta cambió, pero el launcher no se inició: {message}",
    "game_launch_failed": "La cuenta cambió, pero el juego no se inició: {message}",
    "game_not_found": "La cuenta cambió, pero el juego elegido ya no está instalado."
},
  "errors": {
    "busy": "Hay otra operación en curso.",
    "launcher_not_found": "No se encontró Epic Games Launcher. Configura su ruta en Ajustes.",
    "launcher_start_failed": "No se pudo iniciar Epic Games Launcher: {detail}",
    "profile_not_found": "El perfil no existe.",
    "profile_legacy_password": "Este perfil se guardó con contraseña en una versión anterior. Inicia sesión en esa cuenta y vuelve a guardarla.",
    "profile_corrupted": "Perfil dañado.",
    "no_epic_token": "No se encontró ningún token de Epic Games. Inicia sesión en el launcher primero (con «Recordarme» activado).",
    "account_unidentified": "No se pudo identificar la cuenta de Epic. Vuelve a iniciar sesión, espera a que el launcher termine de cargar y reinténtalo.",
    "account_mismatch": "El launcher tiene otra cuenta de Epic iniciada. Cambia a la cuenta correspondiente antes de actualizar este perfil.",
    "account_unverified": "No se pudo verificar a qué cuenta de Epic pertenece este perfil. El perfil no se modificó.",
    "name_required": "Escribe un nombre.",
    "name_taken": "Ya existe un perfil con este nombre.",
    "image_invalid": "Imagen no válida.",
    "image_too_large": "La imagen es demasiado grande (máx. 15 MB).",
    "image_type_unsupported": "Tipo de imagen no compatible.",
    "color_invalid": "Color no válido.",
    "session_too_large": "La carpeta de sesión de Epic es demasiado grande para guardarla.",
    "dpapi_encrypt_failed": "Error al cifrar con DPAPI de Windows.",
    "dpapi_decrypt_failed": "No se puede descifrar este perfil (¿guardado por otro usuario de Windows u otro PC?).",
    "credential_write_failed": "No se pudo escribir la credencial en el Administrador de credenciales de Windows.",
    "credential_delete_failed": "No se pudo eliminar la credencial anterior del Administrador de credenciales de Windows.",
    "game_running": "Hay un juego abierto desde el Launcher: {detail}.",
    "process_list_failed": "No se pudo obtener la lista de procesos en ejecución, así que no se cerró el Launcher.",
    "session_locked": "Los archivos de sesión del Launcher siguen en uso ({detail}), así que no se cambió nada. Asegúrate de que el Launcher esté cerrado por completo e inténtalo de nuevo.",
    "rollback_failed": "El cambio falló y no se pudo restaurar la sesión anterior. Se conserva en {detail}.",
    "game_launcher_unregistered": "Epic Games Launcher no está registrado para abrir juegos. Ábrelo una vez y vuelve a intentarlo.",
    "game_launch_failed": "Windows no pudo iniciar el juego (código {detail})."
}
};
