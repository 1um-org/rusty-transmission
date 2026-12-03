//! F-04: bencode node budgets.

use core::ops::Range;
use tr_codec::CodecError;
use tr_codec::bencode::decode::{
    MAX_NODES_LOCAL, MAX_NODES_NETWORK, decode_budget, decode_stream_budget,
};
use tr_codec::bencode::{BencEvent, BencVisitor};

struct Counter(usize);

impl BencVisitor for Counter {
    fn on_event(&mut self, _: BencEvent<'_>, _: Range<usize>) -> Result<(), CodecError> {
        self.0 += 1;
        Ok(())
    }
}

/// A list holding `ints` integers: `ints + 1` nodes.
fn list_of(ints: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(ints * 3 + 2);
    v.push(b'l');
    for _ in 0..ints {
        v.extend_from_slice(b"i1e");
    }
    v.push(b'e');
    v
}

#[test]
fn caps_have_expected_values() {
    assert_eq!(MAX_NODES_NETWORK, 65_536);
    assert_eq!(MAX_NODES_LOCAL, 2_000_000);
}

#[test]
fn network_cap_boundary() {
    let at = list_of(MAX_NODES_NETWORK - 1);
    assert!(decode_budget(&at, 8, MAX_NODES_NETWORK).is_ok());
    let below = list_of(MAX_NODES_NETWORK - 2);
    assert!(decode_budget(&below, 8, MAX_NODES_NETWORK).is_ok());
    let over = list_of(MAX_NODES_NETWORK);
    assert!(matches!(
        decode_budget(&over, 8, MAX_NODES_NETWORK),
        Err(CodecError::TooLarge { max: 65_536 })
    ));
}

#[test]
fn local_cap_boundary() {
    let at = list_of(MAX_NODES_LOCAL - 1);
    assert!(decode_budget(&at, 8, MAX_NODES_LOCAL).is_ok());
    let over = list_of(MAX_NODES_LOCAL);
    assert!(matches!(
        decode_budget(&over, 8, MAX_NODES_LOCAL),
        Err(CodecError::TooLarge { max: 2_000_000 })
    ));
}

#[test]
fn stream_budget_fails_fast() {
    let over = list_of(MAX_NODES_NETWORK + 1_000);
    let mut counter = Counter(0);
    let res = decode_stream_budget(&over, 8, MAX_NODES_NETWORK, &mut counter);
    assert!(matches!(res, Err(CodecError::TooLarge { .. })));
    assert!(counter.0 <= MAX_NODES_NETWORK + 1, "visited {}", counter.0);

    let at = list_of(MAX_NODES_NETWORK - 1);
    let mut ok = Counter(0);
    assert!(decode_stream_budget(&at, 8, MAX_NODES_NETWORK, &mut ok).is_ok());
    assert_eq!(ok.0, MAX_NODES_NETWORK + 1);
}
