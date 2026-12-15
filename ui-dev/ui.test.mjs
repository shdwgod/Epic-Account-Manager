import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import vm from 'node:vm';

const ui = vm.createContext({ window: {}, document: { documentElement: {} } });
for (const file of ['profiles.js', 'locales/en.js', 'locales/es.js', 'locales/pl.js', 'strings.js']) {
  vm.runInContext(readFileSync(new URL('../ui/' + file, import.meta.url), 'utf8'), ui, { filename: file });
}

test('removing the sixth profile clears a hidden search and shows the remaining five', () => {
  const profiles = ['A', 'B', 'C', 'D', 'E', 'Łukasz'].map((name) => ({ name }));
  const filtered = ui.profileList(profiles, 'name', 'pl', 'lukasz');
  assert.equal(filtered.visible.length, 1);
  assert.equal(filtered.visible[0].name, 'Łukasz');
  assert.equal(filtered.ordered.length, 6);
  const remaining = ui.profileList(profiles.slice(0, 5), 'name', 'pl', filtered.query);
  assert.equal(remaining.searchable, false);
  assert.equal(remaining.query, '');
  assert.equal(remaining.visible.length, 5);
});

test('pinned profiles stay first in each sort mode without mutating the source', () => {
  const profiles = [
    { name: 'C', lastUsed: '2026-01-01 10:00' },
    { name: 'B', saved: '2026-01-01 10:00' },
    { name: 'A' },
    { name: 'Z', pinned: true },
  ];
  for (const [mode, expected] of [['used', 'ZCAB'], ['saved', 'ZBAC'], ['name', 'ZABC']]) {
    const { visible } = ui.profileList(profiles, mode, 'en', '');
    assert.equal(visible.map((p) => p.name).join(''), expected);
  }
  assert.equal(profiles[0].name, 'C');
});

test('translations resolve nested keys, preserve literal names and fall back to English', () => {
  const { I18N, LOCALES } = ui.window;
  for (const code of ['pl', 'es', 'en']) {
    I18N.setLocale(code);
    assert.equal(ui.document.documentElement.lang, code);
    assert.equal(I18N.t('tile.active'), LOCALES[code].tile.active);
    assert.ok(I18N.t('tile.switch', { name: 'A $& {id}', id: 'B' }).includes('A $& {id}'));
  }
  I18N.setLocale('pl');
  delete LOCALES.pl.tile.active;
  assert.equal(I18N.t('tile.active'), LOCALES.en.tile.active);
  assert.equal(I18N.has('errors.unknown'), false);
  assert.equal(I18N.t('errors.unknown'), 'errors.unknown');
  assert.equal(I18N.setLocale('unknown'), 'en');
});
