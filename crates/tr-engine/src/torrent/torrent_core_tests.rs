use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::InfoHash;
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
use tr_codec::resume::Style;

use super::lifecycle::{AddTorrentParams, TorrentLifecycle};

use super::queue::{
    MAX_QUEUE_POSITION, QUEUE_FILENAME, QueueCandidate, QueueConfig, TorrentQueue,
    count_queue_free_slots, is_stalled_for_queue, is_stalled_stat,
};
use super::state::{
    Activity, QueueDirection, TorrentFlags, VerifyState, derive_activity, finish_relocate,
    set_state,
};
use super::{TorrentId, TorrentState};
use crate::disk::{ConfinedDir, MoveJournal, MovePhase};
use crate::error::TorrentError;
use crate::seams::PrivacyProfile;

#[path = "torrent_core_verify_tests.rs"]
mod verify_tests;

pub type TestResult = Result<(), Box<dyn Error>>;
pub struct TempDir(pub PathBuf);
impl TempDir {
    pub fn new(label: &str) -> Result<Self, Box<dyn Error>> {
        let ns = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-w2b4-{label}-{}-{ns}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }
    pub fn dir(&self) -> Result<ConfinedDir, Box<dyn Error>> {
        Ok(ConfinedDir::open_root(
            &self.0,
            PrivacyProfile::UpstreamCompat,
        )?)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn ih(tag: u8) -> InfoHash {
    InfoHash::from_bytes([tag; 20])
}

pub fn meta(tag: u8, name: &str, ps: u32, files: &[(&str, &[u8])]) -> TorrentMetainfo {
    let (mut all, mut tf, mut total) = (Vec::new(), Vec::new(), 0u64);
    for (p, data) in files {
        all.extend_from_slice(data);
        tf.push(TorrentFile {
            path: (*p).into(),
            length: data.len() as u64,
            begin_piece: 0,
            end_piece: 0,
        });
        total = total.saturating_add(data.len() as u64);
    }
    let pieces: Vec<[u8; 20]> = all.chunks(ps as usize).map(sha1_digest).collect();
    TorrentMetainfo {
        info_hash: Some(ih(tag)),
        name: name.into(),
        piece_size: ps,
        piece_count: pieces.len() as u32,
        pieces,
        total_size: total,
        files: tf,
        ..TorrentMetainfo::default()
    }
}

fn bad<T>(res: Result<T, TorrentError>) {
    assert!(matches!(res, Err(TorrentError::InvalidState(_))));
}

fn cand(id: u64, activity: Activity, is_queued: bool, idle_secs: Option<i64>) -> QueueCandidate {
    QueueCandidate {
        id: TorrentId(id),
        activity,
        is_queued,
        is_done: false,
        idle_secs,
    }
}

#[test]
fn fsm_transitions_and_activity_derivation() -> TestResult {
    let mut s = TorrentState::Stopped;
    bad(set_state(&mut s, TorrentState::Stopped));
    set_state(&mut s, TorrentState::Queued)?;
    bad(set_state(&mut s, TorrentState::Queued));
    set_state(&mut s, TorrentState::Running)?;
    let j = MoveJournal {
        info_hash: ih(9),
        source_root: "/s".into(),
        destination_root: "/d".into(),
        files: Vec::new(),
        phase: MovePhase::Copying,
    };
    set_state(&mut s, TorrentState::Verifying)?;
    bad(set_state(&mut s, TorrentState::Verifying));
    bad(set_state(&mut s, TorrentState::Relocating(j.clone())));
    assert_eq!(s, TorrentState::Verifying);

    set_state(&mut s, TorrentState::Queued)?;
    set_state(&mut s, TorrentState::Relocating(j.clone()))?;
    for next in [
        TorrentState::Verifying,
        TorrentState::Queued,
        TorrentState::Running,
    ] {
        bad(set_state(&mut s, next));
    }
    assert_eq!(finish_relocate(&mut s, true)?, j);
    assert_eq!(s, TorrentState::Running);
    set_state(&mut s, TorrentState::Stopped)?;

    let qf = TorrentFlags {
        is_queued: true,
        ..Default::default()
    };
    let vq = TorrentFlags {
        verify_state: VerifyState::Queued,
        ..Default::default()
    };
    let va = TorrentFlags {
        verify_state: VerifyState::Active,
        ..Default::default()
    };
    assert_eq!(
        derive_activity(&TorrentState::Stopped, &vq, false, true, true),
        Activity::CheckWait
    );
    assert_eq!(
        derive_activity(&TorrentState::Verifying, &vq, false, true, true),
        Activity::CheckWait
    );
    assert_eq!(
        derive_activity(&TorrentState::Verifying, &va, false, true, true),
        Activity::Check
    );
    assert_eq!(
        derive_activity(&TorrentState::Queued, &qf, false, true, false),
        Activity::DownloadWait
    );
    assert_eq!(
        derive_activity(&TorrentState::Queued, &qf, true, true, false),
        Activity::Stopped
    );
    assert_eq!(
        derive_activity(&TorrentState::Queued, &qf, true, true, true),
        Activity::SeedWait
    );
    assert_eq!(
        derive_activity(&TorrentState::Running, &qf, false, true, true),
        Activity::Download
    );
    assert_eq!(
        derive_activity(&TorrentState::Running, &qf, true, true, true),
        Activity::Seed
    );
    Ok(())
}

#[test]
fn queue_set_pos_moves_stalls_and_queue_json() -> TestResult {
    let (mut q, mut q2) = (TorrentQueue::new(), TorrentQueue::new());
    let (t1, t2, t3, t4) = (TorrentId(1), TorrentId(2), TorrentId(3), TorrentId(4));
    for t in [t1, t2, t3, t4] {
        q.add(t);
        q2.add(t);
    }
    assert_eq!(q.get_pos(TorrentId(99)), MAX_QUEUE_POSITION);
    assert_eq!(q.set_pos(t1, 1), vec![t2, t1]);
    assert_eq!(q.set_pos(t4, 0), vec![t4, t2, t1, t3]);
    assert_eq!(q.set_pos(t1, 3), vec![t3, t1]);
    assert!(q.set_pos(t1, 3).is_empty());

    q2.move_up(&[t1, t2, t4]);
    assert_eq!(
        [
            q2.get_pos(t1),
            q2.get_pos(t2),
            q2.get_pos(t3),
            q2.get_pos(t4)
        ],
        [0, 1, 3, 2]
    );
    q2.move_down(&[t1, t4]);
    assert_eq!(q2.ids(), &[t2, t1, t3, t4]);
    q2.move_top(&[t3, t4]);
    assert_eq!(q2.ids(), &[t3, t4, t2, t1]);
    q2.move_bottom(&[t3, t2]);
    assert_eq!(q2.ids(), &[t4, t1, t3, t2]);

    assert!(is_stalled_for_queue(Some(1800), true, 30));
    assert!(!is_stalled_stat(Some(1800), true, 30));
    assert!(is_stalled_stat(Some(1801), true, 30));
    let cfg = QueueConfig {
        download_queue_size: 1,
        ..Default::default()
    };
    let cands = vec![
        cand(1, Activity::Download, false, Some(1800)),
        cand(2, Activity::DownloadWait, true, None),
    ];
    assert_eq!(
        count_queue_free_slots(QueueDirection::Down, &cfg, &cands),
        1
    );
    assert_eq!(
        q2.next_queued_torrents(QueueDirection::Down, &cfg, &cands),
        vec![t2]
    );

    let tmp = TempDir::new("queue")?;
    let nf = |id: TorrentId| match id {
        TorrentId(4) => Some("a.torrent"),
        TorrentId(1) => Some(""),
        TorrentId(3) => Some("b.magnet"),
        _ => None,
    };
    assert!(q2.save_to_dir(&tmp.dir()?, nf)?);
    assert_eq!(
        fs::read_to_string(tmp.0.join(QUEUE_FILENAME))?,
        "[\n    \"a.torrent\",\n    \"b.magnet\"\n]"
    );
    assert_eq!(
        TorrentQueue::from_json_bytes(br#"["x.torrent", 42, null, "y.magnet"]"#),
        vec!["x.torrent", "y.magnet"]
    );
    Ok(())
}

#[test]
fn verify_queue_promotion_ctor_paused_and_stop_dirty() -> TestResult {
    let cfg = QueueConfig::default();
    let mut lc = TorrentLifecycle::new(cfg);
    let add = |tag, name, res| AddTorrentParams {
        info_hash: ih(tag),
        metainfo: Some(meta(tag, name, 16_384, &[("a.bin", &[tag; 20_000])])),
        resume_bytes: res,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: "/dl".into(),
        incomplete_dir: None,
        now_unix: 1000,
        has_local_data_override: Some(true),
    };
    let id1 = lc.add(add(11, "one", Some(b"d6:pausedi1ee")))?;
    let id2 = lc.add(add(12, "two", None))?;
    assert_eq!(
        lc.torrents.get(&id1).ok_or("id1")?.torrent.state,
        TorrentState::Stopped
    );
    let tmp = TempDir::new("stop-dirty")?;
    let dir = tmp.dir()?;
    lc.save_if_dirty(&dir, &dir, Style::Tr5)?;
    lc.stop(id2, 1050, false)?;
    let e2 = lc.torrents.get(&id2).ok_or("id2")?;
    assert_eq!(e2.resume.seconds_downloading, Some(50));
    assert!(e2.torrent.dirty && e2.flags.dirty_resume);
    assert_eq!(lc.save_if_dirty(&dir, &dir, Style::Tr5)?, 1);

    let _ = (lc.request_verify(id1, 1060)?, lc.request_verify(id2, 1061)?);
    let e1 = lc.torrents.get(&id1).ok_or("id1")?;
    let e2 = lc.torrents.get(&id2).ok_or("id2")?;
    assert_eq!(
        (e1.flags.verify_state, e1.activity(&cfg)),
        (VerifyState::Active, Activity::Check)
    );
    assert_eq!(
        (&e2.torrent.state, e2.flags.verify_state),
        (&TorrentState::Verifying, VerifyState::Queued)
    );
    assert_eq!(e2.activity(&cfg), Activity::CheckWait);
    lc.stop(id1, 1062, false)?;
    let e2 = lc.torrents.get(&id2).ok_or("id2")?;
    assert_eq!(
        (e2.flags.verify_state, e2.activity(&cfg)),
        (VerifyState::Active, Activity::Check)
    );
    Ok(())
}
