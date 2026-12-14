# Vault: technical specification

How the vault realises `FUNCTIONAL.md`, on watane's host surface (`spec/` of the watane checkout:
TECHNICAL 3, 4 and 9; host 6.15; pkg 4.2). Code cites the sections here as `(TECHNICAL n)`.

## 1. Constraints

Realises: – (watane's mod model and the vision's Never list)

- A watane mod: a Rust logic part built to `wasm32-wasip3`, a page in `ui/`, a WIT world between
  them; `watane-dev` checks, builds and tests it. Each call runs in a fresh instance (host 6.5), so
  nothing survives a call except the mod's private state.
- Crates: `wit-bindgen` and `serde_json`, as watane's template allows, and `serde` (derive) for
  the vault's state documents, which watane's allowlist has. No other dependency.
- Grants, from the world (watane TECHNICAL 3): private storage, `Env { prefix = "WATANE_VAULT_" }`,
  and `caller` (no grant). No `[http]`, no network, no `manage` of the host.
- The host surface is `watane:host@0.2.0` (including `env` and
  `caller.request-scope`); CI pins the watane version in `.github/workflows/factory-ci.yml`.
  Host state, caller and environment calls return WIT results; a host refusal fails the call.
  The vault returns from each async export only after its state writes, so the host commits them
  at return. It does not use a background task or `state.commit`.

## 2. Parts and the interface

Realises: F-READ-*, F-SECRET-3, F-FAKE-*

| Part | Folder | Reason to exist | Depends on |
|---|---|---|---|
| the vault | `.` (`mod.toml`, `wit/`, `logic/`, `ui/`, `tests/*.json`) | keeps the participant's keys and serves `read` | watane host |
| the scripted fake | `fake/` | serves `read` from fixture values a maker sets, for previews and consumers' tests | watane host |
| the shared rules | `logic/src/rules.rs`, a byte-identical copy in `fake/logic/src/rules.rs` | one key form, scope rule and environment mapping for both mods | none |
| fixture consumers | `tests/fixtures/consumer-scoped/` (scope `jev.key`), `tests/fixtures/consumer-none/` (no scope), `tests/fixtures/consumer-manage/` (granted manage call) | real callers for the live test and the demo; the manage fixture proves the page-only gate | the vault or the fake |
| the live test | `tests/live.py` | the journey through a real preview, on both mods | `watane-dev`, `watane` |

Both mods are package `mods:vault@0.2.0` and share `wit/read.wit` byte for byte. The vault adds
`wit/manage.wit`; the fake adds `fake/wit/script.wit`. `./check.sh` compares the copies.

The public interface (collective-stack C11), `wit/read.wit`:

```wit
package mods:vault@0.2.0;

interface read {
  enum error { not-found, not-in-scope, bad-key }
  get: async func(key: string) -> result<string, error>;
  keys: async func() -> list<string>;
}
```

watane accepts only the namespace `mods` for a mod's package (watane pkg 4.1, rule `wit`), so the
interface that collective-stack C11 names `secrets:vault@0.1.0` is served under `mods:vault`, with
C11's functions, types and errors (FUNCTIONAL O-1). A consumer imports `mods:vault/read@0.2.0` and
states its scope in `mod.toml` as `[request_scopes] "mods:vault/read" = "<patterns>"`.
Both functions are async, as watane pkg 4.7 (D006) requires for a 0.2.0 caller; watane pkg 3
treats `0.1.x` as compatible only within minor `0.1`, so the interface package is `0.2.0`. The
scope declaration key omits the version. A consumer that imports `read@0.1.0`
sees `not_granted: ... may not call mods:vault/read@0.1.0: not granted or no provider is linked`.
In a consumer's WIT world, include the no-grant `watane:host/caller@0.2.0` import when
copying the vault's provider WIT: rc.5 otherwise fails to resolve its transitive host import
with `package 'watane:host@0.2.0' not found`.

