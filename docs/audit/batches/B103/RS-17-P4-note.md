# RS-17 P4/P5 note (fixer 103-F4), edit-only, no cargo run

P4 announcer_udp_test.rs: 13 sites folded into `AnnouncerUdpTest::mock_and_shared_announcer()` (4 sites bind `let mut announcer`, kept by name). Left: 846 canInstantiate (design). Bare `//|` lines carry `// [folded: ...]`.
P4 timer_test.rs: 7 sites folded into `TimerTest::counting_callback() -> (Rc<Cell<usize>>, impl FnMut() + 'static)` (matches `Box<dyn FnMut()>` of set_callback). Left: 708, 725 (different body).
P5 block_info_test.rs, getopt_test.rs: SKIPPED. Each hoisted const's Rust line sits directly under its own `//|` line, so hoisting would leave a `// [folded]` comment in its place: net 0 lines saved, 1:1 layout lost.

Test counts (TEST_F/TEST_P/TEST! heads), before/after: announcer_udp_test 13/13, timer_test 29/29. Unsafe (grep -c unsafe) before/after: announcer_udp_test 4/4, timer_test 2/2.
C-held lines: `git diff -U0` hunks touch none of announcer_udp_test line 52, timer_test lines 1-30, 932, 1119; no `//|` line added or removed (0 in the diff).
Not compiled or run (rules); gate is the COORD's. rustfmt check not applied: the files were already not rustfmt-clean at 3a751201.
