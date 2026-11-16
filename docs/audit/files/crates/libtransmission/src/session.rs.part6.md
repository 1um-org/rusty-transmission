# crates/libtransmission/src/session.rs lines 6836-8207
lines: 1372 | unsafe: 87

## BUG?
- crates/libtransmission/src/session.rs:7674 — `minutes as usize` wraps a non-positive i32 to a huge value in release builds, because the only guard (`TR_ASSERT!(minutes > 0)` at 7671) is a no-op outside debug (tr_assert.rs:50-53).
- crates/libtransmission/src/session.rs:7081 — `let _ = self.default_trackers_.parse(trackers);` discards the bool result (announce_list.rs:835) while `settings_.default_trackers_str` is stored unconditionally at 7079; the upstream line at 7080 discards it too, so this is an inherited ignored error.
- crates/libtransmission/src/session.rs:7821,7830,7840 — `let _ =` discards the i32 result of `flush_torrent`/`flush_file` (cache.rs:569, 588), and `close_torrent_files` (7831) and `close_torrent_file` (7841) then close the file handles regardless of the failed flush.
- crates/libtransmission/src/session.rs:7943,7961,7974,7989 — `let _ = tr_sys_dir_create__2(...)` ignores failure, so `makeConfigDirLock` at 7989 can lock a directory that was never created; the upstream calls at 7935/7953/7967/7981 also ignore the result, so this is inherited.
- crates/libtransmission/src/session.rs:8033,8035,8075,8084 — the placeholder `torrent_queue_` and `alt_speeds_` are built from pointers to stack locals (`queue_mediator`, `alt_speed_mediator`) that are then moved into the Box, leaving dangling mediator pointers until they are overwritten at 8113 and 8115; `new()` does not dereference them today, but it is a lifetime hazard.
- crates/libtransmission/src/session.rs:7600,7640,7673,7686,7728,7755 — the only null guard is `TR_ASSERT!(!session.is_null())`, which compiles to nothing in release, so `&mut *session` on the following line is UB for a null argument (the same pattern recurs through the chunk).
- crates/libtransmission/src/session.rs:6879,6947,6984 — the pre-check `enabled != allowsX()` reads `settings_` on the caller thread without the session lock while the closure writes it on the session thread; the upstream lines (6876, 6942, 6981 in the comments) are identical, so this is inherited.
- crates/libtransmission/src/session.rs:7359 — `tr_sessionSetRPCPort` silently does nothing when `rpc_server_` is None, while the neighbouring setters (7334, 7451, 7476, 7501) unwrap and panic on the same invariant.
- crates/libtransmission/src/session.rs:7091 — `this` is a raw pointer derived from `&mut self` and used for the re-entrant `announcer_->resetTorrent` calls (7093, 7101) while `self` is still the live `&mut`; the comment at 7090 defers this to a Miri run.

## UNSAFE
- crates/libtransmission/src/session.rs:6842,6854,6866,6932,7017,7031,7034,7051,7065,7187,7198,7200,7212,7224,7236,7248,7261,7263,7272,7275,7334,7346,7359,7375,7387,7390,7402,7427,7439,7451,7476,7501,7513,7529,7543,7557,7560,7600,7619,7640,7659,7673,7686,7699,7711,7728,7742,7755,7769,7899,7908,7917 — removable-with-refactor (one `let session = unsafe { &mut *session }` or `&*session` binding per function, as 7600 and 7640 already do; the raw-pointer signature itself stays FFI-required) — each statement repeats its own unsafe deref of the C-API session pointer.
- crates/libtransmission/src/session.rs:6888,6960,6993,7166 — removable-with-refactor (`run_in_session_thread` takes a session handle instead of a raw `session` captured by the closure) — the raw capture exists only because the closure runs on the session thread.
- crates/libtransmission/src/session.rs:6879,6947,6984 — removable-with-refactor (read the enabled flag inside the session-thread closure or through an atomic, dropping the unlocked pre-check) — the unsafe read is the racy access noted under BUG?.
- crates/libtransmission/src/session.rs:7093,7098,7101,7120,7257 — removable-with-refactor (iterate a snapshot of torrent handles and call the announcer through `self` without a raw `this`) — raw aliasing of `&mut self` (7091) and a raw-pointer lock at 7257.
- crates/libtransmission/src/session.rs:7285,7415,7464,7489,7575,7853,7862,7871,7880,7889 — FFI-required (C callback ABI: fn pointer plus `void*` user data at 7853-7889; interior `char const*` pointers returned to the C caller at 7285, 7415, 7464, 7489, 7575).
- crates/libtransmission/src/session.rs:7785,7800,7803,7805,8200,8202 — removable-with-refactor (take `&tr_torrent` / `&mut tr_torrent` instead of `*const`/`*mut tr_torrent`, and have the verify mediator hold a handle) — raw torrent pointers are dereferenced without null checks.
- crates/libtransmission/src/session.rs:8110,8134,8136,8138,8142,8167,8177 — removable-with-refactor (allocate the session once and give the mediators and timers a `Weak` or index handle instead of a raw back-pointer, dropping the `Box::into_raw`/`from_raw` pair) — the self-referential constructor is the only reason for the raw `this`.

