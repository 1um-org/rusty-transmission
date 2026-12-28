#![forbid(unsafe_code)]

//! The final save still runs when a disk job outlives the shutdown grace period.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use bytes::Bytes;
use tokio::time::Instant;
use tr_codec::json::Value;
use tr_codec::resume::{ResumeShape, decode, resume_filename};

use super::{Dir, TestResult, actor, add_ctor, meta, recv_one};
use crate::disk::DiskJobKind;
use crate::seams::ManualClock;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::{Completion, VerifySlot};
use crate::session::on_io::on_block_received;
use crate::session::shutdown::shared_layouts;
use crate::torrent::TorrentId;

const BLOCK: usize = 16_384;

/// A running torrent with a layout; every block is received, only `cached` ones are in the cache.
async fn seeded(
    a: &mut SessionActor,
    dir: &Dir,
    tag: u8,
    (size, piece): (u64, u32),
    cached: &[u32],
) -> TestResult<(TorrentId, PathBuf)> {
    let downloads = dir.0.join(format!("downloads/{tag}"));
    fs::create_dir_all(&downloads)?;
    let m = meta(tag, &[size], piece);
    let id = add_ctor(a, m, &downloads.to_string_lossy(), None)?;
    let torrents = &mut a.inbox.state.torrents;
    torrents.start(id, true, Some(false), 1, true)?;
    a.prepare_layout(id);
    while a.work.pending > 0 {
        recv_one(a).await?;
    }
    assert!(a.network.layouts.contains_key(&id));
    let st = &mut a.inbox.state;
    let e = st.torrents.torrents.get_mut(&id).ok_or("entry")?;
    for block in 0..e.torrent.blocks.block_count() {
        on_block_received(e, block)?;
    }
    e.flags.mark_dirty(&mut e.torrent);
    for &block in cached {
        let data = Bytes::from(vec![tag; BLOCK]);
        st.cache.insert_block(&mut st.blocks, id.0, block, data)?;
    }
    Ok((id, downloads))
}

/// Occupies one disk worker until the returned sender is used or dropped.
fn hold_worker(a: &mut SessionActor) -> TestResult<Sender<()>> {
    let (release, held): (_, Receiver<()>) = channel();
    let done = |_| Completion::FreeSpaceRefresh(-1);
    let job = move || held.recv().is_ok();
    a.work.disk(DiskJobKind::DurableWrite, job, done)?;
    Ok(release)
}

/// Saved (blocks, checked pieces) of the torrent `tag`.
fn saved(dir: &Dir, tag: u8, size: u64, pieces: u32) -> TestResult<(Vec<bool>, Vec<bool>)> {
    let hash = tr_codec::InfoHash::from_bytes([tag; 20]);
    let bytes = fs::read(dir.0.join("config/resume").join(resume_filename(&hash)))?;
    let block_count = u32::try_from(size.div_ceil(BLOCK as u64))?;
    let shape = ResumeShape {
        file_sizes: &[size],
        piece_count: pieces,
        block_count,
    };
    let resume = decode(&bytes, Some(shape))?;
    let bits = |field: Option<tr_codec::bitfield::Bitfield>, n: u32| {
        (0..n as usize)
            .map(|i| field.as_ref().is_some_and(|f| f.test(i)))
            .collect()
    };
    Ok((
        bits(resume.blocks, block_count),
        bits(resume.pieces, pieces),
    ))
}

/// Torrents 31 (moving) and 32 (writing) are stuck; 33 is verifying, 34 has a queued check.
#[tokio::test(flavor = "current_thread")]
async fn held_jobs_do_not_skip_the_final_save() -> TestResult {
    let (mut a, dir) = actor(&ManualClock::new(200_010_000))?;
    let mut torrents = Vec::new();
    // The held torrents come first: their cached blocks must not stop the flush of the others.
    for tag in 31..=34u8 {
        torrents.push(seeded(&mut a, &dir, tag, (65_536, 32_768), &[0]).await?);
    }
    let [(moving, _), (writing, _), (verifying, _), (queued, _)] = torrents.as_slice() else {
        return Err("four torrents".into());
    };
    let release = hold_worker(&mut a)?;
    a.work.pending_moves = 1;
    a.work.ownership.begin_move(*moving);
    a.work.ownership.claim_job(*writing);
    a.work.ownership.claim_job(*verifying);
    a.work.verifying = VerifySlot::Running(*verifying, 0.0, 0);
    a.work.pending_pieces.insert(*queued, vec![0]);
    // Keeps `queued` waiting behind a wire job that never ends.
    a.work.wire_disk_active = 1;

    let ready = std::mem::take(&mut a.network.layouts);
    let unsettled = BTreeSet::from([*moving, *writing]);
    let (roots, layouts) = shared_layouts(ready.clone(), &a.inbox.state.cache, &unsettled);
    assert_eq!((roots.len(), layouts.len()), (2, 2), "held folders opened");
    a.network.layouts = ready;

    let lock = a.lock.try_clone()?;
    let deadline = Instant::now() + Duration::from_secs(3);
    let report = a.shutdown(&lock, (deadline, true)).await;
    assert!(report.timed_out && !report.disk_pool_drained);
    assert!(report.stats_saved && dir.0.join("config/stats.json").is_file());
    assert_eq!(report.torrents_saved, 4);
    for (tag, (_, downloads)) in (31u8..).zip(&torrents) {
        // Blocks 1 to 3 are not in the cache: a stuck job may still hold them.
        let kept = tag > 32;
        let (blocks, _) = saved(&dir, tag, 65_536, 2)?;
        assert_eq!(blocks, vec![kept; 4], "torrent {tag}");
        let mut files = fs::read_dir(downloads)?;
        let Some(file) = files.next().transpose()?.filter(|_| kept) else {
            assert!(!kept, "torrent {tag} was not flushed");
            continue;
        };
        let written = fs::read(file.path())?;
        assert_eq!(written.get(..BLOCK), Some(&[tag; BLOCK][..]));
    }
    drop(release);
    Ok(())
}

