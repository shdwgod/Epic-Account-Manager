'use strict';

// Preserve the result if Settings is rebuilt (navigation or a language change).
const updates = { release: null, pending: '', error: null, downloaded: false };

let startupChecked = false;

function checkAtStartup() {
  if (startupChecked) return;
  startupChecked = true;
  return requestUpdate('checkUpdate', true);
}

async function requestUpdate(action, startup = false) {
  if (updates.pending) return;
  updates.pending = action;
  updates.error = null;
  renderUpdates();
  try {
    const reply = await rpc(window.api[action](updates.release?.version));
    if (action === 'checkUpdate') {
      updates.release = reply.ok ? reply.data : null;
      updates.downloaded = false;
      const available = !!updates.release?.newer;
      $('#btnSettings')?.classList.toggle('has-update', available);
      if (startup && available) toast(t('updates.notice', { version: updates.release.version }));
    }
    if (!reply.ok && !startup) updates.error = reply.error;
    else if (action === 'downloadUpdate') updates.downloaded = true;
  } finally {
    updates.pending = '';
    renderUpdates();
  }
}

function renderUpdates() {
  const box = $('#updates');
  if (!box) return;
  const { release, pending, downloaded, error } = updates;
  const button = (action, label, title, primary = false) => h('button', {
    type: 'button', class: primary ? 'btn small primary' : 'btn small', disabled: !!pending, title,
    onclick: () => requestUpdate(action),
  }, label);
  const variant = t(state.portable ? 'updates.portable' : 'updates.installed');
  const summary = h('div', { class: 'setting-text' },
    h('b', {}, t('updates.current', { version: state.version, variant })),
    h('p', {}, t('updates.manual')));
  const controls = h('div', { class: 'row-actions' },
    button('checkUpdate', t(pending === 'checkUpdate' ? 'updates.checking' : 'updates.check')));
  const parts = [summary];
  if (release) {
    const date = new Date(release.publishedAt).toLocaleDateString(I18N.locale, { dateStyle: 'long' });
    parts.push(h('p', {}, t(release.newer ? 'updates.available' : 'updates.latest', { version: release.version, date })));
    if (release.newer) {
      if (!release.asset) parts.push(h('p', {}, t('updates.missing')));
      else {
        parts.push(h('div', { class: 'pathbox' }, release.asset, h('br'), 'SHA-256 ', release.sha256));
        if (downloaded) {
          parts.push(h('p', {}, t(state.portable ? 'updates.replace' : 'updates.install')));
          controls.append(button('openUpdateFolder', t('updates.folder'), null, true));
        } else {
          controls.append(button('downloadUpdate', t(pending === 'downloadUpdate' ? 'updates.downloading' : 'updates.download'), release.asset, true));
        }
      }
    }
    controls.append(button('openRelease', t('updates.release'), release.page));
  }
  if (error) parts.push(h('p', { class: 'update-error', role: 'alert' }, errorText(error)));
  box.replaceChildren(...parts, controls);
}

function migrationHelp() {
  return h('details', { class: 'migration' },
    h('summary', {}, t('updates.migrate')),
    h('p', {}, t('updates.copy')),
    h('div', { class: 'pathbox' }, '%LOCALAPPDATA%\\EpicAccountManager\\accounts.json'),
    h('p', {}, t('updates.destination')));
}
