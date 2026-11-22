# RS-17 P3: net_test.rs predicate checker

- Folded: 25 sites (is_global_unicast, is_ipv4_current_network, _10_private, _carrier_grade_nat, _loopback, _link_local, _172_private,
  _ietf_protocol_assignment, _test_net_1, _6to4_relay, _192_168_private, _benchmark, _test_net_2, _test_net_3, _multicast, _mcast_test_net,
  _reserved_class_e, _limited_broadcast, is_ipv6_unspecified, _loopback, _ipv4_mapped, _teredo, _6to4, _link_local, _multicast).
  Each body ended right after the loop (`}` then `});`), all predicates are `&self -> bool` methods, all tables `[(&[u8], bool); N]` (coerce to slice).
- Left inline: none of the 25. The 26th `Tests.iter()` loop (14-entry `(&[u8], &[u8])` table, from_string output) is not a predicate loop.
- Helper `check_address_predicate(tests, pred: fn(&tr_address) -> bool)` at module level, same ASSERT_TRUE!/EXPECT_EQ! order and message.
- Tests: `grep -c 'TEST_F!\|TEST!\|TEST_P!'` before 42, after 42. unsafe (`grep -c unsafe` on the file): 2 before, 2 after.
- No `//|` line changed (diff has none). Not compiled or line-checked here (edit-only); rustfmt not applied (it would re-indent `//|` lines).