The managing interface, `wit/manage.wit` (the vault only; never public):

```wit
interface manage {
  enum source { typed, environment, missing }
  record key-info {
    key: string, source: source, typed: bool, environment: bool,
    reference: option<string>, callers: list<string>,
  }
  enum outcome { read, not-found, not-in-scope, bad-key }
  record read-entry { at-ms: u64, caller: string, key: option<string>, outcome: outcome }
  enum manage-error { bad-key, bad-value, not-typed, not-page }
  set: async func(key: string, value: string) -> result<_, manage-error>;
  delete: async func(key: string) -> result<_, manage-error>;
  %list: async func() -> result<list<key-info>, manage-error>;
  log: async func() -> result<list<read-entry>, manage-error>;
}
```

The host keys the state documents of section 3 by mod identity, not interface version (watane
host 7), so an installed vault keeps its `typed`, `callers` and `log` documents, and the fake its
`script`, across interface versions.

`typed`: a typed value exists (the page offers delete). `environment`: a variable for the key
exists (`hides environment` is `typed` and `environment`). `reference`: the variable a reference
names, a name and never a value.

The fake's `fake/wit/script.wit`: `put(key, value) -> result<string, script-error>`,
`remove(key) -> result<string, script-error>` (each `ok` a short confirmation, never the value:
`set jev.key`; `removed jev.key`, or `not set jev.key` when it had no fixture value),
`keys() -> result<list<string>, script-error>`, with `script-error` `bad-key`, `bad-value`,
`not-allowed`; only a page or an agent may call it (`caller.who` is `page` or starts
with `agent:`). `page` includes watane's contract harness, whose steps run as the page (watane dev
9): `fake/tests/script.json` scripts the fake that way.

## 3. Formats

Realises: F-KEY-1, F-KEY-4, F-KEY-6, F-KEY-7, F-SCOPE-1, F-LOG-1 to 3

All in `rules.rs` (shared) unless named.

- **Key**: `[a-z0-9]+(\.[a-z0-9]+)*`, 1 to 128 bytes.
- **Environment name of a key**: `WATANE_VAULT_` + the key in upper case with `.` as `_`. The
  inverse: strip the prefix; the rest must match `[A-Z0-9]+(_[A-Z0-9]+)*`; lower-case it and read
  `_` as `.`. Other names give no key. The map is one to one.
- **Value**: 1 to 16384 bytes of UTF-8. A value that starts with `${` and is not exactly `${<environment name of a valid key>}` is `bad-value`; one that is, is a reference.
- **Scope**: split on space, tab, LF, CR and `,`; empty pieces dropped. A piece is `*`, a key, or a
  key followed by `.*`; anything else covers nothing. No scope (`none`) covers nothing.
- **State** of the vault (`watane:host/state`), each a JSON document:
  - `typed`: an object, key to typed value (references kept as written);
  - `callers`: an object, caller identity to `{"scope": <text or "">, "at": <unix ms>}`;
  - `log`: an array, oldest first, of `{"at": <unix ms>, "caller": <identity>, "key": <key or
    null>, "outcome": "read" | "not-found" | "not-in-scope" | "bad-key"}`; at each append, entries
    with `at` older than 30 days (2,592,000,000 ms) are dropped, then the oldest beyond 2000.
  A missing or unreadable document reads as empty.
- **State** of the fake: `script`, an object, key to fixture value.

## 4. Behaviour

Realises: F-KEY-2, F-KEY-3, F-KEY-5, F-KEY-8, F-READ-*, F-SCOPE-2, F-SECRET-1 to 3, F-PAGE-*, F-LOG-*, F-FAKE-1

**`read.get(key)`** (vault):
1. A key that breaks the form: `bad-key`.
2. Read `caller.who`, `caller.identity` and `caller.request-scope` for this call.
3. A scope that does not cover the key: `not-in-scope`.
4. The value: the typed value (a reference reads its variable through `env.get`), else
   `env.get(<environment name>)`; none: `not-found`.
