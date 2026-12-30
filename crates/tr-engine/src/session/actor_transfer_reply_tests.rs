//! Failure and partial completion of peer-wire disk batches.

use super::*;
use crate::torrent::state::FileStamp;
use tokio::sync::oneshot;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn rejected_wire_job_reports_full_queue() -> TestResult {
    let done = WireDiskDone::receive(
        Err(PoolFull),
        mpsc::channel().1,
        vec![(TorrentId(1), Vec::new(), vec![0])],
        0,
    )
    .await;
    let (item, _) = done.results.first().ok_or("item")?;
    let err = item.pieces.as_ref().err().ok_or("queue error")?;
    assert!(err.to_string().contains(&PoolFull.to_string()), "{err}");
    Ok(())
}

#[tokio::test]
async fn lost_wire_batch_preserves_finished_move_before_same_id_loss() -> TestResult {
    let id = TorrentId(1);
    let stamp = FileStamp {
        ino: 1,
        len: 2,
        mtime: 3,
        mtime_nsec: 4,
    };
    let (tx, rx) = oneshot::channel();
    let data = bytes::Bytes::from(vec![1u8]);
    let finished = WireDiskItem {
        id,
        writes: vec![(0, data.clone())],
        pieces: Ok(Vec::new()),
        piece_hash_read_bytes: 0,
        moved_to: Some(Ok("done".into())),
        file_stamps: vec![(0, stamp)],
    };
    let (sent, received) = mpsc::channel();
    assert!(sent.send(finished).is_ok());
    drop(sent);
    drop(tx);
    let done = WireDiskDone::receive(
        Ok(rx),
        received,
        vec![(id, vec![(0, data)], vec![]), (id, Vec::new(), vec![0])],
        0,
    )
    .await;
    let mut results = done.results.into_iter();
    let (first, _) = results.next().ok_or("first")?;
    assert!(first.pieces.is_ok());
    assert!(first.writes.first().ok_or("block")?.1.is_unique());
    assert_eq!(first.moved_to.ok_or("move")??, std::path::Path::new("done"));
    assert_eq!(first.file_stamps, vec![(0, stamp)]);
    let (second, checks) = results.next().ok_or("second")?;
    assert!(second.pieces.is_err());
    assert_eq!(checks, vec![0]);
    assert!(results.next().is_none());
    Ok(())
}

#[tokio::test]
async fn wire_check_only_failure_invalidates_unchecked_blocks() -> TestResult {
    use crate::session::actor::actor_remove_tests::add_seeding;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    let (mut actor, tmp) = make_actor(&crate::seams::ManualClock::new(100), "wire-check")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    for failure in ["error", "lost", "rejected"] {
        let entries = &mut actor.inbox.state.torrents.torrents;
        let t = &mut entries.get_mut(&id).ok_or("torrent")?.torrent;
        t.completed_blocks.set(0, true);
        let (tx, rx) = oneshot::channel();
        let (sent, finished) = mpsc::channel();
        let reply = match failure {
            "error" => {
                let item = WireDiskItem {
                    id,
                    writes: Vec::new(),
                    pieces: Err(std::io::Error::other("check failed").into()),
                    piece_hash_read_bytes: 0,
                    moved_to: None,
                    file_stamps: vec![],
                };
                assert!(sent.send(item).is_ok());
                assert!(tx.send(DiskWorker::new()).is_ok());
                Ok(rx)
            }
            "lost" => {
                drop(tx);
                Ok(rx)
            }
            _ => Err(PoolFull),
        };
        drop(sent);
        let pending = vec![(id, Vec::new(), vec![0])];
        actor.finish_wire_disk(WireDiskDone::receive(reply, finished, pending, 0).await);
        let entry = actor
            .inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .ok_or("torrent")?;
        assert!(!entry.torrent.completed_blocks.test(0), "{failure}");
    }
    Ok(())
}

#[tokio::test]
async fn wire_batch_publishes_before_next_job() -> TestResult {
    use crate::disk::prealloc::Preallocation;
    use crate::session::actor::actor_verify::post::memleak_tests::Tmp;
    use crate::session::cmd_torrent::WireDiskJob;
    use crate::session::on_io::ReadyLayout;
    use tr_codec::geometry::{BlockInfo, FilePieceMap};

    let dir = Tmp(crate::seams::temp_root::unique_temp_root("wire-batch"));
    let blocks = BlockInfo::new(16_384, 16_384)?;
    let id = TorrentId(1);
    let writes = vec![(0, bytes::Bytes::from(vec![1; 16_384]))];
    let job = WireDiskJob {
        id,
        layout: Some(ReadyLayout {
            root_path: dir.0.clone(),
            file_pieces: FilePieceMap::from_file_sizes(&blocks, &[16_384])?,
            paths: vec!["f0".into()],
            preallocation: Preallocation::None,
            any_found: false,
            stamps: vec![None],
        }),
        layout_gen: 1,
        spec: None,
        check: None,
        blocks: Some(blocks),
        writes: writes.clone(),
        profile: crate::seams::PrivacyProfile::UpstreamCompat,
        complete_move: None,
    };
    let (tx, rx) = oneshot::channel();
    let (sent, finished) = mpsc::channel();
    let lost = std::iter::once_with(|| std::panic::resume_unwind(Box::new(())));
    let items = std::iter::once(job).chain(lost);
    let run = move || WireDiskJob::run_batch(items, DiskWorker::new(), sent);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).is_err());
    drop(tx);
    let pending = vec![(id, writes, vec![]), (TorrentId(2), vec![], vec![0])];
    let done = WireDiskDone::receive(Ok(rx), finished, pending, 0).await;
    let mut results = done.results.into_iter();
    results.next().ok_or("first")?.0.pieces?;
    let (second, _) = results.next().ok_or("second")?;
    assert_eq!(second.id, TorrentId(2));
    assert!(second.pieces.is_err());
    Ok(())
}
