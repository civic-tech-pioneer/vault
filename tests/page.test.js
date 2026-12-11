// The vault page (`ui/app.js`, TECHNICAL 4) against a scripted `watane` and a small DOM: what the
// form does with a typed value, and what the page draws from manage.list and manage.log replies.
// Run: `node tests/page.test.js` (check.sh runs it). No browser, no dependency.
'use strict';
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const SOURCE = fs.readFileSync(path.join(__dirname, '..', 'ui', 'app.js'), 'utf8');
const SECRET = 'typed-page-secret-9d41';
const GENERIC = 'That did not work. Try again; if it goes on, restart watane.';

class El {
  constructor(tag) {
    this.tag = tag; this.children = []; this.listeners = {}; this.dataset = {};
    this.className = ''; this.hidden = false; this.value = ''; this.text = '';
  }
  get textContent() { return this.text + this.children.map((c) => c.textContent).join(' '); }
  set textContent(text) { this.text = String(text); this.children = []; }
  appendChild(child) { this.children.push(child); return child; }
  replaceChildren() { this.children = []; }
  addEventListener(type, fn) { (this.listeners[type] = this.listeners[type] || []).push(fn); }
  fire(type) { for (const fn of this.listeners[type] || []) fn({ preventDefault() {} }); }
  focus() {}
}

// A page over `replies`: fn -> the reply (or a function of the args) that watane.call resolves to.
function load(replies) {
  const ids = {};
  for (const id of ['add', 'key', 'value', 'error', 'no-keys', 'no-log']) ids[id] = new El(id);
  const bodies = { '#keys tbody': new El('tbody'), '#log tbody': new El('tbody') };
  const calls = [];
  const logged = [];
  const sink = (...args) => logged.push(args.map(String).join(' '));
  const watane = {
    call(fn, args) {
      calls.push({ fn, args });
      const reply = replies[fn];
      // A reply function may throw: the call then rejects, as a transport error does.
      return new Promise((resolve) => resolve(typeof reply === 'function' ? reply(args) : reply));
    },
    on() {},
  };
  const document = {
    getElementById: (id) => ids[id],
    querySelector: (sel) => bodies[sel],
    createElement: (tag) => new El(tag),
  };
  vm.runInNewContext(SOURCE, {
    document, watane, setTimeout: () => 0,
    console: { log: sink, error: sink, warn: sink, info: sink, debug: sink },
  });
  const text = () => [ids.error, bodies['#keys tbody'], bodies['#log tbody']].map((e) => e.textContent).join('\n');
  return { ids, bodies, calls, logged, text };
}

const settle = () => new Promise((resolve) => setImmediate(resolve));

const LIST = [
  { key: 'gh.token', source: 'environment', typed: false, environment: true, reference: null, callers: [] },
  { key: 'jev.key', source: 'typed', typed: true, environment: true, reference: null, callers: ['local/a', 'local/b'] },
  { key: 'ref.key', source: 'typed', typed: true, environment: false, reference: 'WATANE_VAULT_GH_TOKEN', callers: [] },
];
const LOG = [
  { 'at-ms': 1765250000000, caller: 'local/a', key: 'jev.key', outcome: 'read' },
  { 'at-ms': 1765240000000, caller: 'local/a', key: null, outcome: 'bad-key' },
];

async function refusedKeyKeepsValue() {
  let answer = { err: 'bad-key' };
  const page = load({ 'manage.list': { ok: LIST }, 'manage.log': { ok: LOG }, 'manage.set': () => answer });
  await settle();
  page.ids.key.value = 'Jev Key';
  page.ids.value.value = SECRET;
  page.ids.add.fire('submit');
  await settle();
  // F-SECRET-1 (vault#4): a refused key keeps the typed value in its (password) field, and the
  // refusal says why without it.
  assert.strictEqual(page.ids.value.value, SECRET);
  assert.strictEqual(page.ids.key.value, 'Jev Key');
  assert.match(page.ids.error.textContent, /^A key is lower-case letters/);
  assert.strictEqual(JSON.stringify(page.calls.filter((c) => c.fn === 'manage.set').map((c) => c.args)),
    JSON.stringify([{ key: 'Jev Key', value: SECRET }]));

  // The corrected key saves; then the value leaves the field and the page re-reads.
  answer = { ok: null };
  page.ids.key.value = 'jev.key';
  const before = page.calls.length;
  page.ids.add.fire('submit');
  await settle();
  assert.strictEqual(page.ids.value.value, '');
  assert.strictEqual(page.ids.key.value, '');
  assert.strictEqual(page.ids.error.textContent, '');
  assert.deepStrictEqual(page.calls.slice(before).map((c) => c.fn), ['manage.set', 'manage.list', 'manage.log']);
  // F-SECRET-1: the value reached no text of the page and no log.
  assert.ok(!page.text().includes(SECRET), page.text());
  assert.ok(!page.logged.join('\n').includes(SECRET), page.logged);
}

