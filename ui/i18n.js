'use strict';

/*
 * Tiny i18n runtime: no bundler, no dependencies, runs as a classic script.
 *
 *   const i18n = createI18n({ defaultLocale: 'en', messages: { en, es } });
 *   const { useTranslations, getAvailableLocales, getDefaultLocale } = i18n;
 *   const t = useTranslations(lang);
 *   t('settings.title');                 // nested key lookup
 *   t('session.active', { name: 'Ana' }); // named interpolation: {name}
 *   t('item.count', 3);                 // positional interpolation: {0}
 *
 * Missing keys fall back to `defaultLocale` per key; if absent there too the
 * key itself is returned (and `createI18n` warns, `i18n` stays silent).
 */
(function (global) {
  const DEFAULTS = {
    defaultLocale: 'en',
    messages: {},
    interpolation: { prefix: '{', suffix: '}' },
  };

  function readPath(source, path) {
    return path.split('.').reduce((node, key) => (node == null ? node : node[key]), source);
  }

  function interpolate(text, args, interpolation) {
    const prefix = interpolation?.prefix ?? DEFAULTS.interpolation.prefix;
    const suffix = interpolation?.suffix ?? DEFAULTS.interpolation.suffix;
    const named = args.find((v) => typeof v === 'object' && v !== null && !Array.isArray(v)) || {};
    const positional = args.filter((v) => v !== undefined && (typeof v !== 'object' || v === null || Array.isArray(v)));

    let out = text;
    for (const [key, value] of Object.entries(named)) {
      out = out.split(`${prefix}${key}${suffix}`).join(String(value));
    }
    positional.forEach((value, index) => {
      out = out.split(`${prefix}${index}${suffix}`).join(String(value));
    });
    return out;
  }

  function translator(config, strict) {
    return function useTranslations(locale) {
      return function translate(path, ...args) {
        let text = readPath(config.messages[locale], path);
        if (typeof text !== 'string') text = readPath(config.messages[config.defaultLocale], path);
        if (typeof text !== 'string') {
          if (strict) console.warn(`Translation key '${path}' not found for locale '${locale}'.`);
          return path;
        }
        return interpolate(text, args, config.interpolation);
      };
    };
  }

  function factory(strict) {
    return function createI18n(options = {}) {
      const config = {
        ...DEFAULTS,
        ...options,
        interpolation: { ...DEFAULTS.interpolation, ...(options.interpolation || {}) },
        messages: { ...DEFAULTS.messages, ...(options.messages || {}) },
      };
      return {
        config,
        useTranslations: translator(config, strict),
        getAvailableLocales: () => Object.keys(config.messages),
        getDefaultLocale: () => config.defaultLocale,
        has: (locale, path) => typeof readPath(config.messages[locale], path) === 'string',
      };
    };
  }

  global.createI18n = factory(true);
  global.i18n = factory(false);
  global.i18nStrict = global.createI18n;
  global.createI18nConfig = (config) => config;
  global.defineMessages = (messages) => messages;
})(typeof window !== 'undefined' ? window : globalThis);
