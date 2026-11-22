#!/usr/bin/env bash
# C108-M3 item 4: the six C100-g timeouts, each alone under Miri (SB), two at a time, 3600 s per test.
# In-container; started by: C108_M3_SCRIPT=/w/scripts/c108-m3-item4.sh MIRI_TIMEOUT=3600 scripts/c108-m3-miri.sh
# Three batches (MIRI_JOBS=2): the two api_compat tests, then two makemeta pairs. uptime at the start and end of each batch.
cd /w
out=/w/ci-logs/C108-M3-item4; mkdir -p "$out"
batch() {  # $1 label, $2 regex
  echo "start $1 $(date -u +%FT%TZ) $(uptime)" | tee -a "$out/load.txt"
  MIRI_JOBS=2 MIRI_TIMEOUT=3600 MIRI_ONLY="$2" bash /w/scripts/miri.sh ${3} >"$out/$1.console" 2>&1
  rc=$?
  echo "end $1 $(date -u +%FT%TZ) $(uptime) rc=$rc" | tee -a "$out/load.txt"
  for t in $(ls /w/target/linux-nightly/miri-out | grep -E "$4"); do cp "/w/target/linux-nightly/miri-out/$t" "$out/$1__$t"; done
}
batch apicompat '^tests::api_compat_test::ApiCompatTest_canConvert(BencDataFiles|Rpc)$' api_compat_test 'api_compat_test__ApiCompatTest_canConvert(BencDataFiles|Rpc)'
batch makemetaA '^tests::makemeta_test::MakemetaTest_(announceMultiTracker|announceSingleTracker)$' makemeta_test 'makemeta_test__MakemetaTest_announce(Multi|Single)Tracker'
batch makemetaB '^tests::makemeta_test::MakemetaTest_(privateAndSourceHasDifferentInfoHash|singleFile)$' makemeta_test 'makemeta_test__MakemetaTest_(privateAndSource|singleFile)'
