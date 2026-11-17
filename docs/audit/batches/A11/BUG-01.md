# A11 BUG-01: swarm freed inside its own doomed_ observer

## What changed
- `crates/libtransmission/src/peer_mgr.rs:2844-2857` `tr_swarm::on_torrent_doomed`: stops, unlinks `tor.swarm`, no longer drops the swarm (rows peer_mgr.657).
- `crates/libtransmission/src/torrent.rs:4018-4040` `freeTorrent`: captures `tor.swarm` before `doomed_.emit`, drops it with `Box::from_raw` after the emit returns (row torrent.559).
- `crates/libtransmission/src/torrent.rs` end: `#[cfg(test)] mod bug01_doomed_swarm_tests` with `bug01_swarm_alive_during_doomed_emit` (row torrent.560). `start_stop_helpers` made `pub(crate)` for the test.

## Test
- `torrent::bug01_doomed_swarm_tests::SessionTest_bug01_swarm_alive_during_doomed_emit`
- Limitation: on the unfixed code this test PASSES (log: ci-logs/gr-A11-BUG-01-before.log). The bug is a use-after-free of the swarm read by the probe; the default build does not detect it. It cannot fail deterministically here without ASan/Miri.

## Evidence
- ci-logs/gr-A11-BUG-01-before.log, ci-logs/gr-A11-BUG-01-after.log (test ok)
- ci-logs/a11-BUG-01-mod.log (peer_mgr: 41 passed), a11-BUG-01-mod2.log, a11-BUG-01-mod3.log (TorrentTest: 5 passed)
- ci-logs/a11-BUG-01-clippy.log rc 0, a11-BUG-01-fmt.log rc 0, a11-BUG-01-devcheck.log
- unsafe counts (grep -c unsafe): peer_mgr.rs 264 -> 263; torrent.rs 317 -> 322 (new unsafe in freeTorrent and in the test module)
