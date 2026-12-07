#![forbid(unsafe_code)]

//! Location repoint (`move: false`), path rename, and remove rollback helpers.

use tr_codec::json::Value;

use crate::error::{EngineError, TorrentError};
use crate::torrent::state::TorrentEntry;
use crate::torrent::{TorrentId, TorrentState};

use super::{
    TorrentCommands, TorrentDiskCommit, TorrentDiskPlan, TorrentReply, command_error, invalid,
    move_location, object, parse_ids, plain_plan, rename_data, rpc_id, select_ids, snapshot,
    validate_storage,
};

#[derive(Clone)]
pub(super) struct RemoveBackup {
    pub(super) id: TorrentId,
    pub(super) hash: tr_codec::InfoHash,
    pub(super) prev_state: TorrentState,
    pub(super) prev_stable: bool,
    pub(super) was_preserved: bool,
}

impl TorrentCommands<'_> {
    pub(in crate::session) fn prepare_location(
        &self,
        args: &Value,
    ) -> Result<TorrentDiskPlan, EngineError> {
        let target = move_location(args)?.to_owned();
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_not_busy(&ids)?;
        let selected = ids.clone();
        let config = self.config.clone();
        let job = Box::new(move || -> TorrentDiskCommit {
            let validated = validate_storage(&config, &target);
            Box::new(move |commands| {
                validated?;
                let path = target.to_str().ok_or_else(|| invalid("invalid location"))?;
                for id in &selected {
                    for (_, block) in commands.state.cache.take_torrent_blocks(id.0) {
                        commands.state.blocks.reclaim(block);
                    }
                    if let Some(entry) = commands.state.torrents.torrents.get_mut(id) {
                        entry.resume.download_dir = Some(path.to_owned());
                        entry.resume.incomplete_dir = None;
                        entry.flags.local_error = None;
                        entry.flags.needs_verify_on_start = false;
                        clear_progress(entry, now);
                    }
                    // Re-verify against the new path instead of seeding zeroes.
                    let _ = commands.state.torrents.request_verify(*id, now);
                }
                Ok(TorrentReply::changed(selected))
            })
        });
        Ok(TorrentDiskPlan {
            ids,
            job,
            cancel: None,
            stopping: Vec::new(),
            drain_pending: true,
            disconnect: false,
        })
    }

    pub(in crate::session) fn prepare_rename(
        &mut self,
        args: &Value,
    ) -> Result<TorrentDiskPlan, EngineError> {
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_not_busy(&ids)?;
        let [id] = ids.as_slice() else {
            return Err(invalid("torrent_rename_path requires one torrent"));
        };
        let id = *id;
        let str_arg = |k, m| {
            args.get(k)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| invalid(m))
        };
        let (old, new) = (
            str_arg("path", "missing path")?,
            str_arg("name", "missing name")?,
        );
        let entry = self.state.torrents.torrents.get(&id);
        let mut entry = snapshot(entry.ok_or_else(|| command_error(TorrentError::NotFound))?);
        let config = self.config.clone();
        let job = Box::new(move || -> TorrentDiskCommit {
            let result = rename_data(&mut entry, &config, &old, &new, now);
            Box::new(move |commands| {
                let active = commands.state.torrents.torrents.get_mut(&id);
                let active = active.ok_or_else(|| command_error(TorrentError::NotFound))?;
                active.torrent.mark_changed(now);
                if let Err(error) = result {
                    return Ok(TorrentReply::changed(vec![id]).with_error(Some(error)));
                }
                (active.resume.filenames, active.resume.name) =
                    (entry.resume.filenames, entry.resume.name);
                active.mark_edited(now);
                let mut reply = TorrentReply::changed(vec![id]);
                reply.result = object([
                    ("id", rpc_id(id).map_or(Value::Null, Value::from)),
                    ("path", Value::from(old)),
                    ("name", Value::from(new)),
                ]);
                Ok(reply)
            })
        });
        plain_plan(ids, job)
    }
}

pub(super) fn clear_progress(entry: &mut TorrentEntry, now: i64) {
    entry.resume.done_date = None;
    entry.resume.mtimes.clear();
    entry.file_stamps.clear();
    entry.torrent.checked_pieces.set_has_none();
    entry.torrent.completed_blocks.set_has_none();
    entry.mark_edited(now);
}

