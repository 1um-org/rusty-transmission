#![forbid(unsafe_code)]

use core::mem::size_of;
use std::error::Error;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::SocketAddr4;
use tr_codec::bitfield::Bitfield;
use tr_codec::compat::{Style, convert_incoming, convert_jsonrpc, convert_outgoing};
use tr_codec::metainfo::{AnnounceEntry, AnnounceList, MakemetaInput, makemeta, parse_torrent};
use tr_codec::resume::{self, ResumeData, ResumePeer4, ResumeShape, fields};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const BUDGET: Duration = Duration::from_secs(10);

/// OPT-S2: `AnnounceList` drops persistent `seen`/`siblings` indexes and parses 1k torrents fast.
#[test]
fn opt_s2_announce_list_compact_and_parse_budget() -> TestResult {
    assert!(
        size_of::<AnnounceList>() <= size_of::<Vec<AnnounceEntry>>(),
        "AnnounceList grew beyond single-Vec footprint: {}",
        size_of::<AnnounceList>()
    );
    let tiers = vec![
        vec![
            "https://t0.example.test:443/announce".to_owned(),
            "https://t0.example.test:443/announce".to_owned(),
            "udp://t1.example.test:6969/announce".to_owned(),
        ],
        vec![
            "http://t2.example.test:80/announce".to_owned(),
            "http://t3.example.test:80/announce".to_owned(),
            "http://t4.example.test:80/announce".to_owned(),
            "http://t5.example.test:80/announce".to_owned(),
            "http://t6.example.test:80/announce".to_owned(),
            "http://t7.example.test:80/announce".to_owned(),
        ],
    ];
    let mut list = AnnounceList::from_tiers(&tiers);
    assert_eq!(list.len(), 8);
    assert!(!list.add("https://t0.example.test:443/announce", 5));
    assert!(list.add("https://t0.example.test:8443/announce", 5));
    assert!(
        list.entries()
            .iter()
            .any(|e| e.announce.contains(":8443") && e.tier == 0)
    );
    assert!(list.add("https://t9.example.test:8080/announce", 5));
    assert_eq!(list.entries().last().map(|e| e.tier), Some(5));

    let torrent = makemeta(&MakemetaInput {
        name: "opt-s2",
        files: &[("payload.bin", 16_384)],
        piece_size: 16_384,
        piece_hashes: &[[7u8; 20]],
        announce_list: Some(&list),
        ..MakemetaInput::default()
    })?;
    let start = Instant::now();
    for _ in 0..1_000 {
        let parsed = parse_torrent(&torrent)?;
        assert_eq!(parsed.announce_list.len(), 10);
    }
    assert!(start.elapsed() < BUDGET, "parse took {:?}", start.elapsed());
    Ok(())
}

/// OPT-S4 (codec): single-pass streaming resume encode/decode & selective `decode_fields` budget.
#[test]
fn opt_s4_resume_single_pass_decode_and_selective_fields() -> TestResult {
    let mut pieces = Bitfield::new(2_000);
    pieces.set_span(0, 1_500, true);
    let mut blocks = Bitfield::new(2_000);
    blocks.set_span(0, 1_500, true);
    let peers_v4: Vec<ResumePeer4> = (0..200u32)
        .map(|i| ResumePeer4 {
            addr: SocketAddr4 {
                ip: [10, 0, (i / 200) as u8, (i % 200 + 1) as u8],
                port: 6881,
            },
            flags: 1,
        })
        .collect();
    let filenames: Vec<String> = (0..10).map(|i| format!("dir/file_{i}.bin")).collect();
    let sizes = [1_048_576u64; 10];
    let shape = ResumeShape {
        file_sizes: &sizes,
        piece_count: 2_000,
        block_count: 2_000,
    };
    let saved = ResumeData {
        downloaded: Some(123_456_789),
        uploaded: Some(987_654_321),
        paused: Some(false),
        pieces: Some(pieces),
        blocks: Some(blocks),
        mtimes: vec![1_700_000_000; 10],
        dnd: vec![false; 10],
        file_priorities: vec![0; 10],
        download_dir: Some("/downloads".to_owned()),
        filenames,
        peers_v4,
        ..ResumeData::default()
    };
    let encoded = resume::encode(&saved, Style::Tr5);
    let start = Instant::now();
    for _ in 0..500 {
        let full = resume::decode(&encoded, Some(shape))?;
        assert_eq!(full.peers_v4.len(), 200);
        assert_eq!(full.mtimes.len(), 10);
        let run_only =
            resume::decode_fields(&encoded, Some(shape), fields::RUN | fields::DOWNLOAD_DIR)?;
        assert_eq!(run_only.paused, Some(false));
        assert_eq!(run_only.download_dir.as_deref(), Some("/downloads"));
        assert!(run_only.peers_v4.is_empty());
        assert!(run_only.blocks.is_none());
    }
    assert!(
        start.elapsed() < BUDGET,
        "resume codec took {:?}",
        start.elapsed()
    );
    Ok(())
}

/// OPT-R2: `compat::convert_jsonrpc`/`convert_outgoing` reuses keys and skips unchanged map rebuilds.
#[test]
fn opt_r2_compat_convert_outgoing_and_noop_budget() -> TestResult {
    let files: Vec<Value> = (0..1_000)
        .map(|i| {
            json!({
                "name": format!("sub/item_{i}.bin"),
                "length": 1_048_576,
                "bytes_completed": 524_288
            })
        })
        .collect();
    let base = json!({
        "jsonrpc": "2.0",
        "id": 42,
        "result": {
            "torrents": [{
                "id": 1,
                "name": "large-pack",
                "download_dir": "/var/lib/transmission/downloads",
                "total_size": 1_048_576_000u64,
                "hash_string": "0123456789abcdef0123456789abcdef01234567",
                "files": files
            }]
        }
    });
    let start = Instant::now();
    for _ in 0..25 {
        let mut noop = base.clone();
        convert_outgoing(&mut noop, Style::Tr5);
        assert_eq!(noop, base);

        let tr4 = convert_jsonrpc(base.clone(), Style::Tr4)?;
        let tor4 = tr4
            .get("arguments")
            .and_then(|a| a.get("torrents"))
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .ok_or("missing converted tr4 torrent")?;
        assert!(tor4.get("downloadDir").is_some());
        assert!(tor4.get("totalSize").is_some());
        let first_file = tor4
            .get("files")
            .and_then(Value::as_array)
            .and_then(|f| f.first())
            .ok_or("missing tr4 file")?;
        assert!(first_file.get("bytesCompleted").is_some());

        let mut back = tr4;
        convert_incoming(&mut back, Style::Tr5);
        assert_eq!(back, base);
    }
    assert!(
        start.elapsed() < BUDGET,
        "compat took {:?}",
        start.elapsed()
    );
    Ok(())
}
