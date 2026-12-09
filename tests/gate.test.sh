#!/bin/sh
# check.sh prints spec-lint's findings when spec-lint fails (vault#5 P2.2): a copy of the gate with
# a stub spec-lint that reports one finding and exits 1 must show the finding and stop non-zero,
# before the next step (a marker script in the copy's tests/; vault#9 P1.1).
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir -p "$dir/.claude/factory" "$dir/tests"
printf 'echo "gate-went-on-4c2e"\n' > "$dir/tests/gate.test.sh"
cp "$root/check.sh" "$dir/check.sh"
printf '#!/bin/sh\nexit 0\n' > "$dir/.claude/factory/check-docs.sh"
printf '#!/bin/sh\necho "E M1 spec/FUNCTIONAL.md:1 stub-finding-4c2e"\necho "SPEC-LINT FAIL (1 error)"\nexit 1\n' \
  > "$dir/.claude/factory/spec-lint.sh"
chmod +x "$dir/.claude/factory/"*.sh
if out=$(sh "$dir/check.sh" 2>&1); then
  echo "gate: check.sh passed a failing spec-lint"; exit 1
fi
case $out in
  *gate-went-on-4c2e*) echo "gate: check.sh went on past a failing spec-lint"; exit 1 ;;
  *stub-finding-4c2e*) echo "gate: a failing spec-lint's findings are printed: passed" ;;
  *) echo "gate: check.sh hid spec-lint's findings; it printed:"; printf '%s\n' "$out"; exit 1 ;;
esac
