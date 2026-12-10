#![forbid(unsafe_code)]

#[path = "hardening_chaos/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

#[path = "opt_benchmarks/codec_view.rs"]
mod codec_view;
#[path = "opt_benchmarks/session_disk.rs"]
mod session_disk;
#[path = "opt_benchmarks/wire_net.rs"]
mod wire_net;

use std::time::Duration;

use tr_codec::{
    InfoHash,
    metainfo::{TorrentFile, TorrentMetainfo},
};
use tr_engine::torrent::{Torrent, TorrentId, lifecycle::AddTorrentParams, state::TorrentEntry};

use common::TestResult;

const BUDGET: Duration = Duration::from_secs(10);

fn hash(n: u32) -> InfoHash {
    let mut b = [0u8; 20];
    if let Some(h) = b.get_mut(..4) {
        h.copy_from_slice(&n.to_be_bytes());
    }
    InfoHash::from_bytes(b)
}

fn meta(n: u32, files: usize, piece_size: u32, total_size: u64) -> TorrentMetainfo {
    let f = (0..files)
        .map(|i| TorrentFile {
            path: format!("f{i}.bin"),
            length: total_size / files as u64,
            begin_piece: 0,
            end_piece: 0,
            is_pad: false,
        })
        .collect();
    TorrentMetainfo {
        info_hash: Some(hash(n)),
        name: format!("t-{n}"),
        piece_size,
        total_size,
        files: f,
        ..Default::default()
    }
}

fn entry(n: u32) -> TestResult<TorrentEntry> {
    Ok(TorrentEntry::new(
        Torrent::from_metainfo(TorrentId(u64::from(n) + 1), meta(n, 2, 16_384, 3_276_800))?,
        "/dl".into(),
        None,
        1,
    ))
}

fn add_params(n: u32, m: TorrentMetainfo) -> AddTorrentParams<'static> {
    AddTorrentParams {
        info_hash: hash(n),
        metainfo: Some(m),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: "/dl".into(),
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(false),
    }
}