async function refusedValueKeepsValue() {
  const page = load({ 'manage.list': { ok: [] }, 'manage.log': { ok: [] }, 'manage.set': { err: 'bad-value' } });
  await settle();
  page.ids.key.value = 'a.b';
  page.ids.value.value = '${' + SECRET;
  page.ids.add.fire('submit');
  await settle();
  // F-SECRET-1: any refusal keeps the value for the person to correct; its text names no value.
  // vault#12 P1.1: the bad-value case shows its own text.
  assert.match(page.ids.error.textContent, /^A value is 1 to 16384 bytes/);
  assert.strictEqual(page.ids.value.value, '${' + SECRET);
  assert.ok(!page.text().includes(SECRET), page.text());
}

async function draws() {
  const page = load({ 'manage.list': { ok: LIST }, 'manage.log': { ok: LOG } });
  await settle();
  const rows = page.bodies['#keys tbody'].children.map((r) => r.children.map((c) => c.textContent));
  // F-PAGE-1: each key with its source; a reference shows its variable's name.
  assert.deepStrictEqual(rows.map((r) => r[0]), ['gh.token', 'jev.key', 'ref.key']);
  assert.ok(rows[0][1].startsWith('environment'), rows[0]);
  assert.ok(rows[2][1].includes('reads WATANE_VAULT_GH_TOKEN'), rows[2]);
  // F-PAGE-2: the typed jev.key hides an environment value, and says so.
  assert.ok(rows[1][1].includes('hides the environment value'), rows[1]);
  assert.ok(!rows[0][1].includes('hides'), rows[0]);
  // F-PAGE-3: the callers per key.
  assert.strictEqual(rows[1][2], 'local/a, local/b');
  assert.strictEqual(rows[0][2], '—');
  // F-PAGE-4: replace and delete for a typed value, add for an environment-only key.
  assert.ok(rows[1][3].includes('Replace') && rows[1][3].includes('Delete'), rows[1]);
  assert.ok(rows[0][3].includes('Type a value') && !rows[0][3].includes('Delete'), rows[0]);
  // F-PAGE-5: the log in the order given (newest first), a bad key without its text.
  const log = page.bodies['#log tbody'].children.map((r) => r.children.map((c) => c.textContent));
  assert.deepStrictEqual(log.map((r) => r.slice(1)), [
    ['local/a', 'jev.key', 'read'],
    ['local/a', '(bad key)', 'refused: bad key'],
  ]);
  assert.strictEqual(page.ids['no-keys'].hidden, true);
  assert.strictEqual(page.ids['no-log'].hidden, true);
  // The page calls only manage, none of which returns a value (TECHNICAL 4).
  assert.ok(page.calls.every((c) => c.fn.startsWith('manage.')), page.calls);
}

// F-SECRET-1 (vault#9): the page shows only its own texts for a failed call, so a host error that
// echoed the call's args cannot put a value on the page.
async function unknownErrShowsGenericText() {
  const page = load({ 'manage.list': { ok: [] }, 'manage.log': { ok: [] }, 'manage.set': { err: 'host said ' + SECRET } });
  await settle();
  page.ids.key.value = 'jev.key';
  page.ids.value.value = SECRET;
  page.ids.add.fire('submit');
  await settle();
  assert.strictEqual(page.ids.error.textContent, GENERIC);
  assert.strictEqual(page.ids.value.value, SECRET);
  assert.ok(!page.text().includes(SECRET), page.text());
  assert.ok(!page.logged.join('\n').includes(SECRET), page.logged);
}

