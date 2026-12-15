'use strict';

// The locale scripts populate window.LOCALES before this script runs.
const I18N = (() => {
  const catalogs = window.LOCALES || { en: {} };
  const locales = Object.keys(catalogs);
  const fallback = 'en';
  let locale = fallback;

  function message(key) {
    const parts = key.split('.');
    const read = (code) => parts.reduce((node, part) => node?.[part], catalogs[code]);
    const text = read(locale);
    return typeof text === 'string' ? text : read(fallback);
  }

  return {
    get locale() { return locale; },
    locales,
    getDefaultLocale: () => fallback,
    languageName: (code) => catalogs[code]?.lang?.[code] || code,
    has: (key) => typeof message(key) === 'string',
    t(key, vars = {}) {
      const text = message(key);
      if (typeof text !== 'string') return key;
      return text.replace(/\{(\w+)\}/g, (token, name) => Object.hasOwn(vars, name) ? String(vars[name]) : token);
    },
    setLocale(next) {
      locale = locales.includes(next) ? next : fallback;
      document.documentElement.lang = locale;
      return locale;
    },
  };
})();

window.I18N = I18N;
