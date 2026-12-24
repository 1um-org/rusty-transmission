use crate::seams::{EngineSeams, EnvMode, PrivacyProfile, StorageRoots};
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::session::{EngineConfig, actor::SessionActor, init};
use crate::torrent::{TorrentId, TorrentState};
use std::path::{Path, PathBuf};
use std::{fs, os::unix::fs::symlink};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};
use tr_codec::resume::{ResumeData, encode, resume_filename};
use tr_codec::{InfoHash, Style, bitfield::Bitfield, crypto::sha1_digest};
type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
type LegCtx = (Tmp, EngineConfig, PathBuf, String, PathBuf);
struct Tmp(PathBuf);
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn tmp(tag: &str) -> Res<Tmp> {
    let p = crate::seams::temp_root::unique_temp_root(&format!("tr-boot-{tag}"));
    fs::create_dir_all(p.join("cfg/torrents"))?;
    fs::create_dir_all(p.join("cfg/resume"))?;
    Ok(Tmp(p))
}
fn mk_cfg(root: &Path, dl: &Path) -> Res<EngineConfig> {
    let (env, cfg) = (EnvMode::Fixed(Default::default()), root.join("cfg"));
    let raw = format!(r#"{{"download_dir":{:?}}}"#, dl.to_string_lossy());
    Ok(EngineConfig {
        raw_settings: tr_codec::json::parse(raw.as_bytes())?,
        config_dir: cfg.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots: StorageRoots::new(root, None, None, &env)?.with_config_dir(&cfg)?,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    })
}
fn mk_torrent(name: &str, seed: u8, tracker: Option<&str>) -> Res<(Vec<u8>, InfoHash)> {
    let h = [sha1_digest(&vec![seed; 32_768]); 2];
    let al = tracker.map(|u| AnnounceList::from_tiers(&[vec![u.into()]]));
    let bytes = makemeta(&MakemetaInput {
        name,
        files: &[("a.bin", 32_768), ("b.bin", 32_768)],
        piece_size: 32_768,
        piece_hashes: &h,
        announce_list: al.as_ref(),
        ..Default::default()
    })?;
    Ok((bytes.clone(), parse_torrent(&bytes)?.info_hash.ok_or("h")?))
}
fn full_resume(dl: &Path, done_date: Option<i64>) -> Vec<u8> {
    let (mut p, mut b) = (Bitfield::new(2), Bitfield::new(4));
    [&mut p, &mut b].into_iter().for_each(Bitfield::set_has_all);
    let d = ResumeData {
        paused: Some(false),
        pieces: Some(p),
        blocks: Some(b),
        download_dir: Some(dl.to_string_lossy().into_owned()),
        done_date,
        ..Default::default()
    };
    encode(&d, Style::Tr5)
}
fn boot_one(cfg: &EngineConfig, p: bool, h: InfoHash) -> Res<(init::StartupState, TorrentId)> {
    let mut st = init::StartupState::load(cfg, &EngineSeams::default())?;
    assert_eq!(st.load_torrents(cfg, &EngineSeams::default(), p)?, 1);
    let id = st.torrents.id_by_hash(&h).ok_or("id")?;
    Ok((st, id))
}
fn load_leg(cfg: &EngineConfig, leg: &str) -> Res<init::StartupState> {
    let mut s = init::StartupState::load(cfg, &EngineSeams::default())?;
    assert!(s.load_torrent_file(cfg, &EngineSeams::default(), Path::new(leg))?);
    Ok(s)
}
fn legacy_setup(tag: &str, h: InfoHash, canon: &[u8], leg: &[u8]) -> Res<LegCtx> {
    let t = tmp(tag)?;
    let (hex, cfg) = (h.to_hex(), mk_cfg(&t.0, &t.0.join("dl"))?);
    let td = t.0.join("cfg/torrents");
    let leg_n = format!("pack.{}.torrent", hex.get(..16).ok_or("hex")?);
    let (c, l) = (td.join(format!("{hex}.torrent")), td.join(&leg_n));
    fs::write(&c, canon)?;
    fs::write(&l, leg)?;
    Ok((t, cfg, c, leg_n, l))
}
#[test]
fn f09_unmounted_volume_and_rolled_forward_move() -> Res {
    let (t, (bytes, hash)) = (tmp("f09")?, mk_torrent("pack", 3, None)?);
    let hex = hash.to_hex();
    let res_path = t.0.join("cfg/resume").join(resume_filename(&hash));
    fs::write(t.0.join(format!("cfg/torrents/{hex}.torrent")), &bytes)?;
    let (absent, stub) = (t.0.join("unmounted/dl"), t.0.join("stub_mount"));
    fs::create_dir_all(&stub)?;
    for (dir, done) in [(&absent, None), (&stub, Some(99)), (&stub, None)] {
        fs::write(&res_path, full_resume(dir, done))?;
        let (st, id) = boot_one(&mk_cfg(&t.0, dir)?, false, hash)?;
        let e = st.torrents.torrents.get(&id).ok_or("e")?;
        let (tor, fl, err) = (&e.torrent, &e.flags, e.flags.local_error.as_deref());
        assert!(tor.checked_pieces.count() == 2 && tor.completed_blocks.count() == 4);
        assert!(!fl.dirty_resume && st.preserve_resume.contains(&hash));
        assert!(tor.state == TorrentState::Stopped && err == Some("No data found!"));
    }
    let (old_d, new_d) = (t.0.join("old"), t.0.join("new_dest"));
    for p in [old_d.join("pack"), new_d.join("pack")] {
        fs::create_dir_all(&p)?;
        fs::write(p.join("a.bin"), [3; 32_768])?;
        fs::write(p.join("b.bin"), [3; 32_768])?;
    }
    fs::write(&res_path, full_resume(&old_d, Some(99)))?;
    let (nd, od) = (new_d.to_string_lossy(), old_d.to_string_lossy());
    let j = format!(
        r#"{{"destination_root":{nd:?},"files":[{{"destination":"pack/a.bin","expected_len":32768,"source":"pack/a.bin"}},{{"destination":"pack/b.bin","expected_len":32768,"source":"pack/b.bin"}}],"info_hash":{hex:?},"phase":"unlinking_source","source_root":{od:?}}}"#
    );
    fs::write(t.0.join(format!("cfg/{hex}.move.pending")), j)?;
    let (st3, id) = boot_one(&mk_cfg(&t.0, &old_d)?, false, hash)?;
    let e = st3.torrents.torrents.get(&id).ok_or("e")?;
    assert!(e.torrent.checked_pieces.count() == 2 && e.torrent.completed_blocks.count() == 4);
    let d = e.resume.download_dir.as_deref();
    assert!(e.torrent.state == TorrentState::Running && d == Some(nd.as_ref()));
    Ok(())
}
fn seeding_actor(tag: &str) -> Res<(SessionActor, impl Drop, PathBuf, InfoHash, TorrentId)> {
    let clock = crate::seams::ManualClock::new(200_000_000);
    let (mut actor, root) = make_actor(&clock, tag)?;
    let (bytes, hash) = mk_torrent("pack", 3, None)?;
    let (cfg, old) = (actor.inbox.config.clone(), root.0.join("downloads"));
    fs::create_dir_all(old.join("pack"))?;
    for file in ["pack/a.bin", "pack/b.bin"] {
        fs::write(old.join(file), [3; 32_768])?;
    }
    let torrent = format!("config/torrents/{}.torrent", hash.to_hex());
    fs::write(root.0.join(torrent), &bytes)?;
    let resume = root.0.join("config/resume").join(resume_filename(&hash));
    fs::write(&resume, full_resume(&old, Some(99)))?;
    let state = &mut actor.inbox.state;
    assert_eq!(
        state.load_torrents(&cfg, &EngineSeams::default(), false)?,
        1
    );
    let id = state.torrents.id_by_hash(&hash).ok_or("id")?;
    Ok((actor, root, old, hash, id))
}
async fn relocate(actor: &mut SessionActor, id: TorrentId, new: &Path, moving: bool) -> Res {
    let args = format!(r#"{{"ids":[{}],"location":{new:?},"move":{moving}}}"#, id.0);
    let (tx, rx) = tokio::sync::oneshot::channel();
    actor.set_location(tr_codec::json::parse(args.as_bytes())?, tx);
    while actor.work.pending > 0 {
        actor.work.disk.pump();
        let done = actor.work.completed.recv().await.ok_or("completion")?;
        actor.work.pending -= 1;
        actor.on_completion(done).await;
    }
    rx.await??;
    Ok(())
}
/// Whether the periodic save fires within one second instead of after `SAVE_INTERVAL`.
fn save_due(actor: &mut SessionActor) -> Res<bool> {
    let soon = tokio::time::Instant::now() + std::time::Duration::from_secs(1);
    let net = &mut actor.network;
    Ok(net.timers.advance(soon, &mut net.utp)?.save)
}
/// A crash right after a client move must not boot from the old, now empty folder.
#[tokio::test(flavor = "current_thread")]
async fn finished_move_is_saved_before_a_crash() -> Res {
    let (mut actor, _root, old, hash, id) = seeding_actor("move-crash")?;
    let (cfg, new) = (actor.inbox.config.clone(), old.join("new"));
    relocate(&mut actor, id, &new, true).await?;
    assert!(new.join("pack/a.bin").is_file() && !old.join("pack/a.bin").exists());
    drop(actor);

    let (st, id) = boot_one(&cfg, false, hash)?;
    let e = st.torrents.torrents.get(&id).ok_or("e")?;
    assert_eq!(e.flags.local_error, None);
    assert_eq!(e.resume.download_dir.as_deref(), new.to_str());
    assert_eq!(e.torrent.state, TorrentState::Running);
    Ok(())
}
#[tokio::test(flavor = "current_thread")]
async fn move_finished_during_a_save_retries_each_second_until_it_ends() -> Res {
    let (mut actor, _root, old, _, id) = seeding_actor("move-saving")?;
    actor.work.saving = true;
    relocate(&mut actor, id, &old.join("new"), true).await?;
    tokio::time::pause();
    // First a save is still running, then the work queue is full, then neither.
    let full = crate::session::actor::WORK_CAPACITY;
    for (saving, pending) in [(true, 0), (false, full), (false, 0)] {
        (actor.work.saving, actor.work.pending) = (saving, pending);
        tokio::time::advance(std::time::Duration::from_secs(1)).await;
        actor.on_timer()?;
        let started = !saving && pending == 0;
        assert_eq!(actor.work.saving, saving || started);
        assert_eq!(actor.work.pending > pending, started);
        // Capacity that frees up at once is used at the next retry, not before.
        (actor.work.saving, actor.work.pending) = (started, 0);
        actor.on_timer()?;
        assert_eq!((actor.work.saving, actor.work.pending), (started, 0));
    }
    Ok(())
}
#[tokio::test(flavor = "current_thread")]
async fn set_location_without_move_pulls_the_next_save_forward() -> Res {
    let (mut actor, _root, old, _, id) = seeding_actor("location-save")?;
    relocate(&mut actor, id, &old.join("new"), false).await?;
    assert!(save_due(&mut actor)?);
    Ok(())
}
#[tokio::test(flavor = "current_thread")]
async fn only_a_dirty_restored_torrent_pulls_the_first_save_forward() -> Res {
    for (tag, dirty) in [("restore-clean", false), ("restore-dirty", true)] {
        let (mut actor, _root, _, _, id) = seeding_actor(tag)?;
        let entry = actor.inbox.state.torrents.torrents.get_mut(&id);
        let entry = entry.ok_or("e")?;
        entry.flags.clear_dirty(&mut entry.torrent);
        if dirty {
            entry.flags.mark_dirty(&mut entry.torrent);
        }
        actor.inbox.restored.insert(id);
        actor.activate_restored(false)?;
        assert_eq!(save_due(&mut actor)?, dirty);
    }
    Ok(())
}
#[test]
fn corrupt_canonical_torrent_is_replaced_by_legacy_migration() -> Res {
    let (bytes, hash) = mk_torrent("pack", 5, None)?;
    let (_t, cfg, can, leg_n, leg) = legacy_setup("f13", hash, b"not-valid-bencode", &bytes)?;
    for oversized in [false, true] {
        if oversized {
            fs::File::create(&can)?.set_len(33_554_433)?;
            fs::write(&leg, &bytes)?;
        }
        boot_one(&cfg, true, hash)?;
        assert!(fs::read(&can)? == bytes && !leg.exists());
        boot_one(&cfg, true, hash)?;
    }
    // Dir at canonical -> swap dir for symlink -> rescan, then first-load symlink & hardlink.
    fs::write(&leg, &bytes)?;
    fs::remove_file(&can)?;
    fs::create_dir(&can)?;
    let (mut st, _) = boot_one(&cfg, true, hash)?;
    let check = |s: &mut init::StartupState, kind: u8| -> Res {
        assert_eq!(s.load_torrents(&cfg, &EngineSeams::default(), true)?, 0);
        boot_one(&cfg, true, hash)?;
        assert!(leg.exists() && (kind == 0 && can.is_dir() || fs::read(&can)? == bytes));
        assert!(kind == 0 || can.symlink_metadata()?.file_type().is_symlink() == (kind == 1));
        Ok(())
    };
    check(&mut st, 0)?;
    fs::remove_dir(&can)?;
    symlink(&leg_n, &can)?;
    check(&mut st, 1)?;
    check(&mut load_leg(&cfg, &leg_n)?, 1)?;
    fs::remove_file(&can)?;
    fs::hard_link(&leg, &can)?;
    check(&mut load_leg(&cfg, &leg_n)?, 2)
}
#[test]
fn valid_canonical_and_transposed_torrents_never_lose_metadata() -> Res {
    let (cb, hash) = mk_torrent("pack", 7, Some("http://canonical.example/a"))?;
    let (lb, hash2) = mk_torrent("pack", 7, Some("http://legacy.example/a"))?;
    assert!(hash == hash2 && cb != lb);
    let (_t, cfg, can, leg_n, leg) = legacy_setup("canon", hash, &cb, &lb)?;
    load_leg(&cfg, &leg_n)?;
    assert!(fs::read(&can)? == cb && !leg.exists());
    fs::write(&leg, &lb)?;
    let (st2, id) = boot_one(&cfg, true, hash)?;
    let e = st2.torrents.torrents.get(&id).ok_or("e")?;
    let tr = &e.torrent.metainfo.as_ref().ok_or("m")?.announce_list;
    let a0 = &tr.entries().first().ok_or("a0")?.announce;
    assert!(fs::read(&can)? == cb && !leg.exists() && a0 == "http://canonical.example/a");
    let cn = can.file_name().ok_or("cn")?;
    assert!(init::read_optional(&st2.dirs.torrents, cn, cfg.profile, usize::MAX)? == Some(cb));
    // Transposed canonical files preserve both copies and load both torrents across boots.
    let (t, seams) = (tmp("swap")?, EngineSeams::default());
    let ((b1, h1), (b2, h2)) = (mk_torrent("a", 11, None)?, mk_torrent("b", 12, None)?);
    let p = |h: InfoHash| t.0.join(format!("cfg/torrents/{}.torrent", h.to_hex()));
    let ((p1, p2), scfg) = ((p(h1), p(h2)), mk_cfg(&t.0, &t.0.join("dl"))?);
    fs::write(&p1, &b2)?;
    fs::write(&p2, &b1)?;
    for _ in 0..2 {
        let mut st = init::StartupState::load(&scfg, &seams)?;
        assert!(st.load_torrents(&scfg, &seams, true)? == 2);
        assert!(st.load_torrents(&scfg, &seams, true)? == 0);
        assert!(st.torrents.id_by_hash(&h1).is_some() && st.torrents.id_by_hash(&h2).is_some());
        assert!(fs::read(&p1)? == b2 && fs::read(&p2)? == b1);
    }
    Ok(())
}
