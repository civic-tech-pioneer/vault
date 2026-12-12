# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S469 vault: the vault on watane 0.2.0 (async-first V-R)
Sketched 2026-12-12 by Deputy Scissors. Main line: AF5 part V-R ([ledger](https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/async-first.md), watane-mods 3435dc4): "V-R: the version bump to 0.2.0, if collective-stack's P23 was released on 0.1.0". P23 was built on `watane:host@0.1.0` (S435), so the bump applies; it also unblocks gateway (ST7b), which builds on 0.2.0 only. Builder Codex, reviewer Claude.
1. The vault targets `watane:host@0.2.0` (`state`, `caller` with `request-scope`, `env`) and `watane-dev` checks, builds and tests it there; every journey of S435 still holds on the 0.2.0 host: typed and environment keys, a typed value wins, replace and delete, callers per key, the 30-day read log, no value ever in an error, log line or page (F-VAULT ids as in spec/FUNCTIONAL.md).
2. `read` (C11) is unchanged in meaning and callable by a 0.2.0 mod: its callable functions are async, as watane requires of a provider a 0.2.0 caller reaches (D006); a 0.2.0 fixture consumer with scope `jev.key` gets its value from `get` and only `jev.key` from `keys()`, one with no scope gets `not-in-scope`, a bad key `bad-key`. The interface version follows watane pkg's rule for this change (the foreman reads pkg TECHNICAL; the PR says which and why).
3. `manage` stays page-only (`not-page` for any other caller) and the page works as before on 0.2.0.
4. The scripted fake for consumers' previews moves with it and passes the vault-owned contract tests, so a 0.2.0 consumer (gateway) can preview against it.
- Touches: `mod.toml`, `wit/` (and `wit/deps/watane-host` re-copied at 0.2.0), `logic/`, `ui/` (only if the page's calls change), `fake/`, `tests/` (fixture consumers to 0.2.0), `spec/TECHNICAL.md` (sections 1, 2), `.github/workflows/factory-ci.yml` (pin watane `0.1.5-rc.5` or later with its `WATANE_SHA256`). Interfaces: provides `mods:vault/read` (C11) async, unchanged in meaning; `manage` page-only.
- Constraints: no new capability or grant; the state documents keep their format (a vault installed on 0.1.0 keeps its keys after the update, or the PR says why it cannot and what the person sees). The async-first hold: no host streams, `https-stream` or timers that poll. If the 0.2.0 host lacks something P22 gave on 0.1.0 (env prefix, request scope), stop and report it as `BLOCKED` with the evidence.
- Size: a migration of the whole mod; about 600 to 1,000 lines with tests.
- spec-check: not run; FUNCTIONAL unchanged.

## Done

- S458 (upkeep, S440 polish): done 2026-12-11 (vault#14, 1246c9ce). Fixes #12: the bad-value text and the own-property lookups are pinned, R1.1 to R1.3 recorded in TECHNICAL 6. Builder and reviewer Claude; r1 1/2, r2 0/2 approve; adversary HELD, user-sim ACCEPTED. Accepted: the ok-shape risk (R1 class), with P2.1 in vault#15. About 25 min in flight.

- S440 (upkeep, guard): done 2026-12-09 (vault#11). The page shows only known error texts (F-SECRET-1), Fixes #9. Builder and reviewer Claude; r1 0/3 approve. Accepted R1.1 to R1.3 (each needs a host that breaks its contract); polish in vault#12.

- S439 (upkeep, S435 polish): done 2026-12-09 (vault#8, c3f6db7e). Fixes #4 (a refused key keeps the typed value) and #5. Builder and reviewer Claude; r1 0/6 approve. Accepted R1.2 (a save clears edits made during it); R1.1 guard and polish in vault#9.

- S435 (ST7a, initiative part collective-stack / P23): done 2026-12-09 (vault#3, 6d79b566). The vault page, typed and environment keys, `mods:vault@0.1.0` `read` with scopes, callers and a 30-day read log, the scripted fake; spec chain written. Builder Claude, reviewer Claude (no codex_env); r1 2/12, r2 0/6 approve. Accepted: R1.1 (TECHNICAL 6 Not protected), R1.3, R2.1. Follow-ups vault#4, vault#5; watane#561 (R1.2).

## Deputy decisions

- 2026-12-09 S435 (Scissors): the interface package is `mods:vault@0.1.0`, not C11's `secrets:vault@0.1.0`: watane decides a mod's package is always `mods:<slug>` (watane pkg TECHNICAL 4.1, D-A2), so the ledger's name cannot be built. C11's interface is otherwise unchanged. Owed: the decomposer updates C11's wording (collective-stack); the vision's WIT block edit is proposed to the human. undo: none short of a watane namespace change.

## Human answers

## Waiting on the human

- Non-blocking: Mac probe of the install view on a real home (shows the requested scope `jev.key` at install; needs the native app), for S435.
- Proposed VISION edit: the WIT block names `secrets:vault`; watane requires `mods:<slug>` (D-A2), so it should read `mods:vault@0.1.0`.

## Friction

## Suite time