// F-SECRET-1 (vault#12 P1.2): an err naming a property every object has is not a known case; the
// page's hasOwnProperty guard shows the generic text, not what the lookup would find.
async function inheritedNameShowsGenericText() {
  for (const err of ['constructor', 'toString', '__proto__']) {
    const page = load({ 'manage.list': { ok: [] }, 'manage.log': { ok: [] }, 'manage.set': { err } });
    await settle();
    page.ids.key.value = 'jev.key';
    page.ids.value.value = SECRET;
    page.ids.add.fire('submit');
    await settle();
    assert.strictEqual(page.ids.error.textContent, GENERIC, err);
    assert.strictEqual(page.ids.value.value, SECRET, err);
    assert.ok(!page.text().includes(SECRET), page.text());
    assert.ok(!page.logged.join('\n').includes(SECRET), page.logged);
  }
}

// vault#14 P1.1: a source or outcome that is an inherited name is drawn as itself (R1.2), never as
// the page's own internals.
async function inheritedLabelDrawsItself() {
  const page = load({
    'manage.list': { ok: [{ ...LIST[0], source: 'constructor' }] },
    'manage.log': { ok: [{ ...LOG[0], outcome: '__proto__' }] },
  });
  await settle();
  assert.strictEqual(page.bodies['#keys tbody'].children[0].children[1].textContent, 'constructor');
  assert.strictEqual(page.bodies['#log tbody'].children[0].children[3].textContent, '__proto__');
}

async function rejectedCallShowsGenericText() {
  const page = load({
    'manage.list': { ok: [] }, 'manage.log': { ok: [] },
    'manage.set': (args) => { throw new Error('call failed: ' + JSON.stringify(args)); },
  });
  await settle();
  page.ids.key.value = 'jev.key';
  page.ids.value.value = SECRET;
  page.ids.add.fire('submit');
  await settle();
  // F-SECRET-1: a transport error's message, here holding the args, never reaches the page.
  assert.strictEqual(page.ids.error.textContent, GENERIC);
  assert.ok(!page.text().includes(SECRET), page.text());
  assert.ok(!page.logged.join('\n').includes(SECRET), page.logged);
}

async function failedReadShowsGenericText() {
  for (const fn of ['manage.list', 'manage.log']) {
    const replies = { 'manage.list': { ok: [] }, 'manage.log': { ok: [] } };
    replies[fn] = () => { throw new Error('read failed near ' + SECRET); };
    const page = load(replies);
    await settle();
    // F-SECRET-1: a failed list or log shows the generic text, not the error's.
    assert.strictEqual(page.ids.error.textContent, GENERIC, fn);
    assert.ok(!page.text().includes(SECRET), page.text());
    assert.ok(!page.logged.join('\n').includes(SECRET), page.logged);
  }
}

async function emptyRepliesShowNotes() {
  const page = load({ 'manage.list': { ok: [] }, 'manage.log': { ok: [] } });
  await settle();
  // F-PAGE-1, F-PAGE-5 (vault#9 P1.2): no keys and no reads say so.
  assert.strictEqual(page.ids['no-keys'].hidden, false);
  assert.strictEqual(page.ids['no-log'].hidden, false);
}

async function replaceClearsValue() {
  const page = load({ 'manage.list': { ok: LIST }, 'manage.log': { ok: [] } });
  await settle();
  page.ids.key.value = 'other.key';
  page.ids.value.value = SECRET;
  const row = page.bodies['#keys tbody'].children[1];
  const replace = row.children[3].children.find((b) => b.textContent === 'Replace');
  replace.fire('click');
  // F-PAGE-4, F-SECRET-1 (vault#9 P1.3): Replace names the key and empties the value field.
  assert.strictEqual(page.ids.key.value, 'jev.key');
  assert.strictEqual(page.ids.value.value, '');
}

function valueFieldNotSaved() {
  const html = fs.readFileSync(path.join(__dirname, '..', 'ui', 'index.html'), 'utf8');
  const field = html.match(/<input id="value"[^>]*>/);
  // F-SECRET-1 (vault#9 P1.6): browsers are asked not to offer to save the value.
  assert.ok(field && /type="password"/.test(field[0]) && /autocomplete="new-password"/.test(field[0]), field);
}

(async () => {
  for (const test of [refusedKeyKeepsValue, refusedValueKeepsValue, draws, unknownErrShowsGenericText,
    inheritedNameShowsGenericText, inheritedLabelDrawsItself, rejectedCallShowsGenericText,
    failedReadShowsGenericText, emptyRepliesShowNotes, replaceClearsValue, valueFieldNotSaved]) {
    await test();
  }
  console.log('page: refused save keeps the value, ok clears it, list and log drawn, only known error texts: passed');
})().catch((error) => { console.error(error); process.exit(1); });
