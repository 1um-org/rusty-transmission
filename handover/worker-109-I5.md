# worker 109-I5 (integrator, A106)

Done on branch A106 (from 3f5c3ab7):
1. A106-C100 range d55e5221..efa51ee1 cherry-picked in full (none was equivalent on A106); keep-both on tests/mod.rs, UPSTREAM_BUGS.md, PLAN-units-bugs.md; DEVIATIONS.md: old session.619/621 rows dropped in favour of the amended ones from 92a75bab; session.rs SAFETY at the constructor merged (BUG-98 text + BUG-101 wording). Then rustfmt order of the mod lines (6c28a8ce).
2. RC100 M4 (40a83496): session.rs 683-686 paragraph, CORRECTION session.620 row appended. 0fe29f28 wording was already in place.
3. BUG-104 cherry-picked (3 commits, one PLAN conflict kept both; DEV id already 628); SAFETY wording BUG-108 / BUG-101 (563a8e58), DEV 628 text adjusted.
4. Docs picked: cd99c307 66242ba5 c36b39a8 (bug106_model.rs present, unmounted) a15349cd a07d81ff 70fb2651 a08157ba 178a28d4 47f96502 (docs file only) de68bcb9 5e33b343 dd04d38c db10184f (PLAN conflict kept both) 75cdd9f9. "2b-free" was not identifiable (no such commit/branch found): NOT picked.
Test fix: bug100_regress.rs and bug102b_regress.rs used `timer_maker_.take()` / `Some(Box)`; RS-05 made timer_maker_ non-Option, so they read the old Box with ptr::read and ptr::write the wrapper (SAFETY text updated).
Tests/Miri: logs I5-t-*.log, I5-miri-sb/tb.log (6 UB under SB, 3 under TB = same rows as C100b logs). Patches applied only uncommitted and reverted.
