# vault: where things are, for agents

An incubating watane mod: the participant's secrets, read by granted mods for the keys their scope names. Part of the watane-mods collection
(`../projects.toml`); its sibling is `../gateway`.

| You need | Read |
|---|---|
| Why, goals, non-goals, priorities | `spec/VISION.md` |
| What it does | `spec/FUNCTIONAL.md` |
| How: the interface, formats, security | `spec/TECHNICAL.md` |
| What is built, what is next | `factory/PLAN.md` |
| How the build process works | `.claude/factory/README.md` |
| watane's own rules | `spec/` in the watane checkout (`../../watane`) |

The chain decides: `spec/VISION.md`, then `FUNCTIONAL.md`, then `TECHNICAL.md`, then code.
`spec/LOG.md` (spec changes) and `spec/NOTES.md` (why, and the human's words) are records: read
them for why, never cite them as a rule.

## Two mods, one package

The repository root is the vault; `fake/` is "Vault (scripted)", the scripted fake that consumers
build against. Both are `mods:vault@0.2.0` and share `logic/src/rules.rs`, `wit/read.wit` and
`tests/read.json` byte for byte (`spec/TECHNICAL.md` 2): edit the root's copy, then copy it into
`fake/`. `tests/fixtures/` holds three consumers (scope `jev.key`, none, and a manage caller) for the live test and
the demo.

## Tests

`./check.sh` is the gate (about 25 s warm, 90 s cold): docs, spec-lint, `tests/gate.test.sh` (the
gate stops on a failing spec-lint), the shared copies, `cargo fmt` and `clippy` of each crate,
`watane-dev test` of the vault, the fake and all three fixtures, the page test (`node`), then
`tests/live.py`, the J1 journey in a real preview on both mods. It needs `watane-dev` and `watane`
of the version CI pins (`.github/workflows/factory-ci.yml`); a cloud session installs them at start
(`.claude/factory/cloud-setup.sh`). A contract step runs as the page, so a scoped read is proven in
unit tests and in `tests/live.py`.