## RUSTIFY
- crates/libtransmission/src/session.rs:8037,8107,8177 — manual ownership through `Box::into_raw` and `Box::from_raw` around a constructor that builds the struct in two phases.
- crates/libtransmission/src/session.rs:8032,8034,8082,8088,8090,8094,8096,8097 — mediators built with `null_mut()` sentinels and rebuilt at 8112-8126; construct them after allocation or hold typed handles instead.
- crates/libtransmission/src/session.rs:7141,7142,7147 — `getBandwidthGroup` does a linear scan over `Vec<(name, Option<Box<tr_bandwidth>>)>` and then a second indexed lookup; a `HashMap` keyed by name, or `iter_mut().find`, removes the double lookup and the Option.
- crates/libtransmission/src/session.rs:7171,7298,7309,7321,7334,7346,7415,7451,7476,7489,7501,7513,7729,7742,7756,7769 — `Option<Box<…>>` fields are unwrapped on every access; the Option exists only for the two-phase constructor (8092-8132), so a non-optional field set once would drop these unwraps.
- crates/libtransmission/src/session.rs:6842,6854,6866,6932,7017,7051,7065,7187,7212,7224,7248,7346,7375,7427,7439,7513,7543,7619,7659,7711,7769,7899,7908 — C-API shims repeat `unsafe { (*session).x }` per statement; a single typed reference binding at the top of each function is the idiomatic form.
- crates/libtransmission/src/session.rs:7381,7851,7860,7869,7878,7887 — callbacks stored as a `fn` pointer plus an untyped `*mut c_void` user_data; at the C boundary this is FFI-required, but the internal storage could hold a typed closure.
- crates/libtransmission/src/session.rs:7560,7575 — `script_c_[type_.0 as usize]` indexes an array by the integer inside the `TrScript` newtype, guarded only by an assert that is a no-op in release.
- crates/libtransmission/src/session.rs:7601,7641 — `if dir == TR_DOWN { … } else { … }` treats every non-DOWN integer as the seed branch; a `match` on a typed direction makes the second arm explicit.

## DRY / YAGNI / KISS
- crates/libtransmission/src/session.rs:6870-6902 — the DHT, UTP, LPD and port-forwarding setters (6870-6902, 6936-6973, 6975-7007, 7156-7177) repeat the same "if changed, run in session thread, clone settings, set flag, setSettings" block and differ only by field; one helper taking a closure removes about 60 lines.
- crates/libtransmission/src/session.rs:6837,6849,6861,6873 — about 90 wrappers each repeat the `TR_ASSERT!(!session.is_null())` preamble followed by one unsafe deref; a macro or a single wrapper would replace the repetition.
- crates/libtransmission/src/session.rs:7275,7560 — these re-run `blocklist_url_c_` and `script_c_` refreshes that `setBlocklistUrl` (2272) and `setScript` (2199) already perform, so the extra assignments recompute the same values.
- crates/libtransmission/src/session.rs:7939,7957,7971,7986 — `makeResumeDir` and `makeTorrentDir` differ only by the subdirectory name, and all four helpers repeat "concat path, create dir, ignore result"; one `make_subdir(config_dir, name)` covers them.
- crates/libtransmission/src/session.rs:7989 — `&config_dir.to_vec()` allocates a copy only to pass a reference, unlike the sibling calls at 7943, 7961 and 7974.
- crates/libtransmission/src/session.rs:6918-6919 — `const WITH_UTP_ENABLED: bool = true` makes the `else { false }` arm unreachable; it is kept per deviation session.406, so this is a constant-condition branch, not a feature to remove.
- crates/libtransmission/src/session.rs:8145 — `start_repeating(milliseconds(1000))` repeats the 1 s interval as a literal while `QueueInterval` (7924) names the same kind of constant.

## COMPLEXITY
- crates/libtransmission/src/session.rs:7074 `setDefaultTrackers` — nesting depth 4 (if, for, if, unsafe), 3 branches.
- crates/libtransmission/src/session.rs:8016 `tr_session::new` — 163 lines and 1 branch, but a long run of sequential unsafe init statements; long rather than complex.

## REWRITE?
no — the chunk is mostly one-line C-API shims; the findings are targeted fixes (release-mode null guards, placeholder lifetimes, the 7674 wrap, the ignored flush and dir-create results), not a rewrite.
