# UNS-17a (lpd rest) fixer note (D-6140)

Changes: `tr_lpd__Mediator__TorrentInfo.info_hash_str` is now an owned `[u8; 40]` instead of `*const [u8]` (tr_lpd.rs:71); `torrent_info_hash_str` borrows the array, its unsafe deref is gone (tr_lpd.rs:204); session.rs LpdMediator::torrents() initialises `[0u8; 40]` and `copy_from_slice`s the torrent's hash string (only those two statements); tests/lpd_test.rs: three unsafe derefs removed (setNextAnnounceTime compare, two `info.info_hash_str` reads), pointer assignments became `copy_from_slice`. Wire format unchanged (the same 40 hex bytes are announced).
Tests: `cargo test -p libtransmission --lib lpd` 11 passed, 3 ignored before and after (ci-logs/gr-C55-UNS-17a-{before,after}.log). Workspace all-targets build, fmt, clippy -D warnings, line-check (3 files), devcheck clean.
Unsafe (scripts/count-unsafe.sh): tr_lpd.rs 14 -> 13, tests/lpd_test.rs 5 -> 2, session.rs 466 -> 466 (the removed unsafe is replaced by the one still needed for `(*tor)`, none added), TOTAL 3331 -> 3327.
DEFERRED: none. Wrappers: none added. Remaining unsafe in session.rs `(*tor)` derefs belong to the session/torrent units. Rest of UNS-17a (dht/udp/utp, announcer_udp sendto) untouched.
Suggested record: D-6140; no behaviour change, deviation tr_lpd.018 text now describes an owned array.
