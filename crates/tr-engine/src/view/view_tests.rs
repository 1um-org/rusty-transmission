#![forbid(unsafe_code)]

use std::error::Error;
use std::io;
use std::path::Path;

use tr_codec::InfoHash;
use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceList, TorrentFile, TorrentMetainfo};
use tr_codec::rpc_types::TORRENT_GET_FIELDS;

use crate::torrent::limits::SessionLimitValues;
use crate::torrent::queue::QueueConfig;
use crate::torrent::state::TorrentEntry;
use crate::torrent::{Torrent, TorrentId};

use super::torrent_scalars::{TorrentMetrics, TorrentView};
use super::{
    TorrentGetFormat, TorrentGetId, TorrentGetIds, TorrentGetMode, TorrentGetReq, ViewCursor,
    torrent_get_page,
};

#[path = "view_session_tests.rs"]
mod session_tests;
#[path = "view_torrent_tests.rs"]
mod torrent_tests;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn fixture(id: u32, changed: i64) -> TestResult<TorrentEntry> {
    let name = format!("fixture-{id}");
    let mut announces = AnnounceList::new();
    assert!(announces.add("http://tracker.example.com/announce", 0));
    assert!(announces.add("http://tracker.example.net/announce", 1));
    let files = [
        TorrentFile {
            path: "root/report.txt".into(),
            length: 8_192,
            begin_piece: 0,
            end_piece: 1,
            is_pad: false,
        },
        TorrentFile {
            path: "root/video.mp4".into(),
            length: 16_384,
            begin_piece: 0,
            end_piece: 2,
            is_pad: false,
        },
    ];
    let torrent = Torrent::from_metainfo(
        TorrentId(u64::from(id)),
        TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([id as u8; 20])),
            name,
            piece_size: 16_384,
            piece_count: 2,
            total_size: 24_576,
            files: files.into(),
            announce_list: announces,
            webseeds: vec!["https://webseed.example.com/".into()],
            ..TorrentMetainfo::default()
        },
    )?;
    let mut entry = TorrentEntry::new(torrent, "/downloads".into(), None, 100);
    entry.mark_edited(changed);
    entry.torrent.completed_blocks.set(0, true);
    entry.torrent.checked_pieces.set(0, true);
    entry.resume.dnd = vec![false, true];
    entry.resume.file_priorities = vec![-1, 1];
    entry.resume.uploaded = Some(32_768);
    Ok(entry)
}

const QUEUE: QueueConfig = QueueConfig {
    download_queue_enabled: true,
    download_queue_size: 5,
    seed_queue_enabled: false,
    seed_queue_size: 10,
    queue_stalled_enabled: true,
    queue_stalled_minutes: 30,
};

fn view(entry: &TorrentEntry) -> TorrentView<'_> {
    TorrentView {
        entry,
        queue: &QUEUE,
        limit_defaults: SessionLimitValues::default(),
        torrent_dir: Path::new("/config/torrents"),
        metrics: TorrentMetrics::default(),
    }
}

fn ids(rows: &[Value]) -> Vec<u64> {
    rows.iter()
        .filter_map(|row| row.get("id").and_then(Value::as_u64))
        .collect()
}

#[test]
fn recently_active_row_selection_and_bare_string_removals_match_upstream() -> TestResult {
    let fresh = fixture(1, 141)?;
    let boundary = fixture(2, 140)?;
    let expired = fixture(3, 139)?;
    let snapshots = [view(&fresh), view(&boundary), view(&expired)];
    let removals = [(8, 141), (6, 139), (9, 140), (8, 160)];
    let mut request = TorrentGetReq {
        ids: TorrentGetIds::RecentlyActive,
        fields: vec!["id".into()],
        format: TorrentGetFormat::Object,
    };
    let mut cursor = ViewCursor::new(&request);
    let result = cursor
        .accept(torrent_get_page(
            &request,
            cursor.mode(),
            200,
            &snapshots,
            &removals,
        )?)?
        .ok_or_else(|| io::Error::other("incomplete recent result"))?;
    assert_eq!(result.removed, Some(vec![8, 9]));
    assert_eq!(
        ids(result
            .torrents
            .as_array()
            .ok_or_else(|| io::Error::other("expected rows"))?),
        vec![1]
    );

    request.ids = TorrentGetIds::Selected(vec![
        TorrentGetId::Id(2),
        TorrentGetId::RecentlyActive,
        TorrentGetId::Hash(expired.torrent.info_hash),
        TorrentGetId::Id(1),
    ]);
    let mut cursor = ViewCursor::new(&request);
    let result = cursor
        .accept(torrent_get_page(
            &request,
            cursor.mode(),
            200,
            &snapshots,
            &removals,
        )?)?
        .ok_or_else(|| io::Error::other("incomplete array result"))?;
    assert_eq!(result.removed, None);
    assert_eq!(
        ids(result
            .torrents
            .as_array()
            .ok_or_else(|| io::Error::other("expected rows"))?),
        vec![2, 1, 3, 1]
    );

    request.fields.clear();
    assert!(
        matches!(torrent_get_page(&request, cursor.mode(), 200, &snapshots, &removals),
        Err(tr_codec::CodecError::Invalid(message)) if message == "no fields specified")
    );
    Ok(())
}

