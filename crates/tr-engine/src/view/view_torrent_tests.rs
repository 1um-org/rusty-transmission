#![forbid(unsafe_code)]

use std::io;

use tr_codec::json::Value;
use tr_codec::rpc_types::TORRENT_GET_FIELDS;
use tr_codec::wire::handshake_frame::BtHandshakeFlags;
use tr_codec::{InfoHash, PeerId};

use crate::peer::wire::PeerWire;
use crate::peer::{PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, TransportKind};
use crate::torrent::peers_stats::{
    EtaEstimate, EtaValue, PeerSourceCounts, SwarmStats, TrackerAttempt, TrackerOperationStats,
    TrackerState, TrackerTierStats,
};
use crate::torrent::state::TorrentEntry;
use crate::torrent::{Torrent, TorrentId, TorrentState};
use crate::view::torrent_nested::PeerView;
use crate::view::torrent_scalars::TrackerError;
use crate::view::{TorrentGetFormat, TorrentGetMode, TorrentGetReq, ViewCursor, torrent_get_page};

use super::{TestResult, fixture, view};

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one scenario test checks all aligned torrent object and table fields"
)]
fn full_torrent_object_and_table_have_all_eighty_aligned_fields() -> TestResult {
    let mut entry = fixture(7, 180)?;
    entry.torrent.state = TorrentState::Running;
    entry.resume.filenames = vec!["root/renamed.txt".into()];
    let wire = PeerWire::new(false, BtHandshakeFlags::default(), 0);
    let peers = [PeerView {
        connection: PeerConnection {
            id: PeerConnectionId(20),
            torrent: entry.torrent.id,
            addr: PeerAddr::new("[::1]:51413".parse()?)?,
            transport: TransportKind::Utp,
            direction: PeerDirection::Inbound,
            source: crate::peer::PeerSource::Incoming,
        },
        wire: &wire,
        peer_id: PeerId::from_bytes([1; 20]),
        client_name: "fixture",
        flag_str: "IT",
        progress: f64::INFINITY,
        encrypted: true,
        downloading_from: true,
        uploading_to: false,
        rate_to_client: 456,
        rate_to_peer: 0,
        bytes_to_peer: 5,
        bytes_to_client: 999,
    }];
    let tracker_id = entry
        .torrent
        .metainfo
        .as_ref()
        .and_then(|meta| meta.announce_list.entries().first())
        .map(|tracker| tracker.id)
        .ok_or_else(|| io::Error::other("missing fixture tracker"))?;
    let trackers = [TrackerTierStats {
        id: tracker_id,
        tier: 0,
        announce_url: "http://tracker.example.com/announce".into(),
        scrape_url: "http://tracker.example.com/scrape".into(),
        host_and_port: "tracker.example.com:80".into(),
        sitename: "example".into(),
        announce: TrackerOperationStats {
            state: TrackerState::Waiting,
            next_at: Some(231),
            last: Some(TrackerAttempt {
                started_at: 210,
                finished_at: 220,
                result: "Success".into(),
                succeeded: true,
                timed_out: false,
            }),
        },
        peers_in_last_announce: Some(12),
        seeders: Some(3),
        ..TrackerTierStats::default()
    }];
    let mut torrent = view(&entry);
    torrent.metrics.peers = &peers;
    torrent.metrics.tracker_stats = &trackers;
    torrent.metrics.availability = &[3, 4];
    torrent.metrics.swarm = SwarmStats {
        peers_connected: 1,
        peers_sending_to_us: 1,
        peers_from: PeerSourceCounts {
            resume: 1,
            ..Default::default()
        },
        ..SwarmStats::default()
    };
    torrent.metrics.error = TrackerError::Warning("fixture warning");
    torrent.metrics.eta = EtaEstimate {
        eta: EtaValue::Unknown,
        eta_idle: EtaValue::NotAvailable,
    };
    torrent.metrics.recheck_progress = f64::NAN;
    let snapshots = [torrent];
    let mut request = TorrentGetReq {
        fields: TORRENT_GET_FIELDS
            .iter()
            .rev()
            .map(|field| (*field).to_owned())
            .collect(),
        ..TorrentGetReq::default()
    };
    request.fields.push("unrecognized_field".into());
    let page = torrent_get_page(&request, TorrentGetMode::SyncSnapshot, 200, &snapshots, &[])?;
    let row = page
        .rows
        .first()
        .ok_or_else(|| io::Error::other("missing projected object"))?;
    assert_eq!(row.as_object().map(|map| map.len()), Some(80));
    for field in TORRENT_GET_FIELDS {
        assert!(row.get(field).is_some(), "{field}");
    }
    let number = |key| row.get(key).and_then(Value::as_i64);
    assert_eq!(number("error"), Some(1));
    assert_eq!(number("eta"), Some(-2));
    assert_eq!(number("eta_idle"), Some(-1));
    assert_eq!(number("status"), Some(6));
    assert_eq!(number("seconds_downloading"), Some(0));
    assert_eq!(number("have_valid"), Some(16_384));
    assert_eq!(number("have_unchecked"), Some(0));
    assert_eq!(number("left_until_done"), Some(0));
    assert_eq!(number("size_when_done"), Some(16_384));
    assert_eq!(row.get("pieces").and_then(Value::as_str), Some("gA=="));
    assert_eq!(row.get("availability"), Some(&Value::from(vec![-1, 4])));
    assert_eq!(
        row.get("bytes_completed"),
        Some(&Value::from(vec![8_192, 8_192]))
    );
    assert_eq!(row.get("filename"), None);
    assert_eq!(row.get("upload_ratio").and_then(Value::as_f64), Some(2.0));
    assert_eq!(row.get("recheck_progress"), Some(&Value::Null));
    assert_eq!(
        row.get("primary_mime_type").and_then(Value::as_str),
        Some("video/mp4")
    );
    assert_eq!(row.get("wanted"), Some(&Value::from(vec![true, false])));
    assert_eq!(row.get("priorities"), Some(&Value::from(vec![-1, 1])));
    assert_eq!(
        row.get("tracker_list").and_then(Value::as_str),
        Some("http://tracker.example.com/announce\n\nhttp://tracker.example.net/announce\n")
    );
    for (pointer, len) in [
        ("/files/0", 5),
        ("/file_stats/0", 3),
        ("/peers_from", 7),
        ("/peers/0", 19),
        ("/trackers/0", 5),
        ("/tracker_stats/0", 28),
        ("/tracker_stats/1", 28),
    ] {
        assert_eq!(
            row.pointer(pointer)
                .and_then(Value::as_object)
                .map(|map| map.len()),
            Some(len),
            "{pointer}"
        );
    }
    for (pointer, value) in [
        ("/files/0/name", "root/renamed.txt".into()),
        ("/files/1/end_piece", 2.into()),
        ("/files/1/bytes_completed", 8_192.into()),
        ("/file_stats/1/wanted", false.into()),
        ("/peers_from/from_cache", 1.into()),
        ("/peers/0/address", "::1".into()),
        ("/peers/0/is_utp", true.into()),
        ("/peers/0/peer_id", "AQEBAQEBAQEBAQEBAQEBAQEBAQE=".into()),
        ("/peers/0/progress", Value::Null),
        ("/tracker_stats/0/last_announce_peer_count", 12.into()),
        ("/tracker_stats/0/next_announce_time", 231.into()),
        ("/tracker_stats/0/has_announced", true.into()),
        ("/tracker_stats/1/download_count", (-1).into()),
    ] {
        assert_eq!(row.pointer(pointer), Some(&value), "{pointer}");
    }

    request.format = TorrentGetFormat::Table;
    let mut cursor = ViewCursor::new(&request);
    let table = cursor
        .accept(torrent_get_page(
            &request,
            cursor.mode(),
            200,
            &snapshots,
            &[],
        )?)?
        .ok_or_else(|| io::Error::other("incomplete table"))?;
    let table = table
        .torrents
        .as_array()
        .ok_or_else(|| io::Error::other("expected table"))?;
    let [head, data] = table.as_slice() else {
        return Err(io::Error::other("expected header and row").into());
    };
    let header = head
        .as_array()
        .ok_or_else(|| io::Error::other("expected columns"))?;
    let data = data
        .as_array()
        .ok_or_else(|| io::Error::other("expected data row"))?;
    assert_eq!(header.len(), 80);
    assert_eq!(data.len(), 80);
    for ((column, cell), expected) in header.iter().zip(data).zip(TORRENT_GET_FIELDS.iter().rev()) {
        assert_eq!(column.as_str(), Some(*expected));
        assert_eq!(Some(cell), row.get(expected), "{expected}");
    }
    Ok(())
}

