# A19 BUG-43a (DHT-UDP-B2, A19 part)
Changed: `timer_ev.rs` (EvTimer::new -> new_raw root pointer, `self_` field used as event_assign userdata, new owner handle `EvTimerHandle` with Drop and a `with` helper; `tv` built by struct literal), `tr_dht.rs` (`tr_dht_impl::new_raw`, `self_` used as libdht callback userdata, `tr_dht_handle` with Drop, timer closures from one `tick` factory), `tr_lpd.rs` (`tr_lpd_impl::new_raw`, `self_` as event userdata, `tr_lpd_handle` with Drop), `tests/timer_test.rs` (old test adapted: `EvTimer::new` -> `EvTimer::new_raw`, same assertions).
Pattern: one `Box::into_raw`; handle, closures and userdata hold the same root pointer; `Box::from_raw` only in the handle's Drop (and no `&mut` held across a callback).
Deviation ids: timer_ev.003, tr_dht.025, tr_lpd.202. Behaviour change: none at runtime (Stacked Borrows soundness only).
Tests: `TimerTest_BUG43a_fireAfterOwnerMutCall`, `DhtTest_BUG43a_timersFireAfterOwnerMutCall` (pass before and after; the defect shows only under Miri SB). LPD: no owner `&mut` API (trait `tr_lpd` is empty) and no mock timer maker, so no LPD test.
Miri: the timer test is not Miri-runnable (event_base_loop calls onTimer through an FFI function pointer: "unsupported: calling a function pointer through the FFI boundary", logs gr-A19-BUG-43a-miri-before-{sb,tb}.log). After-run skipped (same outcome by construction).
Logs: ci-logs/gr-A19-BUG-43a-before.log, -after.log.
Unsafe counts (grep -c unsafe, before -> after): timer_ev 9 -> 9, tr_dht 65 -> 64, tr_lpd 25 -> 25.
Deferred: B3 (mediator as Box<dyn Mediator>): `create` signatures are called from session.rs:5460, 5486 and the session mediators; unchanged. port_forwarding.rs parts of B2/B3: track C.
