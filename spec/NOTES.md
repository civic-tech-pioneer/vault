# Notes

A record: why the vault is shaped as it is. Never cite it as a rule; the rules are in VISION,
FUNCTIONAL and TECHNICAL.

## The vision as first written (draft of 2026-12-07)

The vision before it moved onto the project template (2026-12-14), kept whole for its reasons and
the human's words. Its decisions now live in FUNCTIONAL (keys, scopes, the page, the read log) and
TECHNICAL (section 2 the interface, section 7 the decisions).


Why this mod exists, what it owns and the order of work. With `FUNCTIONAL.md` (what) and
`TECHNICAL.md` (how) it is this mod's spec chain, in that order of truth. Status: incubating
(draft of 2026-12-07; no repository yet). Paths such as `spec/…` are watane's.

### Why

Some mods need the participant's secrets: an API key, a token. watane keeps no secret for mods
(F-VAULT-1): "The general design principle is to have the minimal host surface, and have mods do
most of the work so that it becomes easy to plug and play on the same thin app shell" (the human,
2026-12-02). So a mod keeps them: the vault. It holds the participant's secrets in its own state
and from the host's environment, and gives one to a mod the participant granted, for the keys
that mod asked for at install.

Most mods never call the vault. They send through a gateway (`../gateway`), which reads the key
and adds it to the request: "The ideology then becomes that _very_ few apps should have access
to the vault, and that most have enough by using the gateway" (the human, 2026-12-02). Reading
a key is still allowed where it is the best route: "Absolutes are only rarely practical/useful"
(2026-12-02).

The human first asked for it on 2026-12-01: "I think that we need an environment variable mod or
some kind of secure configuration mod. [...] So then we can inject environment variables as a
particular key, And grant certain mods the privilege of querying that. Maybe this vault can be
called 'vault'."

### Who

- **The participant**, who types a key once on the vault page or exports it in the environment,
  sees which mods may read which key, and sees who read what.
- **A gateway**, the vault's main caller: it reads the keys its routes name.
- **The rare mod** that must read a key itself, under a grant the participant sees.

### Decisions (co-design with the human, 2026-12-07)

- **Stored plain first.** Typed values live in the vault's own watane state, which the host
  does not read and which another program of the same user can read (spec TECHNICAL 6, not
  protected). The human chose encryption with a passphrase. Each call gets a fresh instance
  (host 6.5), so the vault cannot hold an unlocked key between calls. The human then chose:
  "Host capability to hook into encrypted/secure storage capabilities of the OS. But we can
  start with plain first." The OS-storage capability is later and watane's: it needs its own
  design, because F-VAULT-1 says the host keeps no secret for mods.
- **Keys and sources** (chosen as recommended). A key is a dotted lower-case name (`jev.key`).
  A value is typed on the page, or comes from the environment through the grant
  `Env { prefix = "WATANE_VAULT_" }` (F-VAULT-5): `WATANE_VAULT_JEV_KEY` gives `jev.key`, read at
  each use. A typed value wins over the environment. A value `${WATANE_VAULT_X}` is allowed but
  names only `WATANE_VAULT_*` variables. To reuse another variable, the participant exports
  `WATANE_VAULT_JEV_KEY=$JEV_KEY`. An app started from the Finder does not see shell-profile
  variables (spec TECHNICAL 9).
- **Who reads which key** (chosen as recommended): the caller's request scope for the vault
  (F-VAULT-4) lists key names or prefixes (`jev.key`, `github.*`), shown at install with the
  call grant. The vault returns only those keys. A caller with no approved scope gets none. A
  gateway asks for `*`, because its routes decide which keys it needs, so its install says "all
  keys".
- **The page** (chosen as recommended): every key with its source (typed, environment, missing),
  and add, replace and delete for typed values. A value is never shown again once typed. A read
  log (which mod read which key, and when, for the last 30 days), and for each key the callers
  whose approved scope covers it.
- **The interface** (chosen as sketched): a public WIT package of its own, so that other vaults
  can serve it and the participant picks the provider (F-BUILD-3):

  ```wit
  package secrets:vault@0.1.0;

  interface read {
    enum error { not-found, not-in-scope, bad-key }
    /// the value of one key in the caller's approved scope
    get: func(key: string) -> result<string, error>;
    /// keys that exist and that the caller's scope covers
    keys: func() -> list<string>;
  }
  ```

  Managing (set, delete, list, log) is a separate interface that only the vault's own page may
  call (`caller.who` is `page`), not public.

### Owns

- The participant's secrets as a mod: typed values in its own state, environment values under
  its prefix, and who may read which key.
- The public `secrets:vault` interface, its contract tests, and a scripted fake that consumers'
  previews use. A preview never gets real values or the host's environment (F-MAKE-4).

### Never

- Never a host change of its own: the host surface it needs is watane's (F-VAULT-4, F-VAULT-5).
- Never a value to a caller whose approved scope does not name its key.
- Never a value shown back on the page, in a log or in an error.
- Never a network grant: the vault sends nothing anywhere.

### Provides and consumes

- Provides `secrets:vault` `read` (collective-stack contract C11, proposed).
- Consumes from watane: `Env { prefix }` (F-VAULT-5), the request scope that a provider reads for
  its caller (F-VAULT-4), private state, `caller`, a page.

### Order of work

0. watane's host surface first (F-VAULT-4, F-VAULT-5; spec TECHNICAL 9).
1. **The contract and the page.** `secrets:vault` with its contract tests and scripted fake; the
   mod with typed values, the env source, the scope check, the page and the read log.
2. Then the gateway (`../gateway`), the vault's first real caller.
3. Later: OS secure storage through a host capability (the human, 2026-12-07), once watane
   designs it.
