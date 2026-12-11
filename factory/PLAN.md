# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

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
