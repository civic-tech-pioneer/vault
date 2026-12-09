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
      return Promise.resolve(typeof reply === 'function' ? reply(args) : reply);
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

(async () => {
  for (const test of [refusedKeyKeepsValue, refusedValueKeepsValue, draws]) {
    await test();
  }
  console.log('page: refused save keeps the value, ok clears it, list and log drawn: passed');
})().catch((error) => { console.error(error); process.exit(1); });