#[test]
fn cursor_pages_one_selection_by_id() -> TestResult {
    let entries = (1..=65)
        .map(|id| fixture(id, 190))
        .collect::<TestResult<Vec<_>>>()?;
    let snapshots: Vec<_> = entries.iter().map(view).collect();
    let request = TorrentGetReq {
        ids: TorrentGetIds::RecentlyActive,
        fields: vec!["id".into(), "name".into()],
        format: TorrentGetFormat::Table,
    };
    let mut cursor = ViewCursor::new(&request);
    assert_eq!(cursor.mode(), TorrentGetMode::First);
    let page = torrent_get_page(&request, cursor.mode(), 200, &snapshots, &[(90, 170)])?;
    assert_eq!((page.rows.len(), page.rest.len()), (32, 33));
    assert!(cursor.accept(page)?.is_none());
    let mut result = None;
    for want in [32, 1] {
        let page = torrent_get_page(&request, cursor.mode(), 200, &snapshots, &[(91, 170)])?;
        assert_eq!(page.rows.len(), want);
        assert!(page.fields.is_empty() && page.removed.is_empty());
        result = cursor.accept(page)?;
    }
    let result = result.ok_or_else(|| io::Error::other("incomplete result"))?;
    assert_eq!(result.removed, Some(vec![90]));
    assert_eq!(result.torrents.as_array().map(Vec::len), Some(66));
    Ok(())
}

#[test]
fn chunks_match_full_projection_at_page_boundaries() -> TestResult {
    let entries = (1..=65)
        .map(|id| fixture(id, 190))
        .collect::<TestResult<Vec<_>>>()?;
    let snapshots: Vec<_> = entries.iter().map(view).collect();
    let removals = [(90, 170)];
    for count in [0, 1, 31, 32, 33, 65] {
        let snapshots = snapshots.get(..count).ok_or("unexpected fixture size")?;
        for format in [TorrentGetFormat::Object, TorrentGetFormat::Table] {
            for ids in [
                TorrentGetIds::RecentlyActive,
                TorrentGetIds::Selected(vec![
                    TorrentGetId::Id(3),
                    TorrentGetId::RecentlyActive,
                    TorrentGetId::Hash(InfoHash::from_bytes([3; 20])),
                    TorrentGetId::Id(99),
                ]),
            ] {
                let request = TorrentGetReq {
                    fields: TORRENT_GET_FIELDS.map(str::to_owned).into(),
                    format,
                    ids,
                };
                let full = torrent_get_page(
                    &request,
                    TorrentGetMode::SyncSnapshot,
                    200,
                    snapshots,
                    &removals,
                )?;
                let mut expected = full.rows;
                if format == TorrentGetFormat::Table {
                    expected.insert(0, Value::from(full.fields));
                }
                let mut cursor = ViewCursor::new(&request);
                let result = loop {
                    let page =
                        torrent_get_page(&request, cursor.mode(), 200, snapshots, &removals)?;
                    if let Some(result) = cursor.accept(page)? {
                        break result;
                    }
                };
                assert_eq!(result.torrents, Value::Array(expected));
                assert_eq!(
                    result.removed,
                    (request.ids == TorrentGetIds::RecentlyActive).then_some(full.removed)
                );
            }
        }
    }
    Ok(())
}
