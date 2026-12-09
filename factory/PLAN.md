# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S440 vault: upkeep: the page shows only known error texts (#9)
Sketched 2026-12-09 ~05:10 UTC by Deputy Rock. Upkeep lane (guard first, then polish). Builder Claude, reviewer Claude. The PR says `Fixes #9`.
1. Guard: the page shows only the known texts for `manage` errors and a generic text for anything else, so no host error can put a typed value on the page (F-SECRET-1); a test feeds an error that echoes a value and finds the value nowhere on the page.
2. The r1 polish of vault#9, each pinned by a test where it is a behaviour; R1.2 recorded under TECHNICAL 4.
- Touches: `ui/`, `tests/`, `spec/TECHNICAL.md` 4.
- Constraints: no interface change (`wit/` untouched); watane `v0.1.5-rc.3`.
- Size: upkeep, exempt from the size rule.


## Done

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
