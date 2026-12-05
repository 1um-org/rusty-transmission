use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::time::{Duration, Instant};

use tokio::time::sleep;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::Value;
use tr_engine::TorrentAction;

use super::{
    BLOCK, BUDGET, TestResult, add_torrent, bitfield_bytes, boot, connect_peer, row, serve_until,
    wait_row,
};

#[tokio::test(flavor = "current_thread")]
async fn stop_tamper_replace_and_overwrite_reverify_and_resume() -> TestResult {
    let (_guard, engine, port, dl) = boot("tamper").await?;
    let h = engine.handle();
    let (p0, p1) = (vec![11u8; 32_768], vec![22u8; 32_768]);
    let full = [p0.as_slice(), p1.as_slice()].concat();
    let (hash, ids) = add_torrent(&h, &dl, &[sha1_digest(&p0), sha1_digest(&p1)], 32_768).await?;
    let bf = bitfield_bytes(2, None);

    // 1) Download piece 0 (.part), Stop, replace file with same-size new ino -> auto-verify clears bad piece.
    let mut peer = connect_peer(port, &hash, 1, &bf).await?;
    serve_until(
        &h,
        &mut peer,
        32_768,
        &full,
        |i, _| i == 0,
        |r| r.get("have_valid").and_then(Value::as_u64) == Some(32_768),
    )
    .await?;
    h.torrent_action(ids.clone(), TorrentAction::Stop).await?;
    wait_row(&h, |r| r.get("status").and_then(Value::as_u64) == Some(0)).await?;
    drop(peer);
    wait_row(&h, |r| {
        r.get("peers_connected").and_then(Value::as_u64) == Some(0)
    })
    .await?;

    let part = dl.join("f0.part");
    let len = fs::metadata(&part)?.len();
    let tmp = dl.join("f0.tmp");
    fs::write(&tmp, vec![0xAAu8; usize::try_from(len)?])?;
    fs::rename(&tmp, &part)?;

    h.torrent_action(ids.clone(), TorrentAction::Start).await?;
    wait_row(&h, |r| {
        r.get("status").and_then(Value::as_u64) == Some(4)
            && r.get("have_valid").and_then(Value::as_u64) == Some(0)
    })
    .await?;

    // 2) Re-download piece 0, Stop, in-place overwrite (same ino & len) -> auto-verify clears bad piece, then resume to Seed.
    let mut peer = connect_peer(port, &hash, 2, &bf).await?;
    serve_until(
        &h,
        &mut peer,
        32_768,
        &full,
        |i, _| i == 0,
        |r| r.get("have_valid").and_then(Value::as_u64) == Some(32_768),
    )
    .await?;
    h.torrent_action(ids.clone(), TorrentAction::Stop).await?;
    wait_row(&h, |r| r.get("status").and_then(Value::as_u64) == Some(0)).await?;
    drop(peer);
    wait_row(&h, |r| {
        r.get("peers_connected").and_then(Value::as_u64) == Some(0)
    })
    .await?;

    let orig_meta = fs::metadata(&part)?;
    loop {
        sleep(Duration::from_millis(5)).await;
        OpenOptions::new()
            .write(true)
            .open(&part)?
            .write_all(&vec![0xBBu8; BLOCK])?;
        if fs::metadata(&part)?.modified()? != orig_meta.modified()? {
            break;
        }
    }
    assert_eq!(
        (fs::metadata(&part)?.ino(), fs::metadata(&part)?.len()),
        (orig_meta.ino(), orig_meta.len())
    );

    h.torrent_action(ids, TorrentAction::Start).await?;
    wait_row(&h, |r| {
        r.get("status").and_then(Value::as_u64) == Some(4)
            && r.get("have_valid").and_then(Value::as_u64) == Some(0)
    })
    .await?;

    let mut peer = connect_peer(port, &hash, 3, &bf).await?;
    serve_until(
        &h,
        &mut peer,
        32_768,
        &full,
        |_, _| true,
        |r| {
            r.get("status").and_then(Value::as_u64) == Some(6)
                && r.get("have_valid").and_then(Value::as_u64) == Some(65_536)
        },
    )
    .await?;
    drop(peer);
    assert_eq!(fs::read(dl.join("f0"))?, full);
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn stop_untouched_start_skips_spurious_verify() -> TestResult {
    let (_guard, engine, port, dl) = boot("clean").await?;
    let h = engine.handle();
    let (p0, p1) = (vec![33u8; 32_768], vec![44u8; 32_768]);
    let full = [p0.as_slice(), p1.as_slice()].concat();
    let (hash, ids) = add_torrent(&h, &dl, &[sha1_digest(&p0), sha1_digest(&p1)], 32_768).await?;
    let bf = bitfield_bytes(2, None);

    let mut peer = connect_peer(port, &hash, 4, &bf).await?;
    serve_until(
        &h,
        &mut peer,
        32_768,
        &full,
        |i, off| i == 0 || (i == 1 && off == 0),
        |r| {
            r.get("have_valid").and_then(Value::as_u64) == Some(32_768)
                && r.get("have_unchecked").and_then(Value::as_u64) == Some(BLOCK as u64)
        },
    )
    .await?;
    h.torrent_action(ids.clone(), TorrentAction::Stop).await?;
    wait_row(&h, |r| r.get("status").and_then(Value::as_u64) == Some(0)).await?;
    drop(peer);
    wait_row(&h, |r| {
        r.get("peers_connected").and_then(Value::as_u64) == Some(0)
    })
    .await?;

    // Touch nothing -> Start must stay Running without spurious verify (unverified block of piece 1 stays intact).
    h.torrent_action(ids, TorrentAction::Start).await?;
    let r = wait_row(&h, |r| r.get("status").and_then(Value::as_u64) == Some(4)).await?;
    assert_eq!(r.get("have_valid").and_then(Value::as_u64), Some(32_768));
    assert_eq!(
        r.get("have_unchecked").and_then(Value::as_u64),
        Some(BLOCK as u64)
    );

    let mut peer = connect_peer(port, &hash, 5, &bf).await?;
    serve_until(
        &h,
        &mut peer,
        32_768,
        &full,
        |i, off| i == 1 && off == BLOCK as u32,
        |r| {
            r.get("status").and_then(Value::as_u64) == Some(6)
                && r.get("have_valid").and_then(Value::as_u64) == Some(65_536)
        },
    )
    .await?;
    drop(peer);
    assert_eq!(fs::read(dl.join("f0"))?, full);
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn stop_swap_start_delete_mid_verify_fails_remaining_cleanly() -> TestResult {
    let (_guard, engine, port, dl) = boot("unlink").await?;
    let h = engine.handle();
    let (piece_size, count) = (256 * 1024u32, 512usize);
    let zero_piece = vec![0u8; piece_size as usize];
    let total = u64::from(piece_size) * count as u64;
    let hashes = vec![sha1_digest(&zero_piece); count];
    let (hash, ids) = add_torrent(&h, &dl, &hashes, piece_size).await?;

    let mut peer = connect_peer(port, &hash, 6, &bitfield_bytes(count, Some(0))).await?;
    serve_until(
        &h,
        &mut peer,
        piece_size,
        &zero_piece,
        |i, _| i == 0,
        |r| r.get("have_valid").and_then(Value::as_u64) == Some(u64::from(piece_size)),
    )
    .await?;
    h.torrent_action(ids.clone(), TorrentAction::Stop).await?;
    wait_row(&h, |r| r.get("status").and_then(Value::as_u64) == Some(0)).await?;
    drop(peer);
    wait_row(&h, |r| {
        r.get("peers_connected").and_then(Value::as_u64) == Some(0)
    })
    .await?;

    let (part, tmp) = (dl.join("f0.part"), dl.join("f0.tmp"));
    fs::File::create(&tmp)?.set_len(total)?;
    fs::rename(&tmp, &part)?;

    h.torrent_action(ids, TorrentAction::Start).await?;
    let deadline = Instant::now() + BUDGET;
    loop {
        if Instant::now() >= deadline {
            return Err("timed out waiting for mid-verify".into());
        }
        let r = row(&h).await?;
        let st = r.get("status").and_then(Value::as_u64);
        let prog = r
            .get("recheck_progress")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if st == Some(2) && prog > 0.0 {
            break;
        }
        tokio::task::yield_now().await;
    }
    fs::remove_file(&part)?;

    let settled = wait_row(&h, |r| r.get("status").and_then(Value::as_u64) != Some(2)).await?;
    assert_ne!(
        settled.get("status").and_then(Value::as_u64),
        Some(6),
        "unlinked file must not complete as Seed"
    );
    let valid = settled
        .get("have_valid")
        .and_then(Value::as_u64)
        .ok_or("have_valid")?;
    assert!(
        valid < total,
        "nlink() > 0 must fail remaining pieces without ghost verification ({valid} < {total})"
    );
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
