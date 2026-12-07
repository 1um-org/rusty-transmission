#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use tr_codec::bitfield::Bitfield;
use tr_codec::resume::{
    decode, decode_fields, encode, fields, ResumeData, ResumePeer4, ResumeShape,
};
use tr_codec::{SocketAddr4, Style};

const MAX_RAW_RESUME: usize = 1_048_576;

fuzz_target!(|input: &[u8]| {
    let raw = input
        .get(..input.len().min(MAX_RAW_RESUME))
        .unwrap_or_default();
    if !check_raw(raw) {
        std::process::abort();
    }
    if let Some(&[pieces, mask, counter, peers]) = input.first_chunk::<4>() {
        if !check(pieces, mask, counter, peers) {
            std::process::abort();
        }
    }
});

fn check_raw(data: &[u8]) -> bool {
    let shape = Some(ResumeShape {
        file_sizes: &[16_384, 0, 1],
        piece_count: 2,
        block_count: 2,
    });
    let selected = decode_fields(data, shape, fields::RUN | fields::UPLOADED);
    let Ok(full) = decode(data, shape) else {
        return true;
    };
    let progress_ok = full.fields_loaded & fields::PROGRESS == 0
        || (full.mtimes.len() == 3
            && full.blocks.as_ref().is_none_or(|blocks| blocks.size() == 2)
            && full.pieces.as_ref().is_none_or(|pieces| pieces.size() == 2));
    progress_ok
        && matches!(selected, Ok(value) if value.paused == full.paused
        && value.uploaded == full.uploaded
        && value.fields_loaded & !(fields::RUN | fields::UPLOADED) == 0)
}

fn check(count: u8, mask: u8, counter: u8, peers: u8) -> bool {
    let count = u32::from(count % 8) + 1;
    let sizes = [16_384 * u64::from(count), 0, 1];
    let shape = Some(ResumeShape {
        file_sizes: &sizes,
        piece_count: count + 1,
        block_count: count + 1,
    });
    let mut blocks = Bitfield::new((count + 1) as usize);
    for bit in 0..blocks.size() {
        blocks.set(bit, mask.rotate_right(bit as u32) & 1 != 0);
    }
    let paused = mask & 1 != 0;
    let uploaded = u64::from(counter) * 1000;
    let peer_count = if peers == 200 { 200 } else { peers % 9 };
    let peers: Vec<_> = (0..peer_count)
        .map(|index| ResumePeer4 {
            addr: SocketAddr4 {
                ip: [192, 0, 2, index + 1],
                port: 6000 + u16::from(index),
            },
            flags: index & 1,
        })
        .collect();
    // Legacy lists can omit zero-length files.
    let source = ResumeData {
        uploaded: Some(uploaded),
        paused: Some(paused),
        corrupt: Some(0),
        blocks: Some(blocks.clone()),
        mtimes: vec![i64::from(counter), 81],
        dnd: vec![true, true],
        file_priorities: vec![1, -1],
        peers_v4: peers.clone(),
        ..ResumeData::default()
    };
    [Style::Tr4, Style::Tr5].into_iter().all(|style| {
        let bytes = encode(&source, style);
        let Ok(result) = decode(&bytes, shape) else {
            return false;
        };
        let Ok(selected) = decode_fields(&bytes, shape, fields::RUN | fields::UPLOADED) else {
            return false;
        };
        result.paused == Some(paused)
            && result.uploaded == Some(uploaded)
            && result.corrupt == Some(0)
            && result.dnd == [true, false, true]
            && result.file_priorities == [1, 0, -1]
            && result.mtimes == [i64::from(counter), 0, 81]
            && result.blocks.as_ref().is_some_and(|recorded| {
                recorded.size() == blocks.size() && recorded.raw() == blocks.raw()
            })
            && result.peers_v4 == peers
            && selected.fields_loaded == (fields::RUN | fields::UPLOADED)
            && selected.paused == Some(paused)
            && selected.uploaded == Some(uploaded)
            && selected.blocks.is_none()
            && decode(&encode(&result, style), shape) == Ok(result)
    })
}
