#!/usr/bin/env bash
# Run inside the dev container, after `scripts/asan.sh test tests::bug106_regress` has built the ASan test binaries:
#   scripts/dev.sh bash docs/audit/batches/A106/j1r-asan-each.sh
# Runs every test of tests::bug106_regress one by one (exact names) with the prebuilt ASan lib-test executable and the asan.sh
# environment, each under timeout 300; prints the test line, ASan error line and rc. (asan.sh groups run a whole module in one
# process, where one ASan abort hides the other tests.)
set -u
cd /w
out=/w/target/linux-asan/asan-out
read -r dir exe < "$out/exes/1.tsv"
export ASAN_OPTIONS="detect_leaks=1:detect_stack_use_after_return=1:strict_string_checks=1:symbolize=1"
export LSAN_OPTIONS="report_objects=1:max_leaks=50"
export ASAN_SYMBOLIZER_PATH=/usr/local/bin/llvm-symbolizer
export TR_TEST_DEADLINE_SCALE=5
for t in add_runs_on_session_thread refused_post_returns_null_at_once dropped_unrun_returns_null caller_holding_the_lock_runs_inline port_walk_vs_offthread_add dht_walk_vs_offthread_add lpd_walk_vs_offthread_add; do
  echo "## $t"
  res=$(cd "$dir" && CARGO_MANIFEST_DIR="$dir" timeout 300 "$exe" --exact "tests::bug106_regress::SessionTest_bug106_$t" 2>&1); rc=$?
  echo "$res" | grep -E "^test |test result|panicked|ERROR: AddressSanitizer|ERROR: LeakSanitizer|SUMMARY" | cut -c1-220
  echo "## rc $rc"
done
