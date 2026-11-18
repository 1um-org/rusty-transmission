# B51 GL `transports` (D-5700)

Cause: both difftest drivers ran the `transports` mode without `tr_lib_init`. C++ then has no built-in converters, so every save is `[]`; since RW-06 (DEV serializer.021) Rust has static converters and saves the real list. 7e5b3b34 (before B48): 302 agree, 0 differ (both sides degenerate). 51b9f4ba (after RW-06): 1 agree, 301 differ. Logs `ci-logs/difftest-lib-B51-GL-7e5b3b34.log`, `-51b9f4ba.log`.

Fix (a): both drivers call `tr_lib_init()` at the start of `do_transports`, so the mode compares real lists. That exposed a real Rust bug (25 of 302): `load_preferred_transports` cut the list at 2 entries (`take(TR_NUM_PREFERRED_TRANSPORT)`), but C++ `max_size()` of `small::max_size_unordered_set` is above 2, so a third entry is always read and fails the load (default kept). Fixed in `serializer.rs` (cap removed, same line count so the DEV anchors hold). NOTE for the COORD: the text of DEV serializer.007/.008 still says max_size() is replaced by TR_NUM_PREFERRED_TRANSPORT; 008 no longer is (row text not edited here, scope).

Guard: `compare_lib.py` adds an ERROR line when, in `transports`, lists were loaded on the C++ side but every non-empty load saves `[]`.

Evidence: `ci-logs/difftest-lib-B51-GL-after.log`: transports 302 agree / 0 differ; unclassified 57 (B50: 358); every other line equals `difftest-lib-B50.log`. Tests: `gr-B51-GL-before.log` (FAILED), `gr-B51-GL-after.log` (ok), `B51-GL-serializer-tests.log` (26 ok); build, clippy, fmt, devcheck logs `B51-GL-*.log`.
