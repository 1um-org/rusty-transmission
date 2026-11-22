# RS-05 G1 note

Changed (crates/libtransmission/src): `Field__MemberPtr` marker struct+impl pairs replaced by one local `macro_rules! field_member_ptr` per file: session.rs 61, session_alt_speeds.rs 7, stats.rs 5 (generated items are identical: same marker names, same Owner/T, same member/member_mut). `impl Default for tr_session_stats` added in stats.rs (all zero, ratio 0.0) and used for the three zero literals in `load_old_stats` (2) and `add` (1); `Zero` (ratio TR_RATIO_NA) unchanged. The stats.json/benc loop was not touched (optional, skipped). No test changed.

Tests (`scripts/dev.sh cargo test -p libtransmission --lib -- tests::session_test tests::settings_test tests::session_alt_speeds_test stats::`): before 59 passed, 0 failed; after 59 passed, 0 failed. No build warnings.

`grep -c '\bunsafe\b'` session.rs / session_alt_speeds.rs / stats.rs: before 268 / 8 / 0, after 268 / 8 / 0.
