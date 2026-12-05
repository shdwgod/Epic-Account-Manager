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
  "manage": {
    "enter": "Gestionar cuentas",
    "exit": "Hecho",
    "title": "Gestionar cuentas"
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
    "edit": "Editar {name}",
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
    "auto": "Auto",
    "confirm": "Guardar cambios",
    "done": "Perfil actualizado",
    "imageError": "No se pudo leer esta imagen."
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
    "languageText": "Idioma de la interfaz. Los nombres de las cuentas no cambian."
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
    "es": "Español"
  }
};
