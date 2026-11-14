# Upstream bugs

Append-only list of bugs or undefined-behaviour sites found in upstream Transmission 4.1.4 while translating (RULEBOOK §3.2). They are translated faithfully and never fixed here.

## Entry format

```
## UB-<module>-<NNN>
- upstream: <path relative to upstream/>:<line>
- rust: <path of .rs file>   (anchor: `// [upstream-bug: UB-<module>-<NNN>]`)
- kind: <logic | ub-integer | ub-memory | race | leak | assertion-vacuous | other>
- what: <one or two sentences: what the code does>
- why-bug: <one or two sentences: why it is wrong or suspicious>
- translated-as: <faithful behaviour | panics>
- status: <open | confirmed-upstream | fixed-upstream>
```

## Entries

<!-- append below this line; do not reorder or edit earlier entries -->

## UB-bitfield-001
- upstream: libtransmission/bitfield.cc:153
- rust: crates/libtransmission/src/bitfield.rs (not yet translated; found while writing the rulebook)
- kind: assertion-vacuous
- what: `TR_ASSERT(ret <= (begin - end));` at the end of `tr_bitfield::count_flags(begin, end)`, where `begin < end` is asserted earlier and both are `size_t`.
- why-bug: `begin - end` wraps to a huge unsigned value, so the assertion can never fail. The intended bound is almost certainly `end - begin`.
- translated-as: faithful behaviour (`TR_ASSERT!(ret <= begin.wrapping_sub(end))`)
- status: open