pub(super) fn restore_removed_entry(
    commands: &mut TorrentCommands<'_>,
    backup: &RemoveBackup,
    blocks: Vec<(u32, bytes::Bytes)>,
    now: i64,
) {
    let st = &mut commands.state;
    st.cache
        .restore_torrent_blocks(backup.id.0, blocks, &mut st.blocks);
    if !backup.was_preserved {
        st.preserve_resume.remove(&backup.hash);
    }
    if let Some(entry) = st.torrents.torrents.get_mut(&backup.id) {
        (entry.flags.is_deleting, entry.flags.start_when_stable) = (false, backup.prev_stable);
    }
    match backup.prev_state {
        TorrentState::Running => {
            let _ = st.torrents.start(backup.id, true, None, now, false);
        }
        TorrentState::Queued => {
            if let Some(entry) = st.torrents.torrents.get_mut(&backup.id)
                && crate::torrent::state::set_state(&mut entry.torrent.state, TorrentState::Queued)
                    .is_ok()
            {
                entry.flags.set_is_queued(&mut entry.torrent, true);
            }
        }
        TorrentState::Verifying => {
            let _ = st.torrents.request_verify(backup.id, now);
        }
        TorrentState::Stopped | TorrentState::Relocating(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, fs, path::PathBuf};

    use bytes::Bytes;
    use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
    use tr_codec::{crypto::sha1_digest, json::Value};

    use crate::seams::{EngineSeams, EnvMode, PrivacyProfile, StorageRoots};
    use crate::session::{EngineConfig, EngineHandleError, init::StartupState};
    use crate::torrent::{TorrentState, lifecycle::AddTorrentParams, state::FileStamp};

    use super::{TorrentCommands, object};

    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn f11_verify_idle_location_drain_remove_and_move_verify_resume()
    -> Result<(), Box<dyn std::error::Error>> {
        let ns = std::time::UNIX_EPOCH.elapsed()?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-f11-{}-{ns}", std::process::id()));
        let (cfg_dir, dl, dst) = (root.join("cfg"), root.join("dl"), root.join("moved"));
        for d in [&cfg_dir, &dl, &dst] {
            fs::create_dir_all(d)?;
        }
        let _tmp = Tmp(root.clone());
        let env = EnvMode::Fixed(Default::default());
        let raw = format!(r#"{{"download_dir":{:?}}}"#, dl.to_string_lossy());
        let cfg = EngineConfig {
            raw_settings: tr_codec::json::parse(raw.as_bytes())?,
            config_dir: cfg_dir.clone(),
            profile: PrivacyProfile::UpstreamCompat,
            roots: StorageRoots::new(&root, None, None, &env)?.with_config_dir(&cfg_dir)?,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        };
        let (seams, jobs) = (EngineSeams::default(), BTreeSet::new());
        let mut st = StartupState::load(&cfg, &seams)?;
        let h = [sha1_digest(&vec![7u8; 16_384])];
        let meta = parse_torrent(&makemeta(&MakemetaInput {
            name: "f.bin",
            files: &[("f.bin", 16_384)],
            piece_size: 16_384,
            piece_hashes: &h,
            ..Default::default()
        })?)?;
        let hash = meta.info_hash.ok_or("hash")?;
        let id = st.torrents.add(AddTorrentParams {
            info_hash: hash,
            metainfo: Some(meta),
            resume_bytes: None,
            is_new_torrent: false,
            ctor_paused: Some(true),
            download_dir: dl.to_string_lossy().into_owned(),
            incomplete_dir: None,
            now_unix: 10,
            has_local_data_override: None,
        })?;
        st.torrents.request_verify(id, 10)?;
        let mut disc = crate::session::cmd_torrent::cmd_torrent_set::test_discovery()?;
        let mut ctx = TorrentCommands {
            state: &mut st,
            config: &cfg,
            seams: &seams,
            discovery: &mut disc,
            dns: None,
            torrent_jobs: &jobs,
        };
        let busy = ctx.ensure_idle(&[id]).err().ok_or("busy")?;
        assert_eq!(
            EngineHandleError::from_engine_error(&busy),
            Some(EngineHandleError::Busy)
        );
        let dl_s = dl.to_string_lossy().into_owned();
        let mv = object([
            ("ids", Value::from(1u64)),
            ("location", Value::from(dst.to_string_lossy().into_owned())),
            ("move", Value::Bool(true)),
        ]);
        let plan = ctx.prepare_move(&mv)?;
        ctx.mark_move_started(&plan.tickets);
        let res = plan.job.run();
        ctx.finish_move(plan.tickets, res)?;
        fn get<'a>(
            c: &'a TorrentCommands<'_>,
            id: crate::torrent::TorrentId,
        ) -> Result<&'a crate::torrent::state::TorrentEntry, &'static str> {
            c.state.torrents.torrents.get(&id).ok_or("e")
        }
        assert_eq!(get(&ctx, id)?.torrent.state, TorrentState::Verifying);
        let blk = Bytes::from_static(&[1; 16_384]);
        ctx.state
            .cache
            .insert_block(&mut ctx.state.blocks, id.0, 0, blk)?;
        if let Some(e) = ctx.state.torrents.torrents.get_mut(&id) {
            e.file_stamps.push(Some(FileStamp {
                ino: 1,
                len: 16_384,
                mtime: 5,
                mtime_nsec: 0,
            }));
            e.flags.local_error = Some("stale".into());
        }
        let loc = object([
            ("ids", Value::from(1u64)),
            ("location", Value::from(dl_s)),
            ("move", Value::Bool(false)),
        ]);
        let plan = ctx.prepare_location(&loc)?;
        assert!(plan.drain_pending && !plan.disconnect);
        (plan.job)()(&mut ctx)?;
        let e = get(&ctx, id)?;
        assert!(
            !ctx.state.cache.has_torrent_blocks(id.0)
                && e.file_stamps.is_empty()
                && e.flags.local_error.is_none()
        );
        ctx.state.preserve_resume.insert(hash);
        let plan = ctx.prepare_remove(&object([("ids", Value::from(1u64))]))?;
        assert!(plan.disconnect && plan.drain_pending && get(&ctx, id)?.flags.is_deleting);
        (plan.job)()(&mut ctx)?;
        assert!(
            !ctx.state.preserve_resume.contains(&hash) && ctx.state.torrents.torrents.is_empty()
        );
        Ok(())
    }
}
