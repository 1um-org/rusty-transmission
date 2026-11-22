#!/usr/bin/env bash
# apply mutation $1, run the rw31f filter (extra args: cargo test args after --), revert, summarize
set -u
W=/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C100-S0
cd "$W"
id=$1; shift
log=ci-logs/C100-S0b-mut-$id.log
python3 target/mut/mut.py apply "$id" || exit 2
{ echo "# RW-31f S0b mutation $id (target/mut/mut.py), applied alone; command: scripts/dev.sh cargo test -p libtransmission --lib rw31f $*"; } > "$log"
scripts/dev.sh cargo test -p libtransmission --lib rw31f "$@" >> "$log" 2>&1
echo "rc=$?" >> "$log"
python3 target/mut/mut.py revert "$id"
cmp upstream/third-party/libevent/event.c /Users/amartins/Desktop/1um/rusty-transmission/upstream/third-party/libevent/event.c && cmp upstream/third-party/libevent/evmap.c /Users/amartins/Desktop/1um/rusty-transmission/upstream/third-party/libevent/evmap.c && echo "reverted: C identical"
git diff --stat -- crates/libtransmission/src/timer_ev.rs crates/libtransmission/src/session_thread.rs
grep -E "^test .*(FAILED|ok)$|test result|rc=|error\[|signal" "$log" | grep -v " ok$"
