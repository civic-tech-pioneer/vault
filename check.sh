#!/bin/sh
# The vault's gate (factory/config.toml `gate`; TECHNICAL 5): docs and spec, the shared copies,
# format and lints of each crate, `watane-dev test` of the vault, the fake and the fixtures, then
# the live journey in a real preview.
set -eu
cd "$(dirname "$0")"
.claude/factory/check-docs.sh
# A failing spec-lint shows its findings before the gate stops (vault#5 P2.2; tests/gate.test.sh).
if ! lint=$(.claude/factory/spec-lint.sh 2>&1); then
  printf '%s\n' "$lint"
  exit 1
fi
printf '%s\n' "$lint" | tail -1
sh tests/gate.test.sh
sh tests/cloud_setup.test.sh
# The fake shares these byte for byte (TECHNICAL 2).
cmp logic/src/rules.rs fake/logic/src/rules.rs
cmp wit/read.wit fake/wit/read.wit
cmp tests/read.json fake/tests/read.json  # F-FAKE-2: one contract file for both mods
# Each fixture consumer carries the vault's own WIT.
for fixture in tests/fixtures/consumer-scoped tests/fixtures/consumer-none tests/fixtures/consumer-manage; do
  for wit in read manage world; do
    cmp "wit/$wit.wit" "$fixture/wit/deps/vault/$wit.wit"
  done
done
for crate in logic fake/logic tests/fixtures/consumer-scoped/logic tests/fixtures/consumer-none/logic tests/fixtures/consumer-manage/logic; do
  cargo fmt --manifest-path "$crate/Cargo.toml" --check
  cargo clippy --quiet --manifest-path "$crate/Cargo.toml" --target wasm32-wasip3 --all-targets -- -D warnings
done
WATANE_HOME=$(mktemp -d); export WATANE_HOME  # never the real home
trap 'rm -rf "$WATANE_HOME"' EXIT
watane-dev doctor --json >/dev/null
for dir in . fake tests/fixtures/consumer-scoped tests/fixtures/consumer-none tests/fixtures/consumer-manage; do
  watane-dev test --json --dir "$dir" | python3 -c '
import json, sys
d = json.load(sys.stdin)
r = d["result"] or {}
grants = {".": ["storage", "env WATANE_VAULT_"], "fake": ["storage"]}.get(sys.argv[1])
# F-SECRET-4: no network grant; F-FAKE-3: the fake has no environment either.
if grants is not None and d["ok"] and sorted(r["check"]["grants"]) != sorted(grants):
    print(sys.argv[1], "grants", r["check"]["grants"], "expected", grants); sys.exit(1)
print(sys.argv[1], "ok" if d["ok"] else "FAILED", "unit", (r.get("unit") or {}).get("passed"),
      "contract", (r.get("contract") or {}).get("passed"), d["warnings"] or "")
if not d["ok"]:
    print(json.dumps(d["errors"], indent=1)); sys.exit(1)' "$dir"
done
node tests/page.test.js  # the page's form, list and log (TECHNICAL 5)
python3 tests/live.py
