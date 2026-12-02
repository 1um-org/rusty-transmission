#![no_main]
#![forbid(unsafe_code)]

use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;
use tr_codec::wire::bt_msg::validate_len;
use tr_codec::wire::ltep::{LtepExtIds, LtepHandshake, PexPeer, UtMetadata, UtPex, MAX_PEX_PEERS};
use tr_codec::wire::{
    BtMsgId, MAX_LTEP_FRAME_LEN, MAX_METADATA_SIZE, METADATA_PIECE_SIZE, UT_METADATA_ID, UT_PEX_ID,
};
use tr_codec::{CodecError, SocketAddr4, SocketAddr6};

#[derive(Arbitrary)]
struct Sample<'a> {
    use_pex: bool,
    use_metadata: bool,
    flag: u8,
    port: u16,
    seed: u16,
    count: u8,
    data: &'a [u8],
}

fuzz_target!(|bytes: &[u8]| {
    check_raw(bytes);
    let Ok(input) = Sample::arbitrary(&mut Unstructured::new(bytes)) else {
        return;
    };
    check_handshake(&input);
    check_pex(&input);
    check_metadata(&input);
    let cap = MAX_LTEP_FRAME_LEN as u32;
    require(validate_len(BtMsgId::Ltep, cap, None).is_ok());
    require(
        validate_len(BtMsgId::Ltep, cap + 1, None)
            == Err(CodecError::TooLarge {
                max: MAX_LTEP_FRAME_LEN,
            }),
    );
});

fn check_handshake(input: &Sample<'_>) {
    let port = input.port.max(1);
    let handshake = LtepHandshake {
        listen_port: Some(port),
        reqq: Some(u32::from(input.seed).max(1)),
        ipv4: Some([192, 0, 2, input.flag]),
        metadata_size: Some(MAX_METADATA_SIZE),
        upload_only: Some(input.flag & 1 == 1),
        ..LtepHandshake::default()
    };
    let Ok(encoded) = handshake.encode(input.use_metadata, input.use_pex) else {
        std::process::abort();
    };
    let expected = LtepHandshake {
        metadata_size: input.use_metadata.then_some(MAX_METADATA_SIZE),
        extensions: LtepExtIds {
            ut_pex: input.use_pex.then_some(UT_PEX_ID),
            ut_metadata: input.use_metadata.then_some(UT_METADATA_ID),
            ut_holepunch: None,
        },
        ..handshake
    };
    require(LtepHandshake::decode(&encoded) == Ok(expected));
    let above_cap = LtepHandshake {
        metadata_size: Some(MAX_METADATA_SIZE + 1),
        ..LtepHandshake::default()
    };
    require(
        above_cap.encode(true, false)
            == Err(CodecError::TooLarge {
                max: MAX_METADATA_SIZE,
            }),
    );
}

fn check_pex(input: &Sample<'_>) {
    let count = usize::from(input.count) % (MAX_PEX_PEERS + 6);
    let added = (0..count)
        .map(|i| PexPeer {
            addr: SocketAddr4 {
                ip: [192, 0, 2, i as u8],
                port: input.port,
            },
            flags: input.flag.wrapping_add(i as u8),
        })
        .collect();
    let added6 = (0..count)
        .map(|i| PexPeer {
            addr: SocketAddr6 {
                ip: (0x2001_0db8_u128 << 96 | i as u128).to_be_bytes(),
                port: input.port,
            },
            flags: input.flag.wrapping_sub(i as u8),
        })
        .collect();
    let mut pex = UtPex {
        added,
        added6,
        ..UtPex::default()
    };
    let packet = pex.encode();
    pex.added.truncate(MAX_PEX_PEERS);
    pex.added6.truncate(MAX_PEX_PEERS);
    require(UtPex::decode(&packet) == Ok(pex));
}

fn check_metadata(input: &Sample<'_>) {
    let piece = usize::from(input.seed) % (MAX_METADATA_SIZE / METADATA_PIECE_SIZE);
    let piece = piece as u32;
    roundtrip(UtMetadata::Request { piece });
    roundtrip(UtMetadata::Reject { piece });
    if let Some(block) = input
        .data
        .get(..input.data.len().min(METADATA_PIECE_SIZE))
        .filter(|data| !data.is_empty())
    {
        roundtrip(UtMetadata::Data {
            piece,
            total_size: MAX_METADATA_SIZE,
            data: block,
        });
    }
}

fn roundtrip(message: UtMetadata<'_>) {
    let mut encoded = Vec::new();
    require(message.encode(&mut encoded).is_ok());
    require(UtMetadata::decode(&encoded) == Ok(message));
}

fn check_raw(bytes: &[u8]) {
    let bytes = bytes
        .get(..bytes.len().min(MAX_LTEP_FRAME_LEN + 1))
        .unwrap_or_default();
    let _ = std::hint::black_box(LtepHandshake::decode(bytes));
    let _ = std::hint::black_box(UtPex::decode(bytes));
    let _ = std::hint::black_box(UtMetadata::decode(bytes));
}

fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
