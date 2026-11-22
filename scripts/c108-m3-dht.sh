#!/usr/bin/env bash
# C108-M3 item 2/3: the four DHT tests and the session_alt_speeds Miri-limit test, one Miri process at a time, Stacked Borrows then Tree Borrows.
# In-container; started by: C108_M3_SCRIPT=/w/scripts/c108-m3-dht.sh MIRI_TIMEOUT=3600 scripts/c108-m3-miri.sh
cd /w
out=/w/ci-logs/C108-M3-dht; mkdir -p "$out"
only='^tests::(dht_test::DhtTest_(BUG43a_timersFireAfterOwnerMutCall|callsPeriodicPeriodically|loadsStateFromStateFile|loadsStateFromStateFileExpiredId)|session_alt_speeds_test::is_active_minute_unrepresentable_time_is_false)$'
cp_out() { for t in $(ls /w/target/linux-nightly/miri-out | grep -E 'dht_test__DhtTest_(BUG43a|callsPeriodic|loadsState)|is_active_minute_unrep'); do cp "/w/target/linux-nightly/miri-out/$t" "$out/$1__$t"; done; }
echo "start SB $(date -u +%FT%TZ) $(uptime)" | tee -a "$out/load.txt"
MIRI_JOBS=1 MIRI_TIMEOUT=3600 MIRI_ONLY="$only" bash /w/scripts/miri.sh dht_test session_alt_speeds_test >"$out/sb.console" 2>&1
rc=$?; echo "end SB $(date -u +%FT%TZ) $(uptime) rc=$rc" | tee -a "$out/load.txt"; cp_out sb
echo "start TB $(date -u +%FT%TZ) $(uptime)" | tee -a "$out/load.txt"
MIRI_TREE=1 MIRI_JOBS=1 MIRI_TIMEOUT=3600 MIRI_ONLY="$only" bash /w/scripts/miri.sh dht_test session_alt_speeds_test >"$out/tb.console" 2>&1
rc=$?; echo "end TB $(date -u +%FT%TZ) $(uptime) rc=$rc" | tee -a "$out/load.txt"; cp_out tb
