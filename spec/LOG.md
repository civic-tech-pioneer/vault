# Log of spec changes

A record, newest first: never cite it as a rule.

## 2026-12-15: vision proposals approved

Merlijn, asked to approve the vision wording of the open spec rollout PRs: "merge all of them"

- proposed for VISION: the rewrite of 2026-12-14 (answer: yes, 2026-12-15)

## 2026-12-14: vision proposals after the fresh-reviewer template check

Three rounds of a fresh reviewer (given only the template and the visions) found sentences that
said how, goals written as features, and part or technology names; each was reworded, still as a
proposal for the human. Left for the human: a "why now" sentence in Why, and Trade-offs (a should).
Non-goal lines that were the human's own wording in the former vision keep it.

## 2026-12-14: vision on the project template (proposed, awaiting the human)

The vision rewritten from the project VISION template of the spec skills (plugin 0.1.35). The
former text, with the human's words and dates, is kept whole in `NOTES.md`. Its decisions were
already rules in FUNCTIONAL and TECHNICAL; "Stored plain first" gains a row in TECHNICAL 7 with its
reason. Each new or reworded sentence is a proposal for the human, listed in the rollout PR:

- proposed for VISION: the statement (new, from "Owns")
- proposed for VISION: Why, without the quotes, dates and requirement ids
- proposed for VISION: goals V1 to V4 (new ids, from "Who", "Owns" and the decisions)
- proposed for VISION: non-goals VB1 to VB4 (the former "Never" lines; VB1 names "the host"
  in place of watane and its requirement ids)
- proposed for VISION: the trade-off V1 beats V2 (from "Absolutes are only rarely practical")
- proposed for VISION: Priorities (the former "Order of work" without the done step 0)
- proposed for VISION: Success (new)
- proposed for VISION: Later, OS secure storage (the former step 3)
- FUNCTIONAL areas now serve V1 to V4 and VB2 to VB4 in place of quoted vision sections

## 2026-12-14: split check

- split check: none (coupling: the one candidate, the scripted fake, shares the key form, the scope
  rule and the read interface with the vault byte for byte, so more crosses the line than stays on
  the fake's side; complexity: the whole mod, 35 requirements and nine TECHNICAL sections, is read
  whole by any slice)

## 2026-12-14: adopted by spec-adopt

Adopted by spec-adopt (plugin 0.1.35), in the spec rollout PR: `[spec]` in `factory/config.toml`
(levels, and `records` for slice ids, review rounds and this repository's issue numbers), this
log. The vision had no goal ids: the goals V1 to V4 and the non-goals VB1 to VB4 are proposed with
the vision on its template, and the FUNCTIONAL areas cite them in the same commit.
