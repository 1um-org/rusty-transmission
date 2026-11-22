#!/bin/bash
# HK-41 part d / HK-42 / HK-43 (C108-H41d): the ruled mutations of the three test-only fixes, INSIDE the Linux dev container.
# Each mutant is a python string edit of one product file (asserted to match exactly), the named test(s) run HD_RUNS_<cell>
# times with `cargo test -p libtransmission --lib <filter>`, then the files are restored from copies taken at the start; at the
# end every file is compared with its copy ("files restored identical"). No commit is made.
# Cells:
#   CTRL     no mutant; ev_loop_waker_coalesces_cross_thread_activations (--exact), 20 runs
#   WAKEALL  both producers (activate, push_activation) wake on every activation:
#            `st.sched.wake_needed(true, None)` -> `{ let _ = st.sched.wake_needed(true, None); true }`; same test, 20 runs
#   NL12     N-L12 (ci-logs/C100-S1b-mutations.py): fire gate removed + `due_by` 30 ms; both HK-42 tests
#            (filter socket_wake_does_not_fire), 5 runs
#   M1       S4b M1: lpd FdWatch closure does not call onCanRead (ci-logs/C104-H43-mutations.log); lpd test, 3 runs
#   M3       S4b M3: udp FdWatch closure does not call on_readable (same log); udp test, 3 runs
# Usage:
#   docker run -d --name swc-c108-h41d -v <worktree>:/w -v rusty-transmission-cargo-registry:/cargo -w /w \
#     --user "$(id -u):$(id -g)" -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup \
#     -e CARGO_TARGET_DIR=/w/target/linux -e HD_OUT=/w/ci-logs/C108-H41d-mutations rusty-transmission/dev:latest \
#     bash /w/docs/audit/batches/C100/hk41d-mutations.sh ; then `docker wait`, `docker logs`, `docker rm` by exact name.
# Env: HD_OUT (default /w/ci-logs/hk41d-mut), HD_ONLY (space list of cells).
set -u
OUT=${HD_OUT:-/w/ci-logs/hk41d-mut}
mkdir -p "$OUT/orig"
SRC=/w/crates/libtransmission/src
FILES="ev_loop.rs tr_udp.rs tr_lpd.rs"
for f in $FILES; do cp "$SRC/$f" "$OUT/orig/$f"; done
restore() { for f in $FILES; do cp "$OUT/orig/$f" "$SRC/$f"; done; }

mutate() { # cell -> edits the product file(s); rc != 0 when an anchor does not match exactly
  python3 - "$1" "$SRC" <<'PY'
import sys
cell, src = sys.argv[1], sys.argv[2]
def edit(name, old, new, count):
    p = f"{src}/{name}"
    s = open(p).read()
    assert s.count(old) == count, (name, old, s.count(old))
    open(p, "w").write(s.replace(old, new))
if cell == "WAKEALL":
    edit("ev_loop.rs", "st.sched.wake_needed(true, None)\n", "{ let _ = st.sched.wake_needed(true, None); true } // MUT WAKEALL\n", 2)
elif cell == "NL12":
    edit("ev_loop.rs", "            if due {\n                n += self.fire(batch_end, now);\n            }\n",
         "            {\n                let _ = due; // MUT N-L12: fire gate removed\n                n += self.fire(batch_end, now);\n            }\n", 1)
    edit("ev_loop.rs", "        let due_by = now + Duration::from_millis(1);\n",
         "        let due_by = now + Duration::from_millis(30); // MUT N-L12\n", 1)
elif cell == "M1":
    edit("tr_lpd.rs", "Box::new(move |_fd| unsafe { (*(this_addr as *mut tr_lpd_impl)).onCanRead(tr_address_type(ip_protocol)) }));",
         "Box::new(move |_fd| { let _ = (this_addr, ip_protocol); }));", 1)
elif cell == "M3":
    edit("tr_udp.rs", "FdWatch::new(base, sock, Box::new(move |fd| unsafe { on_readable(session_addr as *mut tr_session, fd) }))",
         "FdWatch::new(base, sock, Box::new(move |fd| { let _ = (session_addr, fd); }))", 1)
elif cell != "CTRL":
    sys.exit(f"unknown cell {cell}")
PY
}

COAL="tests::rw31f_golden::ev_loop_unit::ev_loop_waker_coalesces_cross_thread_activations --exact"
# cell | runs | filter
SPECS=(
  "CTRL|20|$COAL"
  "WAKEALL|20|$COAL"
  "NL12|5|socket_wake_does_not_fire"
  "M1|3|rw31f_s4b_lpd_watch_reads_a_bt_search_datagram"
  "M3|3|rw31f_s4b_session_udp_watch_drains_the_socket"
)
SUM=$OUT/summary.txt
echo "hk41d-mutations start $(date -u +%FT%TZ) uptime: $(uptime)" > "$SUM"
for spec in "${SPECS[@]}"; do
  IFS='|' read -r CELL RUNS FILTER <<< "$spec"
  if [ -n "${HD_ONLY:-}" ]; then case " $HD_ONLY " in *" $CELL "*) ;; *) continue ;; esac; fi
  restore
  if ! mutate "$CELL" > "$OUT/$CELL.apply.log" 2>&1; then
    echo "== $CELL APPLY-FAILED (see $CELL.apply.log)" >> "$SUM"; restore; continue
  fi
  for f in $FILES; do diff "$OUT/orig/$f" "$SRC/$f"; done > "$OUT/$CELL.diff"
  echo "-- $CELL runs:" >> "$SUM"
  l0=$(uptime); fails=0
  for r in $(seq 1 "$RUNS"); do
    # shellcheck disable=SC2086
    timeout 900 cargo test -p libtransmission --lib -- $FILTER > "$OUT/$CELL-$r.log" 2>&1
    rc=$?
    [ "$rc" -ne 0 ] && fails=$((fails + 1))
    echo "   run $r rc=$rc $(grep -h 'test result' "$OUT/$CELL-$r.log" | cut -c1-80)" >> "$SUM"
    grep -hE "panicked at|^test .*FAILED" "$OUT/$CELL-$r.log" | sed 's/^/      /' | cut -c1-240 >> "$SUM"
    grep -hA2 "panicked at" "$OUT/$CELL-$r.log" | grep -v "panicked at\|^--\|RUST_BACKTRACE" | sed 's/^/      /' | cut -c1-240 >> "$SUM"
  done
  restore
  echo "== $CELL filter '$FILTER' runs=$RUNS failed=$fails" >> "$SUM"
  echo "   load start: $l0" >> "$SUM"
  echo "   load end:   $(uptime)" >> "$SUM"
done
clean=yes
for f in $FILES; do cmp -s "$OUT/orig/$f" "$SRC/$f" || clean=no; done
echo "files restored identical: $clean" >> "$SUM"
echo "hk41d-mutations end $(date -u +%FT%TZ) uptime: $(uptime)" >> "$SUM"
cat "$SUM"
[ "$clean" = yes ]
