//! F-05 (10 TiB resume round-trip) and F-06 (Tr4 table rows).

use serde_json::{Value, json};
use tr_codec::Style;
use tr_codec::bitfield::Bitfield;
use tr_codec::compat::{convert_incoming, convert_outgoing};
use tr_codec::resume::{ResumeData, ResumeShape, decode, encode};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TEN_TIB: u64 = 10 * 1024 * 1024 * 1024 * 1024;
const PIECES: u32 = 655_360;
const BLOCKS: u32 = 671_088_640;

fn shape(sizes: &[u64]) -> ResumeShape<'_> {
    ResumeShape {
        file_sizes: sizes,
        piece_count: PIECES,
        block_count: BLOCKS,
    }
}

fn roundtrip(data: &ResumeData, style: Style) -> Result<ResumeData, Box<dyn std::error::Error>> {
    let bytes = encode(data, style);
    let sizes = [TEN_TIB];
    Ok(decode(&bytes, Some(shape(&sizes)))?)
}

#[test]
fn f05_has_all_roundtrip_both_styles() -> TestResult {
    let mut pieces = Bitfield::new(PIECES as usize);
    pieces.set_has_all();
    let mut blocks = Bitfield::new(BLOCKS as usize);
    blocks.set_has_all();
    let data = ResumeData {
        pieces: Some(pieces),
        blocks: Some(blocks),
        mtimes: vec![1],
        ..ResumeData::default()
    };
    for style in [Style::Tr4, Style::Tr5] {
        let out = roundtrip(&data, style)?;
        let p = out.pieces.ok_or("pieces missing")?;
        let b = out.blocks.ok_or("blocks missing")?;
        assert!(p.has_all() && b.has_all(), "{style:?}");
        assert_eq!(p.count(), PIECES as usize);
        assert_eq!(b.count(), BLOCKS as usize);
    }
    Ok(())
}

#[test]
fn f05_sparse_pieces_roundtrip_both_styles() -> TestResult {
    let mut pieces = Bitfield::new(PIECES as usize);
    for i in (0..PIECES as usize).step_by(7) {
        pieces.set(i, true);
    }
    let mut blocks = Bitfield::new(BLOCKS as usize);
    blocks.set_has_none();
    let data = ResumeData {
        pieces: Some(pieces.clone()),
        blocks: Some(blocks),
        mtimes: vec![1],
        ..ResumeData::default()
    };
    for style in [Style::Tr4, Style::Tr5] {
        let out = roundtrip(&data, style)?;
        let p = out.pieces.ok_or("pieces missing")?;
        assert_eq!(p.size(), PIECES as usize);
        assert_eq!(p.count(), pieces.count());
        assert_eq!(p.raw(), pieces.raw());
        assert!(out.blocks.ok_or("blocks missing")?.has_none());
    }
    Ok(())
}

fn table(header: Value, row: Value) -> Value {
    json!({
        "result": "success",
        "arguments": {"torrents": [header, row.clone(), row]}
    })
}

fn check_table(style: Style, keys: &Value, expected_head: &Value) -> TestResult {
    for convert in [convert_outgoing, convert_incoming] {
        let mut v = table(keys.clone(), keys.clone());
        convert(&mut v, style);
        let torrents = v
            .pointer("/arguments/torrents")
            .or_else(|| v.pointer("/result/torrents"))
            .ok_or("no torrents")?;
        let rows = torrents.as_array().ok_or("not array")?;
        let mut it = rows.iter();
        let head = it.next().ok_or("no header")?;
        assert_eq!(head, expected_head, "{style:?} header");
        let mut count = 0;
        for data_row in it {
            assert_eq!(data_row, keys, "{style:?} data row");
            count += 1;
        }
        assert_eq!(count, 2, "{style:?} data row count");
    }
    Ok(())
}

#[test]
fn f06_tr4_table_rows_keep_key_like_values() -> TestResult {
    let snake = json!(["download_dir", "total_size", "name", "left_until_done"]);
    let camel = json!(["downloadDir", "totalSize", "name", "leftUntilDone"]);
    check_table(Style::Tr4, &snake, &camel)?;
    check_table(Style::Tr5, &camel, &snake)
}
