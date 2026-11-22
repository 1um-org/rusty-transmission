#!/usr/bin/env bash
# C108-M3 item 4 re-run: MakemetaTest_singleFile alone (the pair run ended "other (rc=101)" with no Miri error).
# In-container; started by: C108_M3_SCRIPT=/w/scripts/c108-m3-single.sh MIRI_TIMEOUT=3600 scripts/c108-m3-miri.sh
cd /w
out=/w/ci-logs/C108-M3-single; mkdir -p "$out"
echo "start $(date -u +%FT%TZ) $(uptime)" | tee -a "$out/load.txt"
MIRI_JOBS=1 MIRI_TIMEOUT=3600 MIRI_ONLY='^tests::makemeta_test::MakemetaTest_singleFile$' bash /w/scripts/miri.sh makemeta_test >"$out/console" 2>&1
rc=$?; echo "end $(date -u +%FT%TZ) $(uptime) rc=$rc" | tee -a "$out/load.txt"
cp /w/target/linux-nightly/miri-out/tests__makemeta_test__MakemetaTest_singleFile.txt "$out/test.txt"
