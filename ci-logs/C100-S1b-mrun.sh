#!/usr/bin/env bash
# RW-31f S1b: apply mutation $1 (ci-logs/C100-S1b-mutations.py), run `cargo test -p libtransmission --lib` with the
# remaining args (filter and test args), revert, show the Rust files clean, summarize. Linux container (scripts/dev.sh).
set -u
W=/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C100-S1
cd "$W"
id=$1; shift
log=ci-logs/C100-S1b-mut-$id.log
python3 ci-logs/C100-S1b-mutations.py apply "$id" || exit 2
{ echo "# RW-31f S1b mutation $id (ci-logs/C100-S1b-mutations.py), applied alone; diff:"; git diff -- crates/libtransmission/src/ev_loop.rs crates/libtransmission/src/timer_ev.rs; echo "# command: scripts/dev.sh cargo test -p libtransmission --lib $*"; } > "$log"
scripts/dev.sh cargo test -p libtransmission --lib "$@" >> "$log" 2>&1
echo "rc=$?" >> "$log"
python3 ci-logs/C100-S1b-mutations.py revert "$id"
git diff --quiet -- crates/libtransmission/src/ev_loop.rs crates/libtransmission/src/timer_ev.rs && echo "reverted: clean vs index" || echo "NOT CLEAN"
grep -E "^test .*(FAILED|ok)$|test result|rc=|error\[|signal|did not end|panicked at" "$log" | grep -v " ok$" | head -20
