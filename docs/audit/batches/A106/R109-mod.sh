#!/usr/bin/env bash
# in-container (cd /w): module tests of BUG-109 head, one log each
cd /w
L=docs/audit/batches/A106
for n in session_thread:: session:: timer ev_loop announcer_udp shim::conc tests::bug100_regress tests::bug102_regress tests::bug102b_regress tests::bug98_panic_regress tests::bug97_regress tests::bug99_regress tests::rw31f_ev_loop_unit tests::handshake_test; do
  f=$L/R109-mod-$(echo "$n" | tr -d ':' ).log
  timeout 900 cargo test -p libtransmission --lib "$n" > "$f" 2>&1
  echo "$n rc $? $(grep 'test result' "$f" | head -1)"
done
