//! Iterative canonical Bencode encoder.

use super::BencValue;

enum EncodeStep<'a> {
    Value(&'a BencValue),
    Bytes(&'a [u8]),
    End,
}

/// Encodes `val` into a newly allocated canonical Bencode byte vector.
pub fn encode(val: &BencValue) -> Vec<u8> {
    let mut out = Vec::new();
    encode_into(val, &mut out);
    out
}

/// Appends the canonical Bencode encoding of `val` into `out` iteratively.
///
/// Dictionary keys are emitted in lexicographically sorted order as
/// guaranteed by [`std::collections::BTreeMap`].
pub fn encode_into(val: &BencValue, out: &mut Vec<u8>) {
    let mut stack = vec![EncodeStep::Value(val)];
    while let Some(step) = stack.pop() {
        match step {
            EncodeStep::End => out.push(b'e'),
            EncodeStep::Bytes(b) => push_bytes(out, b),
            EncodeStep::Value(v) => match v {
                BencValue::Int(n) => {
                    out.push(b'i');
                    push_i64(out, *n);
                    out.push(b'e');
                }
                BencValue::Bytes(b) => push_bytes(out, b),
                BencValue::List(items) => {
                    out.push(b'l');
                    stack.push(EncodeStep::End);
                    for item in items.iter().rev() {
                        stack.push(EncodeStep::Value(item));
                    }
                }
                BencValue::Dict(map) => {
                    out.push(b'd');
                    stack.push(EncodeStep::End);
                    for (k, v) in map.iter().rev() {
                        stack.push(EncodeStep::Value(v));
                        stack.push(EncodeStep::Bytes(k));
                    }
                }
            },
        }
    }
}

fn push_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    push_u64(out, bytes.len() as u64);
    out.push(b':');
    out.extend_from_slice(bytes);
}

fn push_i64(out: &mut Vec<u8>, n: i64) {
    if n < 0 {
        out.push(b'-');
    }
    push_u64(out, n.unsigned_abs());
}

fn push_u64(out: &mut Vec<u8>, mut n: u64) {
    if n == 0 {
        out.push(b'0');
        return;
    }
    let start = out.len();
    while n > 0 {
        out.push(b'0' + (n % 10) as u8);
        n /= 10;
    }
    if let Some(slice) = out.get_mut(start..) {
        slice.reverse();
    }
}
