#!/usr/bin/env bash
# Run inside the dev container: scripts/dev.sh bash docs/audit/batches/A106/j1r-each.sh
# Runs T1, T4, T5 of tests::bug106_regress one by one (exact names), each under timeout 200; prints the result, panic lines and rc.
set -u
cargo test -p libtransmission --lib --no-run >/dev/null 2>&1 || { echo "build failed"; exit 2; }
for t in add_runs_on_session_thread refused_post_returns_null_at_once dropped_unrun_returns_null; do
  echo "## $t"
  out=$(timeout 200 cargo test -p libtransmission --lib -- "tests::bug106_regress::SessionTest_bug106_$t" --exact 2>&1); rc=$?
  echo "$out" | grep -E "^test |test result|panicked|^  left|^ right|assertion|Assertion"
  echo "## rc $rc"
done
