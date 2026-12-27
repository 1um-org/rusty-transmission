//! Upload requests served from the block cache: hits, misses, block-crossing reads, telemetry.

use tr_codec::geometry::BlockInfo;

use super::*;
use rig::{Res, Seed, pattern, req};

#[path = "actor_upload_drain_rig.rs"]
mod rig;

#[tokio::test(flavor = "current_thread")]
async fn cached_block_is_served_without_a_disk_read() -> Res {
    let mut seed = Seed::new("up-hit").await?;
    let want = req(1, 100, 8_000);
    seed.cache(1)?;
    seed.request(want)?;
    seed.actor.pump_uploads();
    let work = &seed.actor.work;
    assert!(work.upload_active == 0 && work.upload_queue.is_empty());
    assert!(work.upload_inflight.is_empty());
    let block = pattern(1);
    seed.expect_piece(want, block.get(100..8_100).ok_or("range")?)
        .await?;
    assert_eq!(seed.counters(), (1, 0, 1, 0));
    seed.close().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn empty_cache_bypasses_lookup_and_counts_zero_misses() -> Res {
    let mut seed = Seed::new("up-bypass-empty").await?;
    let file: Vec<u8> = (0..4).flat_map(pattern).collect();
    std::fs::write(seed.tmp.0.join("downloads/u.bin"), file)?;
    let want = req(2, 0, 16_384);
    seed.request(want)?;
    seed.actor.pump_uploads();
    seed.actor.prepare_layout(seed.tid);
    seed.settle().await?;
    seed.expect_piece(want, &pattern(2)).await?;
    assert_eq!(seed.counters(), (0, 0, 1, 16_384));
    seed.close().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn other_torrent_cached_still_bypasses_miss_for_uncached_torrent() -> Res {
    let mut seed = Seed::new("up-bypass-other").await?;
    let file: Vec<u8> = (0..4).flat_map(pattern).collect();
    std::fs::write(seed.tmp.0.join("downloads/u.bin"), file)?;
    {
        let st = &mut seed.actor.inbox.state;
        st.cache
            .insert_block(&mut st.blocks, seed.tid.0 + 100, 0, Bytes::from(pattern(0)))?;
    }
    let want = req(2, 0, 16_384);
    seed.request(want)?;
    seed.actor.pump_uploads();
    seed.actor.prepare_layout(seed.tid);
    seed.settle().await?;
    seed.expect_piece(want, &pattern(2)).await?;
    assert_eq!(seed.counters(), (0, 0, 1, 16_384));
    seed.close().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn uncached_block_with_torrent_blocks_cached_counts_one_miss() -> Res {
    let mut seed = Seed::new("up-miss").await?;
    let file: Vec<u8> = (0..4).flat_map(pattern).collect();
    std::fs::write(seed.tmp.0.join("downloads/u.bin"), file)?;
    seed.cache(0)?;
    let want = req(2, 0, 16_384);
    seed.request(want)?;
    // The first pump defers the request until the layout is ready: still one miss in the end.
    seed.actor.pump_uploads();
    seed.actor.prepare_layout(seed.tid);
    seed.settle().await?;
    seed.expect_piece(want, &pattern(2)).await?;
    assert_eq!(seed.counters(), (0, 1, 1, 16_384));
    seed.close().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn request_crossing_two_cached_blocks_is_one_hit() -> Res {
    let mut seed = Seed::new("up-span").await?;
    let torrents = &mut seed.actor.inbox.state.torrents.torrents;
    let entry = torrents.get_mut(&seed.tid).ok_or("torrent")?;
    entry.torrent.blocks = BlockInfo::new(4 * 16_384, 32_768)?;
    let want = req(1, 10_000, 16_384);
    seed.cache(2)?;
    seed.cache(3)?;
    seed.request(want)?;
    seed.actor.pump_uploads();
    let both = [pattern(2), pattern(3)].concat();
    seed.expect_piece(want, both.get(10_000..26_384).ok_or("range")?)
        .await?;
    assert_eq!(seed.counters(), (1, 0, 1, 0));
    seed.close().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn deferred_and_unchecked_requests_are_not_hits() -> Res {
    let mut seed = Seed::new("up-defer").await?;
    let want = req(0, 0, 16_384);
    seed.cache(0)?;
    seed.request(want)?;
    // Over the per-peer cap the request is only deferred, however often the queue is pumped.
    let inflight = &mut seed.actor.work.upload_inflight;
    inflight.insert(seed.peer, PEER_UPLOAD_CAP);
    seed.actor.pump_uploads();
    seed.actor.pump_uploads();
    assert_eq!(seed.actor.work.upload_queue.len(), 1);
    assert_eq!(seed.counters(), (0, 0, 0, 0));
    seed.actor.work.upload_inflight.clear();

    // A piece that lost its verified state is never served from memory.
    let torrents = &mut seed.actor.inbox.state.torrents.torrents;
    let entry = torrents.get_mut(&seed.tid).ok_or("torrent")?;
    entry.torrent.checked_pieces.unset(0);
    seed.actor.pump_uploads();
    assert_eq!(seed.counters(), (0, 0, 0, 0));
    let torrents = &mut seed.actor.inbox.state.torrents.torrents;
    let entry = torrents.get_mut(&seed.tid).ok_or("torrent")?;
    entry.torrent.checked_pieces.set(0, true);
    seed.close().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn one_pump_serves_a_bounded_number_of_hits() -> Res {
    let mut seed = Seed::new("up-bound").await?;
    seed.cache(0)?;
    let count = MAX_CACHE_HITS_PER_PUMP as u32 + 5;
    for n in 0..count {
        seed.request(req(0, n, 1))?;
    }
    seed.actor.pump_uploads();
    assert_eq!(seed.actor.work.upload_queue.len(), 5);
    // The peer's written events drive the later pumps, so nothing is left behind.
    for n in 0..count {
        let byte = [(n % 251) as u8];
        seed.expect_piece(req(0, n, 1), &byte).await?;
    }
    assert_eq!(seed.counters(), (u64::from(count), 0, u64::from(count), 0));
    seed.close().await;
    Ok(())
}
