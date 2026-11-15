# TT4f-2 notes: test translation of net-test.cc lines 341-686

Part: `crates/libtransmission/parts/net_test.cc.02.rs.part` (no `//@` line, no head; starts at upstream 341 `TEST_F(NetTest, isIPv4LinkLocal)` and ends with the blank `//|` at upstream 686, as part 01 ends at 340).
Verification: `line-check --upstream upstream` on part 01 + part 02 + the `line-check scaffold` lines for upstream 687-977 (scratch assembly) → `OK (1 sections, 977 lines)`. The part alone reports "no `//@ upstream:` sections found", as expected for a non-first part. Cargo not run.

## Counts (upstream 341-686 vs part)

| | TEST_F | tables |
|---|---|---|
| upstream 341-686 | 14 | 14 (`Tests`, element counts checked against the declared N by the generator) |
| part | 14 | 14 |

TEST_F in range (pass-list names `NetTest_<name>`): `isIPv4LinkLocal`, `isIPv4And172Private`, `isIPv4IetfProtocolAssignment`, `isIPv4TestNet1`, `isIPv4And6to4Relay`, `isIPv4And192Private`, `isIPv4Benchmark`, `isIPv4TestNet2`, `isIPv4TestNet3`, `isIPv4Multicast`, `isIPv4McastTestNet`, `isIPv4ReservedClassE`, `isIPv4LimitedBroadcast`, `isIPv6Unspecified`.

## Gaps: 0. DEV / UB / DEVIATIONS / UPSTREAM_BUGS: none (DEV range net_test.200-249 unused).

## Decisions
- Each test follows the part 01 form: `//|` upstream lines, then `const Tests: [(&[u8], bool); N] = [ (sv!("…"), BOOL), … ];` after the `//|     } };` line (one Rust line per element, including elements that share an upstream line), `for &(presentation, expected) in Tests.iter() {` after `//|     {`.
- `ASSERT_TRUE(address.has_value())` is `ASSERT_TRUE!(address.is_some())`; `EXPECT_EQ(expected, address->m()) << presentation` is `EXPECT_EQ!(expected, address.as_ref().unwrap().m(); presentation)`, where `tr_address::from_string` returns `Option<tr_address>` (net.rs:2188).
- Predicate names are used as they appear in `crates/libtransmission/src/net.rs` (`is_ipv4_link_local` .. `is_ipv6_unspecified`, lines 518-678, `(&self) -> bool`); no name differs from upstream.
- No net API or `tr_pex` signature is called beyond `tr_address::from_string` and these predicates, so no stub/signature differences.

## Names used from part 01 head
`NetTest`, `TEST_F!`, `sv!`, `tr_address::from_string`, the `is_ipv*` methods on `tr_address` (from `crate::net::*`).

## Rulebook problems
None found in this range. (Table with one Rust line per element after a multi-element `//|` line is covered by the part 01 precedent.)
