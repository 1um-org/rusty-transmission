# BUG-61 C++ reference drivers (HK12-B35..B40), branch B02-BUG-53, second commit

Changes (file:line):
- tools/difftest/cpp/build.sh:21: `-DNDEBUG` on driver.cc.
- tools/difftest/cpp/harness_common.h (new): harness_die (exit 2), harness_abort (`STATUS HARNESS` to the record stream and stderr, then std::abort), read_file_or_die, unhex_or_die (odd length and non-hex exit 2), record_stream_or_die (checked dup/dup2/fdopen).
- tools/difftest/cpp/driver.cc: record stream and input via the header (:261-270).
- tools/difftest/cpp/driver_lib.cc: own unhex removed (unhex_or_die); buflen clamped to size-1 in value_record and clientid; input open checked; record stream checked.
- tools/difftest/cpp/driver_peer.cc: record stream and input via the header (:525-539); header included before driver_peer_session.inc.
- tools/difftest/cpp/driver_peer_session.inc: on_session, verify wait, remove_torrent, socketpair/fcntl, listener socket/bind/listen/getsockname, poll-accepted accept, settle, and a null peer io abort with STATUS HARNESS; mkdtemp checked.

Evidence: ci-logs/gr-B02-BUG-61-before.log and -after.log (same check script, built from port's tree and from this branch; the reference image's build.sh, build_lib.sh and build_peer.sh).
Session-harness aborts (driver_peer_session.inc) are not reachable from the fixture set (no delay hook); they are code-checked only.
DECISIONS: D-1404.