#[test]
fn incomplete_metadata_uses_numeric_sentinels_and_local_errors_take_precedence() -> TestResult {
    let torrent = Torrent::from_magnet(TorrentId(2), InfoHash::from_bytes([0x22; 20]));
    let mut entry = TorrentEntry::new(torrent, "/downloads".into(), None, 100);
    let fields = [
        "error",
        "error_string",
        "eta",
        "eta_idle",
        "upload_ratio",
        "pieces",
        "filename",
    ];
    let request = TorrentGetReq {
        fields: fields.into_iter().map(str::to_owned).collect(),
        ..TorrentGetReq::default()
    };
    let project = |snapshot: crate::view::torrent_scalars::TorrentView<'_>| {
        torrent_get_page(
            &request,
            TorrentGetMode::SyncSnapshot,
            200,
            &[snapshot],
            &[],
        )
    };
    let mut snapshot = view(&entry);
    snapshot.metrics.error = TrackerError::Error("tracker failed");
    let page = project(snapshot)?;
    let row = page.rows.first().ok_or("missing magnet row")?;
    assert_eq!(row.get("upload_ratio"), Some(&(-1).into()));
    assert_eq!(row.get("error"), Some(&2.into()));
    assert_eq!(row.get("error_string"), Some(&"tracker failed".into()));
    assert_eq!(row.get("pieces"), Some(&"".into()));
    assert_eq!(row.get("eta"), Some(&(-1).into()));
    entry.resume.uploaded = Some(15);
    entry.flags.local_error = Some("disk failed".into());
    let mut snapshot = view(&entry);
    snapshot.metrics.error = TrackerError::Warning("tracker warning");
    let page = project(snapshot)?;
    let row = page.rows.first().ok_or("missing magnet row")?;
    assert_eq!(row.get("upload_ratio"), Some(&(-2).into()));
    assert_eq!(row.get("error"), Some(&3.into()));
    assert_eq!(row.get("error_string"), Some(&"disk failed".into()));
    Ok(())
}

#[test]
fn backup_tracker_zeroes_last_scrape_start_time() -> TestResult {
    let torrent = Torrent::from_magnet(TorrentId(9), InfoHash::from_bytes([0x99; 20]));
    let entry = TorrentEntry::new(torrent, "/downloads".into(), None, 100);
    let scrape = TrackerOperationStats {
        last: Some(TrackerAttempt {
            started_at: 215,
            finished_at: 225,
            ..TrackerAttempt::default()
        }),
        ..TrackerOperationStats::default()
    };
    let trackers = [TrackerTierStats {
        backup: true,
        scrape,
        ..TrackerTierStats::default()
    }];
    let mut snapshot = view(&entry);
    snapshot.metrics.tracker_stats = &trackers;
    let req = TorrentGetReq {
        fields: vec!["tracker_stats".into()],
        ..TorrentGetReq::default()
    };
    let page = torrent_get_page(&req, TorrentGetMode::SyncSnapshot, 200, &[snapshot], &[])?;
    let row = page.rows.first().ok_or("missing row")?;
    let val = row.pointer("/tracker_stats/0/last_scrape_start_time");
    assert_eq!(val, Some(&0.into()));
    Ok(())
}
