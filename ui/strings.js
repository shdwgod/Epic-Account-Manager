'use strict';

/* i18n bootstrap. Locale catalogs live in ui/locales/, the runtime in ui/i18n.js. */
const LOCALES = window.LOCALES || { en: {} };

const i18n = createI18n({
  defaultLocale: 'en',
  messages: LOCALES,
});

const { useTranslations, getAvailableLocales, getDefaultLocale, has: hasMessage } = i18n;

let locale = getDefaultLocale();
let translate = useTranslations(locale);

const I18N = {
  get locale() { return locale; },
  get locales() { return getAvailableLocales(); },
  getDefaultLocale,
  /* True when the key exists in the active locale (used to pick between a
     translated error code and the backend's English fallback message). */
  has(key) { return hasMessage(locale, key) || hasMessage(getDefaultLocale(), key); },
  languageName(code) {
    const catalog = LOCALES[code] || {};
    return catalog.lang?.[code] || code;
  },
  t(key, vars) { return translate(key, vars); },
  setLocale(next) {
    locale = getAvailableLocales().includes(next) ? next : getDefaultLocale();
    translate = useTranslations(locale);
    document.documentElement.lang = locale;
    return locale;
  },
};

window.I18N = I18N;
window.i18n = i18n;
