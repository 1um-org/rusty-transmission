# A11 BUG-43d port forwarding

Changes (crates/libtransmission/src/port_forwarding_upnp.rs, port_forwarding_natpmp.rs):
- upnp: discover handoff is a shared Mutex (DiscoverHandoff). deliver_discover_result frees a devlist that arrives after close; close_discover frees a delivered, unconsumed devlist. Drop calls close_discover. (DHT-UDP-B12, DEV upnp.012)
- upnp: UPNP_DeletePortMapping result is checked; failures log a warning with strupnperror (DHT-UDP-B13, DEV upnp.014).
- upnp: discover, add-mapping and GetValidIGD failure logs use the miniupnpc code or IGD status, not errno (UB-port_forwarding_upnp-002, DEV upnp.013).
- natpmp: unmap reply handling is on_unmap_reply; a reply for another port sets SendUnmap (UB-port_forwarding_natpmp-001, DEV natpmp.008/009).

Tests (module tests_bug43d, in the source files):
- port_forwarding_upnp: late_devlist_after_close_is_freed, devlist_delivered_before_close_is_freed_by_close, unmap_failure_is_logged_with_upnp_error_text, discover_failure_names_miniupnpc_code_not_errno, valid_igd_failure_names_status_not_errno
- port_forwarding_natpmp: unmap_reply_for_other_port_resends_unmap, unmap_reply_for_our_port_finishes_unmap (guard, passes before)

Evidence: ci-logs/gr-A11-BUG-43d-before.log (5 new upnp tests and 1 natpmp test FAILED), ci-logs/gr-A11-BUG-43d-after.log.

Unsafe counts (grep -c unsafe): port_forwarding_upnp.rs 22 -> 22, port_forwarding_natpmp.rs 22 -> 22.
