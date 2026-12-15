// Keeps the UI catalogs honest. Run from the repo root:  node ui-dev/check-locales.mjs
//
//  1. every catalog has the same keys as the English one, and the same {placeholders} in each text;
//  2. every error code the Rust core can send has an `errors.<code>` text, and every switch warning
//     a `warn.<code>` text, in every language;
//  3. every `'group.key'` literal in ui/renderer.js points at a text that exists.
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const problems = [];
const notes = [];

/* The catalogs are classic scripts that fill window.LOCALES; load them the way the browser does. */
const localesDir = path.join(root, 'ui', 'locales');
const catalogs = {};
for (const file of fs.readdirSync(localesDir).filter((f) => f.endsWith('.js')).sort()) {
  const sandbox = { window: {} };
  vm.runInNewContext(fs.readFileSync(path.join(localesDir, file), 'utf8'), sandbox, { filename: file });
  Object.assign(catalogs, sandbox.window.LOCALES);
}

function flatten(node, prefix = '', out = new Map()) {
  for (const [key, value] of Object.entries(node)) {
    const full = prefix ? `${prefix}.${key}` : key;
    if (value && typeof value === 'object') flatten(value, full, out);
    else out.set(full, String(value));
  }
  return out;
}
const placeholders = (text) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');

const flat = Object.fromEntries(Object.entries(catalogs).map(([lang, tree]) => [lang, flatten(tree)]));
const reference = flat.en;
if (!reference) throw new Error('ui/locales/en.js is missing');

/* 1. Same keys and placeholders as English. */
for (const [lang, messages] of Object.entries(flat)) {
  if (lang === 'en') continue;
  for (const [key, text] of reference) {
    if (!messages.has(key)) { problems.push(`${lang}: missing "${key}"`); continue; }
    if (placeholders(text) !== placeholders(messages.get(key))) {
      problems.push(`${lang}: "${key}" has placeholders {${placeholders(messages.get(key))}}, English has {${placeholders(text)}}`);
    }
  }
  for (const key of messages.keys()) if (!reference.has(key)) problems.push(`${lang}: "${key}" does not exist in English`);
}

/* 2. Codes the Rust core can send. */
const rustFiles = (dir) => fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
  e.isDirectory() ? rustFiles(path.join(dir, e.name)) : e.name.endsWith('.rs') ? [path.join(dir, e.name)] : []);
const errorCodes = new Set();
for (const file of rustFiles(path.join(root, 'src'))) {
  const source = fs.readFileSync(file, 'utf8');
  for (const m of source.matchAll(/Error::app(?:_detail)?\(\s*"([a-z_]+)"/g)) errorCodes.add(m[1]);
}
// Warnings are built in app.rs as `json!({ "code": "..." ... })`.
const warningCodes = new Set(
  [...fs.readFileSync(path.join(root, 'src', 'app.rs'), 'utf8').matchAll(/"code":\s*"([a-z_]+)"/g)].map((m) => m[1]));

for (const [lang, messages] of Object.entries(flat)) {
  for (const code of errorCodes) if (!messages.has(`errors.${code}`)) problems.push(`${lang}: Rust sends error "${code}" but "errors.${code}" has no text`);
  for (const code of warningCodes) if (!messages.has(`warn.${code}`)) problems.push(`${lang}: Rust sends warning "${code}" but "warn.${code}" has no text`);
}
for (const key of reference.keys()) {
  if (key.startsWith('errors.') && !errorCodes.has(key.slice(7))) notes.push(`"${key}" is never sent by the Rust core`);
  if (key.startsWith('warn.') && !warningCodes.has(key.slice(5))) notes.push(`"${key}" is never sent by the Rust core`);
}

/* 3. Literals like 'game.title' in the UI code must exist. */
const groups = new Set([...reference.keys()].map((k) => k.split('.')[0]));
const renderer = ['renderer.js', 'updates.js'].map((file) => fs.readFileSync(path.join(root, 'ui', file), 'utf8')).join('\n');
for (const m of renderer.matchAll(/'([a-z]+(?:\.[A-Za-z_]+)+)'/g)) {
  const [key] = [m[1]];
  if (groups.has(key.split('.')[0]) && !reference.has(key)) problems.push(`ui/renderer.js uses "${key}", which has no text`);
}

for (const note of notes) console.log(`note: ${note}`);
if (problems.length) {
  for (const p of problems) console.error(`error: ${p}`);
  console.error(`\n${problems.length} problem(s) in the language catalogs.`);
  process.exit(1);
}
console.log(`Language catalogs OK: ${Object.keys(flat).join(', ')}; ${reference.size} texts, ${errorCodes.size} error codes, ${warningCodes.size} warnings.`);
