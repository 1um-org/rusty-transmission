#!/usr/bin/env bash
# apply mutation $1 (ci-logs/C100-S0c-mutations.py), run the rw31f filter (extra args: cargo test args after --), revert, summarize
set -u
W=/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C100-S0
cd "$W"
id=$1; shift
log=ci-logs/C100-S0c-mut-$id.log
python3 ci-logs/C100-S0c-mutations.py apply "$id" || exit 2
{ echo "# RW-31f S0c mutation $id (ci-logs/C100-S0c-mutations.py), applied alone; command: scripts/dev.sh cargo test -p libtransmission --lib rw31f $*"; } > "$log"
scripts/dev.sh cargo test -p libtransmission --lib rw31f "$@" >> "$log" 2>&1
echo "rc=$?" >> "$log"
python3 ci-logs/C100-S0c-mutations.py revert "$id"
cmp upstream/third-party/libevent/event.c /Users/amartins/Desktop/1um/rusty-transmission/upstream/third-party/libevent/event.c && cmp upstream/third-party/libevent/epoll.c /Users/amartins/Desktop/1um/rusty-transmission/upstream/third-party/libevent/epoll.c && echo "reverted: C identical"
git diff --stat -- crates/libtransmission/src/timer_ev.rs crates/libtransmission/src/session_thread.rs
grep -E "^test .*(FAILED|ok)$|test result|rc=|error\[|signal" "$log" | grep -v " ok$"
