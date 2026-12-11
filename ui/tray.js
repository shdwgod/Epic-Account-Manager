'use strict';

/* The tray popup. The window (src/popup.rs) is created once and shown on right-click; the main window's
   renderer describes what it lists (see syncTray in renderer.js) and the core forwards that here. Clicks go back
   as ids that the core resolves against the list it holds, so this page never names an account itself. */
const SVG = (inner) =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${inner}</svg>`;
const ICONS = {
  open: SVG('<rect x="2" y="4" width="20" height="16" rx="2"/><path d="M2 8h20"/><path d="M6 4v4"/><path d="M10 4v4"/>'),
  plus: SVG('<path d="M12 5v14M5 12h14"/>'),
  gear: SVG('<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>'),
  pencil: SVG('<path d="M17 3a2.85 2.85 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>'),
  power: SVG('<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.8 0"/>'),
};

const panel = document.getElementById('panel');
let model = { accounts: [], games: [], text: {}, locale: 'en' };

const post = (message) => window.ipc?.postMessage(JSON.stringify(message));

function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key === 'html') node.innerHTML = value;
    else if (key.startsWith('on')) node.addEventListener(key.slice(2), value);
    else if (value !== null && value !== undefined) node.setAttribute(key, value);
  }
  node.append(...children.filter((child) => child !== null));
  return node;
}

/* Same wording rules as the home screen's "Used 5 minutes ago", worked out when the menu opens. */
function ago(stamp, text) {
  const ms = new Date(stamp.replace(' ', 'T')).getTime();
  if (Number.isNaN(ms)) return '';
  const diff = (ms - Date.now()) / 1000;
  const abs = Math.abs(diff);
  if (abs < 60) return text.now || '';
  const rtf = new Intl.RelativeTimeFormat(model.locale, { numeric: 'auto' });
  if (abs < 3600) return rtf.format(Math.round(diff / 60), 'minute');
  if (abs < 86400) return rtf.format(Math.round(diff / 3600), 'hour');
  if (abs < 86400 * 30) return rtf.format(Math.round(diff / 86400), 'day');
  return new Date(ms).toLocaleDateString(model.locale, { day: 'numeric', month: 'short', year: 'numeric' });
}

function detailOf(account, text) {
  if (!account.enabled) return { label: account.note || '', warn: true };
  if (account.note) return { label: account.note, warn: false };
  if (account.checked) return { label: text.active, warn: false };
  if (!account.lastUsed) return { label: text.never, warn: false };
  const when = ago(account.lastUsed, text);
  return { label: when && text.used ? text.used.replace('{when}', when) : '', warn: false };
}

const choose = (id) => post({ cmd: 'action', id });

function accountRow(account, index, text) {
  const { label, warn } = detailOf(account, text);
  const pick = el('button', {
    type: 'button', class: 'pick', role: 'menuitemradio', 'aria-checked': String(!!account.checked), title: account.name,
    onclick: () => choose(`account:${index}`),
  }, el('span', { class: 'dot' }), el('span', { class: 'name' }, account.name), el('span', { class: `detail${warn ? ' warn' : ''}` }, label));
  pick.disabled = !account.enabled;
  const edit = el('button', {
    type: 'button', class: 'edit', role: 'menuitem', html: ICONS.pencil,
    title: text.edit || '', 'aria-label': `${text.edit || ''}: ${account.name}`, onclick: () => choose(`edit:${index}`),
  });
  return el('div', { class: `row${account.checked ? ' on' : ''}${account.enabled ? '' : ' off'}` }, pick, edit);
}

function gameRow(id, index, name, checked) {
  return el('div', { class: `row${checked ? ' on' : ''}` },
    el('button', {
      type: 'button', class: 'pick', role: 'menuitemradio', 'aria-checked': String(checked), title: name,
      onclick: () => choose(id === null ? 'game:none' : `game:${index}`),
    }, el('span', { class: 'dot' }), el('span', { class: 'name' }, name)));
}

function actionRow(id, iconName, label, extra = '') {
  return el('div', { class: `row${extra}` },
    el('button', { type: 'button', class: 'action', role: 'menuitem', onclick: () => choose(id) }, el('span', { class: 'ico', html: ICONS[iconName] }), label));
}

function render() {
  const text = model.text || {};
  const parts = [];
  if (model.accounts.length) {
    parts.push(
      el('div', { class: 'heading' }, text.accounts || ''),
      el('div', { class: 'list' }, ...model.accounts.map((account, index) => accountRow(account, index, text))));
  }
  if (model.games?.length) {
    parts.push(
      el('div', { class: 'divider' }),
      el('div', { class: 'heading' }, text.games || ''),
      el('div', { class: 'list games' },
        gameRow(null, -1, text.noGame || 'None', !model.games.some((game) => game.checked)),
        ...model.games.map((game, index) => gameRow(game.id, index, game.name, !!game.checked))));
  }
  parts.push(
    el('div', { class: 'divider' }),
    el('div', { class: 'actions' },
      actionRow('open', 'open', model.open || 'Open'),
      actionRow('add', 'plus', text.add || 'Add account'),
      actionRow('settings', 'gear', text.settings || 'Settings'),
      actionRow('quit', 'power', model.quit || 'Quit', ' quit')));
  panel.replaceChildren(...parts);
}

window.__eamTray = (next) => {
  model = { accounts: [], games: [], text: {}, locale: 'en', ...next };
  render();
};

/* Called each time the popup is brought up: replays the entrance and puts the keyboard on the menu. */
window.__eamTrayShown = () => {
  render(); // "Used 5 minutes ago" must be current, and the menu may have been idle for hours
  panel.classList.remove('in');
  void panel.offsetWidth;
  panel.classList.add('in');
  panel.focus();
};

new ResizeObserver(() => post({ cmd: 'resize', height: Math.ceil(panel.getBoundingClientRect().height) })).observe(panel);

/* A click that reaches only the desktop never arrives here, so losing focus is how the popup closes. */
window.addEventListener('blur', () => post({ cmd: 'blur' }));
document.addEventListener('contextmenu', (e) => e.preventDefault());
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') { post({ cmd: 'hide' }); return; }
  if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) return;
  e.preventDefault();
  // Only the main button of a row takes part: the pencil is reached with Tab.
  const items = [...panel.querySelectorAll('.pick:not(:disabled), .action')];
  if (!items.length) return;
  const at = items.indexOf(document.activeElement);
  const next = e.key === 'Home' ? 0 : e.key === 'End' ? items.length - 1
    : e.key === 'ArrowDown' ? (at + 1) % items.length : (at <= 0 ? items.length - 1 : at - 1);
  items[next].focus();
});

render();
post({ cmd: 'ready' });