/// With 24 KiB pieces, block 1 belongs to the verified piece 0 and to the unverified piece 1.
#[tokio::test(flavor = "current_thread")]
async fn held_torrent_masks_a_block_shared_by_two_pieces() -> TestResult {
    let (mut a, dir) = actor(&ManualClock::new(200_011_000))?;
    let (shape, mut held) = ((49_152, 24_576), Vec::new());
    for (tag, cached) in [(41u8, &[][..]), (42, &[1])] {
        let (id, _) = seeded(&mut a, &dir, tag, shape, cached).await?;
        let e = a.inbox.state.torrents.torrents.get_mut(&id).ok_or("e")?;
        e.torrent.checked_pieces.set(0, true);
        held.push(id);
    }
    for id in held {
        a.work.ownership.claim_job(id);
    }
    let release = hold_worker(&mut a)?;
    let lock = a.lock.try_clone()?;
    let deadline = Instant::now() + Duration::from_secs(2);
    a.shutdown(&lock, (deadline, true)).await;
    let kept = (vec![true, true, false], vec![true, false]);
    assert_eq!(saved(&dir, 41, shape.0, 2)?, kept);
    let dropped = (vec![true, false, false], vec![false, false]);
    assert_eq!(saved(&dir, 42, shape.0, 2)?, dropped);
    drop(release);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn final_save_waits_for_a_running_periodic_save() -> TestResult {
    let (mut a, dir) = actor(&ManualClock::new(200_012_000))?;
    let (id, _) = seeded(&mut a, &dir, 51, (32_768, 32_768), &[]).await?;
    // Stopped and dirty, so that closing does not make it dirty again.
    a.inbox.state.torrents.stop(id, 1, true)?;
    let held = [
        hold_worker(&mut a)?,
        hold_worker(&mut a)?,
        hold_worker(&mut a)?,
    ];
    a.save_state(&mut None)?;
    let stuck = TorrentId(u64::MAX);
    a.work.ownership.claim_job(stuck);
    // The settle limit is at 3 s, the deadline at 4 s.
    let release = async move {
        tokio::time::sleep(Duration::from_millis(3_200)).await;
        drop(held);
    };
    let lock = a.lock.try_clone()?;
    let deadline = Instant::now() + Duration::from_secs(4);
    let (report, ()) = tokio::join!(a.shutdown(&lock, (deadline, true)), release);
    // The awaited save cleared the dirty flag, so the final save had no torrent left to write.
    assert_eq!((report.torrents_saved, report.stats_saved), (0, true));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn a_move_that_ended_before_the_save_keeps_its_new_folder() -> TestResult {
    let (mut a, dir) = actor(&ManualClock::new(200_013_000))?;
    let (id, old) = seeded(&mut a, &dir, 61, (32_768, 32_768), &[]).await?;
    fs::write(old.join("f0"), vec![61; 32_768])?;
    let new = dir.0.join("downloads/new");
    let args = format!(r#"{{"ids":[{}],"location":{new:?},"move":true}}"#, id.0);
    let args: Value = tr_codec::json::parse(args.as_bytes())?;
    a.set_location(args, tokio::sync::oneshot::channel().0);
    assert!(a.work.ownership.moving(&id));
    tokio::time::sleep(Duration::from_millis(500)).await;
    let now = Instant::now();
    a.settle_jobs((now, now + Duration::from_secs(1))).await;
    assert!(a.work.closing && a.work.ownership.moves().next().is_none());
    let e = a.inbox.state.torrents.torrents.get(&id).ok_or("e")?;
    assert_eq!(e.resume.download_dir.as_deref(), new.to_str());
    Ok(())
}
