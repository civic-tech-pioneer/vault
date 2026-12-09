# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S435 vault: Alice keeps her keys in one vault (ST7a, part P23)
Sketched 2026-12-09 ~01:30 UTC by Deputy Scissors. Main line, first slice of the project. Initiative part: collective-stack / P23 ([ledger](https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md), watane-mods f7c9b15). Story ST7a: "Alice keeps her keys in one vault: she types `jev.key` on the vault page or exports `WATANE_VAULT_JEV_KEY`, sees at each install which keys a mod asks for, and on the vault page which mod read which key". Demo: "the vault page on a real install: a typed key and an env key, a consumer installed with scope `jev.key` reads it, one with no scope is refused, the read log shows the read". Builds on P22 (watane, done: S431 #525, S432 #547; released in watane `v0.1.5-rc.3`). Builder Claude (this project has no `codex_env`), reviewer chosen at review (Codex when its environment reaches this repository, else Claude).
Contract C11 (this mod provides; the gateway (ST7b), any mod; in ST7a the vault's fixture consumer), verbatim: "`secrets:vault@0.1.0` `read`: `get(key)` returns the value of a key in the caller's approved scope; `keys()` lists existing keys the caller's scope covers; errors not-found, not-in-scope, bad-key; no value ever in an error"; tests: "vault-owned contract tests and a scripted fake".
Contract C13 (watane provides, this mod consumes), verbatim: "Need-level only, the watane deputy designs it: D22 and D23. The scope is the caller's data, opaque to watane; the prefix and key names are the vault's"; tests: "watane-owned: a granted prefix yields exactly its variables and none of the host's own; a provider reads the approved scope for its caller and an empty one for a caller with none approved". D22: "be granted the host's environment variables whose names start with `WATANE_VAULT_`, shown at install and withdrawable, never a variable the host itself uses". D23: "read, for each call, the request scope the participant approved for the calling mod (key names or prefixes such as `jev.key`, `github.*`), empty for a caller with none approved; the participant saw it at install with the call grant".
1. The spec chain exists: `design/VISION.md` moves unchanged to `spec/VISION.md` (an edit to it is only proposed, in the PR), and `spec/FUNCTIONAL.md` and `spec/TECHNICAL.md` are written from it, with requirement ids; spec-lint passes. Every later outcome cites the ids this one assigns.
2. Alice types `jev.key` on the vault page and exports `WATANE_VAULT_GH_TOKEN`; the page lists both keys with their source (typed, environment) and never shows a value again; a typed value wins over the environment; replace and delete work for typed values.
3. `secrets:vault@0.1.0` `read` as C11 says: a fixture consumer installed with scope `jev.key` gets its value from `get` and only `jev.key` from `keys()`; one installed with no scope gets `not-in-scope`; a bad key name gets `bad-key`; no error, log line or page ever holds a value. The vault-owned contract tests pass against the mod and against the scripted fake.
4. The page lists, for each key, the callers whose approved scope covers it, and a 30-day read log (caller and key, never a value).
5. The ST7a demo above runs in the user-sim's real watane (`v0.1.5-rc.3`), with the vault's own fixture consumers; a preview gets fixture variables and a fixture scope, never real values or the host's environment.
- Touches: the whole mod (first build): `mod.toml`, `wit/`, `logic/`, `ui/`, `tests/`, `spec/`, `design/` (the move), and the pinned `WATANE_VERSION` and `WATANE_SHA256` in `.github/workflows/factory-ci.yml` (to `0.1.5-rc.3`; the digest from that release's `SHA256SUMS`). Interfaces: provides `secrets:vault@0.1.0` `read` (C11, public: costly to undo, built exactly as the ledger and the vision's WIT say); consumes `Env { prefix = "WATANE_VAULT_" }` and the request scope (C13). Security boundary: the spec's TECHNICAL section 6, which this slice writes (the scope check, values never shown or logged); the adversary runs.
- Constraints: stored plain in the vault's own state (the human, 2026-12-07); OS secure storage is later and watane's. No network grant. Managing (set, delete, list, log) is a separate interface only the vault's own page may call (`caller.who` is `page`), never public. The async-first hold (initiative async-first, decisions): no host streams, `https-stream`, durable requests or polling timers. The bump to `0.2.0` is async-first's AF5 / V-R, not this slice.
- Size: the mod's first capability, end to end, well over 1,500 lines.
- spec-check: not run; the vision is the human's co-design draft (2026-12-07) and this slice writes FUNCTIONAL and TECHNICAL from it.

## Done

## Deputy decisions

- 2026-12-09 S435 (Scissors): the interface package is `mods:vault@0.1.0`, not C11's `secrets:vault@0.1.0`: watane decides a mod's package is always `mods:<slug>` (watane pkg TECHNICAL 4.1, D-A2), so the ledger's name cannot be built. C11's interface is otherwise unchanged. Owed: the decomposer updates C11's wording (collective-stack); the vision's WIT block edit is proposed to the human. undo: none short of a watane namespace change.

## Human answers

## Waiting on the human

## Friction

## Suite time
