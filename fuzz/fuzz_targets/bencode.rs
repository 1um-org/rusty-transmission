#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use tr_codec::bencode::{
    decode, decode_prefix, encode, MAX_DEPTH_DEFAULT, MAX_DEPTH_METAINFO, MAX_DEPTH_TRACKER,
};
use tr_codec::CodecError;

fuzz_target!(|input: &[u8]| {
    for depth in [MAX_DEPTH_DEFAULT, MAX_DEPTH_METAINFO, MAX_DEPTH_TRACKER] {
        check(input, depth);
    }
});

fn check(input: &[u8], depth: usize) {
    let parsed = decode_prefix(input, depth);
    let full = decode(input, depth);
    let (value, consumed) = match parsed {
        Ok(pair) => pair,
        Err(error) => {
            require(full == Err(error));
            return;
        }
    };

    let Some(prefix) = input.get(..consumed).filter(|prefix| !prefix.is_empty()) else {
        std::process::abort();
    };
    if consumed == input.len() {
        require(matches!(full, Ok(decoded) if decoded == value));
    } else {
        require(
            full == Err(CodecError::TrailingBytes {
                count: input.len() - consumed,
            }),
        );
        require(matches!(decode(prefix, depth), Ok(decoded) if decoded == value));
    }

    let canonical = encode(&value);
    require(matches!(
        decode_prefix(&canonical, depth),
        Ok((decoded, count)) if count == canonical.len() && decoded == value
    ));
    require(matches!(
        decode(&canonical, depth),
        Ok(decoded) if decoded == value && encode(&decoded) == canonical
    ));
}

/// A violated property must stop the harness even in release builds.
fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