5. After resolving the read, a `mod:` caller adds one log entry (step 1 too, with `key` null) and,
   for a valid key, records its current scope in `callers` (empty when none). Save the log first,
   then `callers`, so an environment refusal or failed log save cannot leave a caller without a
   corresponding log entry. The value is returned only in step 4's `ok`.

**`read.keys()`**: none for no scope; else each typed key whose value resolves and each key of
`env.names()` that has no typed value (a typed value hides it), covered by the scope, sorted,
unique. Not logged.

**`manage`**: every function first checks `caller.who` is `page`, else `not-page`, before any read
or write. `set` checks the key and the value, then writes `typed`. `delete` of a key with no typed
value is `not-typed`. `list` joins typed keys, environment keys and the whole-key patterns of the
recorded callers' scopes; `source` is `typed` when the typed value resolves, `environment` when only
a variable gives it, else `missing`; `callers` are the recorded identities whose scope covers the
key, sorted. `log` returns the entries newest first.

**The page** (`ui/`): a form (key, a password field for the value, which asks browsers not to
save it) calls `manage.set` and clears both fields once it succeeds; a refusal keeps them, the
value still in its password field, so the person corrects the key without typing the secret again,
and says why in words that hold no value. The page shows only its own texts for a failed call: the
known text of each `manage` error case, and one generic text for anything else (an unknown case, a
rejected call), never the error's own words, so a host error that echoed the call's args cannot
put a value on the page. A table from `manage.list` (key, source, a note when a typed
value hides an environment value, the reference's variable, callers, replace and delete); the read
log from `manage.log`. It re-reads on `changed`. No call returns a value, so the page cannot show
one. A save that succeeds clears both fields, edits made while it ran included; that loses typed
input and shows nothing (an accepted risk).

**Environment grant withdrawn**: a call to `watane:host/env` without the live grant fails the whole
call with watane's `not_granted` (watane TECHNICAL 4). `get` of a typed non-reference key does not
touch the environment and still answers; `keys`, `list` and an environment read fail with
`not_granted`. The vault does not wrap that refusal.

**The fake**: `get` and `keys` as above, with `script` in place of `typed` and no environment;
no log, no callers. `script.put` checks the key and value form (a reference is `bad-value`: the fake
has no environment).

## 5. Tests

Realises: F-FAKE-2

| Level | Where | What it proves |
|---|---|---|
| unit (Wasm) | `logic/src/*.rs`, `fake/logic/src/*.rs` | key form, environment mapping, scope rule, value form, log pruning, the list join |
| contract | `tests/read.json` = `fake/tests/read.json` (byte-identical), `tests/manage.json`, `fake/tests/script.json`, `tests/fixtures/consumer-manage/tests/probe.json` | the read interface from a caller with no scope, on both mods; the managing functions; the fake's script; the manage fixture's fake call |
| page | `tests/page.test.js` (node, a scripted `watane` and a small DOM) | the page's form (a refused save keeps the value, a saved one clears it, Replace empties it), only known error texts on the page, and what it draws from `manage.list` and `manage.log` |
| gate | `tests/gate.test.sh` (a copy of `check.sh` with stubs), `tests/cloud_setup.test.sh` | a failing spec-lint's findings are printed and the gate stops there; cloud setup readies the wasip3 target before accepting a pinned CLI |
| live preview | `tests/live.py` | the J1 journey on the vault and on the fake: scoped and unscoped fixture consumers, an environment fixture, the page's list and log, an agent and a granted mod refused `manage` |

A contract step runs as the page, and watane's harness has no caller-scope fake (watane dev 9), so
a scoped read is proven in unit tests and in the live preview, not in the contract files.
`./check.sh` is the gate: docs, spec-lint, `tests/gate.test.sh`, the copies, `cargo fmt` and
`clippy` of each crate, `watane-dev test` of each mod and fixture, `tests/page.test.js`, then
`tests/live.py`.

## 6. Security

Realises: F-READ-2, F-READ-4, F-READ-6, F-SCOPE-2, F-SECRET-*, F-KEY-8

Assets: the participant's typed values and environment values under `WATANE_VAULT_`.

| Boundary | Attacker | Holds by | Files |
|---|---|---|---|
| Scope check | a granted mod asking for a key outside its approved scope, or a page or agent asking for any key | each `get` and `keys` decides from `caller.request-scope` of that call (watane host 6.15), never from the recorded `callers`; bad-key before scope; not-in-scope whether the key exists or not | `logic/src/lib.rs`, `logic/src/rules.rs`, `fake/logic/src/lib.rs`, `fake/logic/src/rules.rs`, `wit/read.wit` |
| Managing is the page's | a mod granted a call to `manage`, or an agent through the vault's tools | every `manage` function checks `caller.who` is `page` first | `logic/src/lib.rs`, `wit/manage.wit` |
| No value shown | anyone reading the page, the log, an error or a list | no `manage` function returns a value; errors are enum cases; the page shows only its own error texts, never a host error's words; the log holds no value and no bad key text | `logic/src/lib.rs`, `logic/src/store.rs`, `wit/manage.wit`, `ui/` |
| The fake holds no real value | a consumer's preview | the fake has no environment grant and no source but its own script | `fake/` |

Not protected: typed values are plain in the vault's watane state, which another program of the
same user can read (watane TECHNICAL 6; the decision "typed values stored plain", section 7). A mod the participant
granted a scope reads those keys and may pass them on: watane and the vault trust a granted caller
(`watane F-VAULT-4`). The `callers` record is display only and a caller controls nothing in it but
its own entry. The read log records reads; it does not prove their absence: a granted caller can
flood it (F-LOG-3), and concurrent reads may drop an entry. The log is saved before `callers`,
so a storage trap between those writes can leave a logged `read` with no `callers` row;
the row is for display only and no value is exposed by this gap.

The page trusts `watane.call` to keep its contract: a promise of `{ok}` or `{err}` with an enum case,
and known sources and outcomes. A host that breaks it in these ways is not guarded against:
a call that throws synchronously goes uncaught, and the browser may log its
message; a source or outcome the page does not know is shown in the host's words; a
reply with neither `ok` nor `err` counts as success. An `err` the page does not know, or a
rejected call, is guarded: it still shows the generic text (the "No value shown" row).
Another unguarded way is a malformed `ok` value (for example, `manage.log` answering `ok: 12345`
or `callers` as a string). It can throw in the page's promise handler and log the page's own message.
The page also shows `key`, `caller`, `reference` and `callers` fields as given by the host. These
risks need a host that breaks its contract.

## 7. Decisions

Realises: – (the choices below, with their reasons)

| Rule in force | Reason | Cost to undo |
|---|---|---|
| package `mods:vault@0.2.0`, interface `read` | watane allows only `mods`; async ABI needs a minor version bump under pkg 3 | high: every consumer's import; the scope key stays the same |
| key segments `[a-z0-9]+`, no `_` or `-` | the environment mapping stays one to one | medium: stored keys and scopes |
| a bad-key read is logged without its key | a caller could pass a value as a key | low |
| callers learned at their calls | watane gives a provider no list of its callers' scopes | low, once watane does |
| state as three JSON documents | each call reads and writes whole documents; the sizes are small | low: a migration on read |
| typed values stored plain | the participant chose plain first; each call runs in a fresh instance, so the vault cannot hold a key unlocked by a passphrase between calls; OS secure storage needs a host capability watane has not designed | medium: a migration of `typed` |
| the fake shares `rules.rs` and `read.wit` byte for byte | consumers see the same errors on the fake as on the vault | low |

## 8. Not designed yet

- OS secure storage of typed values: later, a host capability (FUNCTIONAL, Later).

## 9. Open

- O-1 The interface namespace: FUNCTIONAL O-1.
