#!/usr/bin/env bash
# CI steps (D-011). Runs inside the dev container with the repo at /w.
# Invoked by scripts/ci.sh via scripts/dev.sh; do not run on the host.
set -euo pipefail
cd /w

target="${CARGO_TARGET_DIR:-/w/target/linux}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"

step() {
  echo
  echo "==> $*"
}

step "[0] gen_mods check"
python3 -I tools/gen-mods/gen_mods.py --check

step "[a] cargo fmt --all --check"
cargo fmt --all --check

step "[b] cargo build --workspace --all-targets"
cargo build --workspace --all-targets

step "[c] cargo clippy --workspace --all-targets -- -D warnings"
cargo clippy --workspace --all-targets -- -D warnings

step "[d] cargo test --workspace"
cargo test --workspace

step "[e] line-check (D-005, D-015)"
line_check="$target/debug/line-check"
cargo build -p line-check

# Translated files: any .rs under crates/ or tools/ with an '//@ upstream:' marker,
# excluding the checker's own samples and any target/ directory.
mapfile -t translated < <(
  find crates tools \( -path tools/line-check/samples -o -name target \) -prune -o -name '*.rs' -print \
    | sort \
    | while IFS= read -r f; do
        if grep -qE '^[[:space:]]*//@ upstream:' "$f"; then
          echo "$f"
        fi
      done
)

if [ "${#translated[@]}" -eq 0 ]; then
  echo "line-check: no translated files yet"
else
  echo "line-check: ${#translated[@]} translated file(s)"
  "$line_check" --upstream upstream "${translated[@]}"
fi

# Self-test: the checker must accept a faithful copy and reject an altered one.
"$line_check" --upstream upstream tools/line-check/samples/good.rs
echo "line-check self-test: good.rs passes"

rc=0
"$line_check" --upstream upstream tools/line-check/samples/altered.rs || rc=$?
if [ "$rc" -ne 1 ]; then
  echo "line-check self-test: altered.rs expected exit 1, got $rc" >&2
  exit 1
fi
echo "line-check self-test: altered.rs fails with exit 1 (expected)"

step "[f] count-unsafe (RULEBOOK §7: every unsafe has a SAFETY note; MISSING lines fail)"
rc=0
unsafe_report="$(scripts/count-unsafe.sh /w 2>&1)" || rc=$?
printf '%s\n' "$unsafe_report"
if [ "$rc" -ne 0 ] || grep -q '^MISSING' <<<"$unsafe_report"; then
  echo "count-unsafe: MISSING SAFETY note(s) (exit $rc)" >&2
  exit 1
fi

step "[g] devcheck (DEVIATIONS.md rows vs. tags and upstream locators; any finding fails)"
rc=0
python3 -I tools/devcheck/devcheck.py /w || rc=$?
if [ "$rc" -ne 0 ]; then
  echo "devcheck: findings (exit $rc)" >&2
  exit 1
fi

step "[h] cargo deny check advisories (offline; RustSec snapshot in tools/advisory-db, UNS-00/PD-2)"
# cargo-deny reads the advisory DB as a git clone. The snapshot has no .git (it lives in the repo), so
# step [h] builds a throwaway clone in a temp dir from tools/advisory-db (commit = the snapshot, origin =
# itself, so nothing goes to the network) and runs cargo-deny with that path as db-path.
gate="$(mktemp -d)"
advdb="$gate/advisory-db-3157b0e258782691"
cp -a tools/advisory-db "$advdb"
git -C "$advdb" init -q -b main
git -C "$advdb" add -A
git -C "$advdb" -c user.name=ci -c user.email=ci@localhost commit -qm "vendored RustSec snapshot (tools/advisory-db/SNAPSHOT)"
git -C "$advdb" remote add origin "$advdb"
git -C "$advdb" fetch -q origin main
sed "s#^db-path = .*#db-path = \"$gate\"#" deny.toml > "$gate/deny.toml"
rc=0
cargo deny --config "$gate/deny.toml" check advisories || rc=$?
if [ "$rc" -ne 0 ]; then
  echo "cargo-deny: advisories found or config error (exit $rc)" >&2
  exit 1
fi

echo
echo "CI PASSED"
