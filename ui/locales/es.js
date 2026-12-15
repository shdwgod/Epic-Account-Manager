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
  "updates": {
    "title": "Actualizaciones",
    "portable": "Portátil",
    "installed": "Instalada",
    "current": "Versión {version} · {variant}",
    "manual": "Se consulta GitHub una vez al iniciar y a petición. El resultado se guarda cinco minutos. Las descargas son manuales.",
    "notice": "La versión {version} está disponible en Ajustes → Actualizaciones.",
    "check": "Buscar actualizaciones",
    "checking": "Buscando…",
    "available": "Ya está disponible la versión {version}, publicada el {date}.",
    "latest": "Estás al día. La última versión es la {version}, publicada el {date}.",
    "missing": "No hay un paquete verificado para esta edición. Consulta la versión en GitHub.",
    "download": "Descargar y verificar",
    "downloading": "Descargando…",
    "release": "Ver en GitHub",
    "folder": "Abrir carpeta de descarga",
    "replace": "ZIP verificado. Cierra la aplicación también desde la bandeja y sustituye solo el EXE por el del ZIP. Conserva la carpeta Data.",
    "install": "Instalador verificado. Cierra la aplicación también desde la bandeja y ejecuta el instalador descargado.",
    "data": "Los perfiles y ajustes están en Data, junto al EXE. Windows vincula las sesiones guardadas a este usuario y este equipo.",
    "migrate": "¿Vienes de un ZIP portátil anterior?",
    "copy": "Antes de guardar perfiles, cierra todas las copias de la aplicación, incluida la de la bandeja. Copia este archivo de la versión anterior.",
    "destination": "Pégalo en Data junto al nuevo EXE. No sobrescribas un archivo accounts.json existente. Abre la aplicación con el mismo usuario de Windows en el mismo equipo."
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
    "update_network": "No se puede conectar con GitHub. Comprueba tu conexión e inténtalo de nuevo.",
    "update_limit": "GitHub ha limitado las solicitudes. Inténtalo más tarde.",
    "update_unverified": "No se pudo verificar el paquete, la arquitectura o la suma SHA-256. No se instaló nada.",
    "update_invalid": "No se encontró una versión estable válida. Inténtalo más tarde.",
    "update_storage": "No se puede guardar la actualización. Comprueba el espacio libre y la carpeta Updates. Si la unidad no admite la marca de Internet de Windows, usa GitHub en el navegador.",
    "update_open": "No se pudo abrir la página de la versión en el navegador.",
    "update_expired": "Busca actualizaciones de nuevo antes de descargar.",
    "update_busy": "Ya hay una solicitud de actualización en curso.",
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
