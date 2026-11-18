# UNS-17b: utils_ev + port forwarding unsafe removal

Changed
- `utils_ev.rs`: one generic `EvOwned<T: EvFree>(Option<NonNull<T>>)` (get, reset, Default, Drop) replaces three hand-written guards; `release()` deleted (no caller). `evbase_unique_ptr`, `event_unique_ptr`, `evhttp_unique_ptr` stay as type aliases with the same `::new(ptr)`; no other file edited.
- `port_forwarding_upnp.rs`: `upnp_error_text`, `control_url`, `service_type`, `lanaddr_bytes` helpers replace 7 inline `cstr_to_sv` blocks; proto arguments are `&CStr`; `tr_upnpInit() -> Box<tr_upnp>`, `tr_upnpClose(Option<Box<tr_upnp>>)`.
- `port_forwarding.rs`: `upnp_: Option<Box<tr_upnp>>`; `getNatStateStr -> &'static str`.
- `port_forwarding_natpmp.rs`: `log_val(func: &'static str, ..)`.

Tests (all pass): `port_forwarding_upnp::tests_bug43d::*` (5), `port_forwarding_natpmp::tests_bug43d::*` (2), `timer_test::*`, `announcer_udp_test::*`; 31 passed, 2 ignored (pre-existing DISABLED). Log: `ci-logs/gu-C18-UNS-17b.log`.

Unsafe (scripts/count-unsafe.sh, before -> after): utils_ev 10 -> 5, port_forwarding 15 -> 12, port_forwarding_upnp 22 -> 12, port_forwarding_natpmp 22 -> 20. Total 69 -> 49.

Behaviour: none (log strings unchanged). Note: line-check of port_forwarding_natpmp.rs fails at line 421 on the A11 base already (BUG-43d dropped the quoted upstream `local_port_.clear()` lines); fixed in UNS-26.
