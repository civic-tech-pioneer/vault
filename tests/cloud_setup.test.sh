#!/bin/sh
# F1.1 (S469 r1): the cloud hook readies wasip3 even when watane-dev is already pinned.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"
cat > "$tmp/bin/rustup" <<'EOF'
#!/bin/sh
case "$*" in
  'update stable') touch "$SETUP_UPDATED" ;;
  'target add wasm32-wasip3 --toolchain stable')
    [ -f "$SETUP_UPDATED" ] || exit 1
    touch "$SETUP_READY" ;;
  'target add wasm32-wasip2'|'target add wasm32-wasip2 --toolchain stable') ;;
  *) exit 1 ;;
esac
EOF
cat > "$tmp/bin/watane-dev" <<'EOF'
#!/bin/sh
echo "watane-dev $SETUP_VERSION"
EOF
chmod +x "$tmp/bin/rustup" "$tmp/bin/watane-dev"
version=$(sed -n 's/^ *WATANE_VERSION: *\([0-9A-Za-z.-]*\).*/\1/p' "$root/.github/workflows/factory-ci.yml" | head -1)
SETUP_VERSION="$version" SETUP_UPDATED="$tmp/updated" SETUP_READY="$tmp/ready" \
  CLAUDE_CODE_REMOTE=true CLAUDE_PROJECT_DIR="$root" PATH="$tmp/bin:$PATH" \
  sh "$root/.claude/factory/cloud-setup.sh"
[ -f "$tmp/ready" ] || { echo 'cloud setup did not ready wasm32-wasip3' >&2; exit 1; }
echo 'cloud setup: wasm32-wasip3 ready: passed'
