'use strict';

/* i18n bootstrap. Locale catalogs live in ui/locales/, the runtime in ui/i18n.js. */
const LOCALES = window.LOCALES || { en: {} };

const i18n = createI18n({
  defaultLocale: 'en',
  messages: LOCALES,
});

const { useTranslations, getAvailableLocales, getDefaultLocale } = i18n;

let locale = getDefaultLocale();
let translate = useTranslations(locale);

const I18N = {
  get locale() { return locale; },
  get locales() { return getAvailableLocales(); },
  getDefaultLocale,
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
