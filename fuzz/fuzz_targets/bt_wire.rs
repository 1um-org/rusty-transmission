#![no_main]
#![forbid(unsafe_code)]

use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;
use tr_codec::bitfield::Bitfield;
use tr_codec::wire::bt_msg::{decode_frame, encode, BtMsg, BLOCK_SIZE};
use tr_codec::wire::MAX_LTEP_FRAME_LEN;

const MAX_PIECES: usize = 517;

#[derive(Arbitrary)]
struct Sample<'a> {
    index: u32,
    offset: u16,
    port: u16,
    split: u16,
    piece_count: u16,
    data: &'a [u8],
}

fuzz_target!(|bytes: &[u8]| {
    check_raw(bytes);
    let Ok(input) = Sample::arbitrary(&mut Unstructured::new(bytes)) else {
        return;
    };
    let pieces = usize::from(input.piece_count) % MAX_PIECES + 1;
    let index = input.index % pieces as u32;
    let offset = u32::from(input.offset) % BLOCK_SIZE as u32;
    let capacity = BLOCK_SIZE - offset as usize;
    let Some(block) = input.data.get(..input.data.len().min(capacity)) else {
        std::process::abort();
    };
    let length = block.len().max(1) as u32;
    let flags: Vec<_> = (0..pieces)
        .map(|bit| {
            input
                .data
                .get(bit / 8)
                .is_some_and(|byte| byte & (0x80 >> (bit % 8)) != 0)
        })
        .collect();
    let mut field = Bitfield::new(pieces);
    require(field.set_from_bools(&flags).is_ok() && field.is_valid());
    let raw = field.raw();
    check_bitfield(&flags, &raw, usize::from(input.split));

    let messages = [
        BtMsg::KeepAlive,
        BtMsg::Choke,
        BtMsg::Unchoke,
        BtMsg::Interested,
        BtMsg::NotInterested,
        BtMsg::Have(index),
        BtMsg::Bitfield(&raw),
        BtMsg::Request {
            index,
            offset,
            length,
        },
        BtMsg::Cancel {
            index,
            offset,
            length,
        },
        BtMsg::DhtPort(input.port),
        BtMsg::FextSuggest(index),
        BtMsg::FextHaveAll,
        BtMsg::FextHaveNone,
        BtMsg::FextReject {
            index,
            offset,
            length,
        },
        BtMsg::FextAllowedFast(index),
    ];
    for message in messages {
        check_frame(message, pieces, usize::from(input.split));
    }
    if !block.is_empty() {
        check_frame(
            BtMsg::Piece {
                index,
                offset,
                block,
            },
            pieces,
            usize::from(input.split),
        );
    }
});

fn check_bitfield(flags: &[bool], raw: &[u8], split: usize) {
    let mut decoded = Bitfield::new(flags.len());
    require(decoded.set_raw(raw).is_ok() && decoded.is_valid());
    let split = split % (flags.len() + 1);
    let expected = flags.iter().filter(|&&value| value).count();
    require(decoded.count() == expected && decoded.raw() == raw);
    require(decoded.count_range(0, split) + decoded.count_range(split, flags.len()) == expected);
    require(
        flags
            .iter()
            .enumerate()
            .all(|(bit, &value)| decoded.test(bit) == value),
    );
}

fn check_frame(message: BtMsg<'_>, pieces: usize, split: usize) {
    let mut frame = Vec::new();
    require(encode(&message, &mut frame).is_ok() && !frame.is_empty());
    let end = frame.len();
    require(decode_frame(&frame, Some(pieces)) == Ok(Some((message, end))));
    if let Some(prefix) = frame.get(..split % end) {
        require(decode_frame(prefix, Some(pieces)) == Ok(None));
    }
    frame.extend_from_slice(&[0; 4]);
    require(decode_frame(&frame, Some(pieces)) == Ok(Some((message, end))));
}

fn check_raw(bytes: &[u8]) {
    let bytes = bytes
        .get(..bytes.len().min(MAX_LTEP_FRAME_LEN + 4))
        .unwrap_or_default();
    if let Ok(Some((message, consumed))) = decode_frame(bytes, None) {
        require(consumed >= 4 && consumed <= bytes.len());
        let mut canonical = Vec::new();
        require(encode(&message, &mut canonical).is_ok());
        require(bytes.get(..consumed) == Some(canonical.as_slice()));
    }

    let raw = bytes.get(..bytes.len().min(512)).unwrap_or_default();
    let mut field = Bitfield::new(raw.len() * 8);
    require(field.set_raw(raw).is_ok() && field.is_valid());
    require(field.raw() == raw);
}

fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
