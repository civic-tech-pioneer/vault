// The vault page (TECHNICAL 4): add, replace and delete typed values; each key with its source
// and the mods that read it; the read log. It calls only `manage`, and no call returns a value.
const form = document.getElementById('add');
const keyInput = document.getElementById('key');
const valueInput = document.getElementById('value');
const alertBox = document.getElementById('error');
const keysBody = document.querySelector('#keys tbody');
const logBody = document.querySelector('#log tbody');

const SAY = {
  'bad-key': 'A key is lower-case letters and digits in dotted parts, such as jev.key, at most 128 characters.',
  'bad-value': 'A value is 1 to 16384 bytes; one that starts with ${ must be ${WATANE_VAULT_<NAME>}.',
  'not-typed': 'That key has no typed value to delete.',
  'not-page': 'Only the vault page manages keys.',
};
// Any other failure (an unknown case, a rejected call) shows this, never the error's own words: a
// host error that echoed the call's args would otherwise put the value on the page (vault#9).
const GENERIC = 'That did not work. Try again; if it goes on, restart watane.';
const SOURCE = { typed: 'typed', environment: 'environment', missing: 'missing' };
const OUTCOME = { read: 'read', 'not-found': 'not found', 'not-in-scope': 'refused: not in scope', 'bad-key': 'refused: bad key' };

// A label from one of the maps above, or the host's own word (R1.2): never an inherited property.
const label = (map, name) => (Object.prototype.hasOwnProperty.call(map, name) ? map[name] : name);
const say = (text) => { alertBox.textContent = text || ''; };

// A manage call: resolves with the ok value, or shows the refusal and rejects.
function manage(fn, args) {
  return watane.call('manage.' + fn, args || null).then((result) => {
    if (result && Object.prototype.hasOwnProperty.call(result, 'err')) {
      say(Object.prototype.hasOwnProperty.call(SAY, result.err) ? SAY[result.err] : GENERIC);
      throw new Error('refused');
    }
    return result ? result.ok : result;
  }, () => { say(GENERIC); throw new Error('failed'); });
}

function cell(row, text, className) {
  const td = document.createElement('td');
  td.textContent = text;
  if (className) td.className = className;
  row.appendChild(td);
  return td;
}

function badge(text, kind) {
  const span = document.createElement('span');
  span.className = 'badge' + (kind ? ' ' + kind : '');
  span.textContent = text;
  return span;
}

function sourceCell(row, info) {
  const td = cell(row, '');
  td.appendChild(badge(label(SOURCE, info.source), info.source === 'missing' ? 'warn' : ''));
  if (info.reference) {
    const p = document.createElement('div');
    p.className = 'hint';
    p.textContent = 'reads ' + info.reference;
    td.appendChild(p);
  }
  if (info.typed && info.environment) {
    const p = document.createElement('div');
    p.className = 'hint';
    p.textContent = 'hides the environment value';
    td.appendChild(p);
  }
}

function actions(row, info) {
  const td = cell(row, '', 'actions');
  const replace = document.createElement('button');
  replace.type = 'button';
  replace.className = 'quiet sm';
  replace.textContent = info.typed ? 'Replace' : 'Type a value';
  replace.addEventListener('click', () => {
    keyInput.value = info.key;
    valueInput.value = '';
    valueInput.focus();
  });
  td.appendChild(replace);
  if (!info.typed) return;
  const del = document.createElement('button');
  del.type = 'button';
  del.className = 'quiet sm danger';
  del.textContent = 'Delete';
  // A deleted value cannot come back (the page never holds it), so the first click arms.
  del.addEventListener('click', () => {
    if (del.dataset.armed !== 'yes') {
      del.dataset.armed = 'yes';
      del.textContent = 'Delete ' + info.key + '?';
      setTimeout(() => { del.dataset.armed = ''; del.textContent = 'Delete'; }, 4000);
      return;
    }
    manage('delete', { key: info.key }).then(() => { say(''); read(); }, () => {});
  });
  td.appendChild(del);
}

function showKeys(list) {
  keysBody.replaceChildren();
  document.getElementById('no-keys').hidden = list.length > 0;
  for (const info of list) {
    const row = document.createElement('tr');
    cell(row, info.key, 'key');
    sourceCell(row, info);
    cell(row, info.callers.length ? info.callers.join(', ') : '—');
    actions(row, info);
    keysBody.appendChild(row);
  }
}

function showLog(entries) {
  logBody.replaceChildren();
  document.getElementById('no-log').hidden = entries.length > 0;
  for (const entry of entries) {
    const row = document.createElement('tr');
    cell(row, new Date(Number(entry['at-ms'])).toLocaleString(), 'num');
    cell(row, entry.caller);
    cell(row, entry.key === null ? '(bad key)' : entry.key, 'key');
    cell(row, label(OUTCOME, entry.outcome));
    logBody.appendChild(row);
  }
}

function read() {
  manage('list').then(showKeys, () => {});
  manage('log').then(showLog, () => {});
}

form.addEventListener('submit', (event) => {
  event.preventDefault();
  const key = keyInput.value.trim();
  // The value leaves the field once it is saved; a refusal keeps it in the password field, so the
  // person corrects the key without typing the secret again (vault#4). The refusal names no value.
  manage('set', { key, value: valueInput.value }).then(() => {
    valueInput.value = '';
    keyInput.value = '';
    say('');
    read();
  }, () => {});
});

watane.on((message) => { if (message.type === 'changed') read(); });
read();
