'use strict';

const fold = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/ł/gi, 'l').toLowerCase();
const stamp = (s) => { const n = s ? new Date(s.replace(' ', 'T')).getTime() : 0; return Number.isNaN(n) ? 0 : n; };

function ago(s, locale, now) {
  const ms = stamp(s);
  if (!ms) return '';
  const diff = (ms - Date.now()) / 1000;
  const abs = Math.abs(diff);
  if (abs < 60) return now;
  const rtf = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
  if (abs < 3600) return rtf.format(Math.round(diff / 60), 'minute');
  if (abs < 86400) return rtf.format(Math.round(diff / 3600), 'hour');
  if (abs < 86400 * 30) return rtf.format(Math.round(diff / 86400), 'day');
  return new Date(ms).toLocaleDateString(locale, { day: 'numeric', month: 'short', year: 'numeric' });
}

// The tray always shows every account in the same order as the unfiltered grid.
function profileList(profiles, sort, locale, search) {
  const searchable = profiles.length >= 6;
  const query = searchable ? search : '';
  const byName = (a, b) => a.name.localeCompare(b.name, locale, { sensitivity: 'base' });
  const date = sort === 'used' ? 'lastUsed' : 'saved';
  const ordered = [...profiles].sort((a, b) =>
    Number(!!b.pinned) - Number(!!a.pinned) ||
    (sort !== 'name' && stamp(b[date]) - stamp(a[date])) ||
    byName(a, b));
  const q = fold(query.trim());
  const visible = q ? ordered.filter((p) => fold(p.name).includes(q)) : ordered;
  return { ordered, visible, searchable, query };
}
