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

test('manual checks and concurrent clicks share a single pending request', async () => {
  let checks = 0;
  let downloads = 0;
  let finish;
  const release = { version: '2.4.1', newer: true };
  const api = {
    checkUpdate() {
      checks++;
      return new Promise((resolve) => { finish = resolve; });
    },
    downloadUpdate(version) {
      assert.equal(version, release.version);
      downloads++;
      return { ok: false, error: { code: 'update_unverified' } };
    },
  };
  const context = vm.createContext({ window: { api }, rpc: (reply) => reply, $: () => null });
  vm.runInContext(readFileSync(new URL('../ui/updates.js', import.meta.url), 'utf8'), context);
  assert.equal(checks, 0);
  const pending = context.requestUpdate('checkUpdate');
  await context.requestUpdate('checkUpdate');
  assert.equal(checks, 1);
  finish({ ok: true, data: release });
  await pending;
  assert.equal(downloads, 0);
  await context.requestUpdate('downloadUpdate');
  assert.equal(downloads, 1);
  assert.equal(vm.runInContext('updates.downloaded', context), false);
  assert.equal(vm.runInContext('updates.error.code', context), 'update_unverified');
});

test('startup checks once, only announces newer versions and never downloads', async () => {
  for (const reply of [{ ok: false, error: 'offline' }, { ok: true, data: { newer: false } },
    { ok: true, data: { version: '2.5.0', newer: true } }]) {
    let calls = 0;
    const notices = [];
    const context = vm.createContext({
      window: { api: { checkUpdate: () => { calls++; return reply; } } },
      rpc: (value) => value, $: () => null, t: (_, vars) => vars.version, toast: (text) => notices.push(text),
    });
    vm.runInContext(readFileSync(new URL('../ui/updates.js', import.meta.url), 'utf8'), context);
    await context.checkAtStartup();
    await context.checkAtStartup();
    assert.equal(calls, 1);
    assert.deepEqual(notices, reply.data?.newer ? ['2.5.0'] : []);
    assert.equal(vm.runInContext('updates.error', context), null);
  }
});
