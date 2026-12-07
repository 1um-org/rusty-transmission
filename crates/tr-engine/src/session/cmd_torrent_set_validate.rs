#![forbid(unsafe_code)]

//! Validation helpers and limit/DND utilities for `torrent-set`.

use tr_codec::json::Value;

use crate::bandwidth::BandwidthTree;
use crate::error::EngineError;
use crate::session::cmd_torrent::cmd_torrent_source::number;
use crate::session::cmd_torrent::{command_error, invalid};
use crate::session::{EngineConfig, settings};
use crate::torrent::limits::{LimitMode, SessionLimitValues, TorrentLimits};
use crate::torrent::state::TorrentEntry;

pub(super) fn parse_group<'a>(
    bw: &BandwidthTree,
    args: &'a Value,
) -> Result<Option<&'a str>, EngineError> {
    let Some(raw) = args.get("group").and_then(Value::as_str) else {
        return Ok(None);
    };
    bw.check_group_assignment(raw)
        .map_err(|e| invalid(e.to_string()))?;
    Ok(Some(raw.trim()))
}

pub(super) fn file_count(entry: &TorrentEntry) -> usize {
    entry.torrent.metainfo.as_ref().map_or(0, |m| m.files.len())
}

pub(super) fn check_piece(entry: &TorrentEntry, piece: Option<u32>) -> Result<(), EngineError> {
    if piece.is_some_and(|piece| piece >= entry.torrent.blocks.piece_count()) {
        return Err(invalid(
            "sequential download start is outside the torrent piece range",
        ));
    }
    Ok(())
}

pub(super) fn defaults(config: &EngineConfig) -> SessionLimitValues {
    let raw = &config.raw_settings;
    SessionLimitValues {
        download_bps: settings::number(raw, "speed_limit_down", 100).saturating_mul(1000),
        upload_bps: settings::number(raw, "speed_limit_up", 100).saturating_mul(1000),
        seed_ratio: raw
            .get("ratio_limit")
            .and_then(Value::as_f64)
            .unwrap_or(2.0),
        seed_idle_minutes: u16::try_from(settings::number(raw, "idle_seeding_limit", 30))
            .unwrap_or(u16::MAX),
    }
}

#[derive(Default, PartialEq)]
pub(super) struct LimitEdits {
    download: Option<u64>,
    upload: Option<u64>,
    download_limited: Option<bool>,
    upload_limited: Option<bool>,
    honors_session: Option<bool>,
    idle: Option<u16>,
    idle_mode: Option<LimitMode>,
    ratio: Option<f64>,
    ratio_mode: Option<LimitMode>,
}

impl LimitEdits {
    pub(super) fn parse(args: &Value) -> Result<Self, EngineError> {
        let flag = |key| args.get(key).and_then(Value::as_bool);
        let ratio = args.get("seed_ratio_limit").and_then(Value::as_f64);
        if ratio.is_some_and(|value| !value.is_finite() || value < 0.0) {
            return Err(invalid("invalid seed_ratio_limit"));
        }
        Ok(Self {
            download: number::<u64>(args, "download_limit")?,
            upload: number::<u64>(args, "upload_limit")?,
            download_limited: flag("download_limited"),
            upload_limited: flag("upload_limited"),
            honors_session: flag("honors_session_limits"),
            idle: number(args, "seed_idle_limit")?,
            idle_mode: limit_mode(args, "seed_idle_mode")?,
            ratio,
            ratio_mode: limit_mode(args, "seed_ratio_mode")?,
        })
    }

    pub(super) fn apply(&self, limits: &mut TorrentLimits) -> Result<(), EngineError> {
        for (limit, speed, enabled) in [
            (&mut limits.download, self.download, self.download_limited),
            (&mut limits.upload, self.upload, self.upload_limited),
        ] {
            if let Some(speed) = speed {
                limit.desired_bps = speed.saturating_mul(1000);
            }
            if let Some(enabled) = enabled {
                limit.enabled = enabled;
            }
        }
        if let Some(honors) = self.honors_session {
            limits.set_honors_session_limits(honors);
        }
        if let Some(idle) = self.idle {
            limits.idle_minutes = idle;
        }
        if let Some(mode) = self.idle_mode {
            limits.idle_mode = mode;
        }
        if let Some(ratio) = self.ratio {
            limits.set_seed_ratio(ratio).map_err(command_error)?;
        }
        if let Some(mode) = self.ratio_mode {
            limits.ratio_mode = mode;
        }
        Ok(())
    }
}

fn limit_mode(args: &Value, key: &str) -> Result<Option<LimitMode>, EngineError> {
    number::<u8>(args, key)?
        .map(|mode| match mode {
            0 => Ok(LimitMode::Global),
            1 => Ok(LimitMode::Single),
            2 => Ok(LimitMode::Unlimited),
            _ => Err(invalid(format!("invalid {key}"))),
        })
        .transpose()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::{fs, path::PathBuf};

    use tr_codec::crypto::sha1_digest;
    use tr_codec::json::Value;
    use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};

    use crate::seams::{EngineSeams, EnvMode, PrivacyProfile, StorageRoots};
    use crate::session::cmd_torrent::{TorrentCommands, object, parse_ids};
    use crate::session::init::StartupState;
    use crate::session::{EngineConfig, EngineHandleError, TorrentAction};
    use crate::torrent::lifecycle::AddTorrentParams;
    use crate::torrent::{TorrentId, TorrentState};

    type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn add_one(
        st: &mut StartupState,
        dl: &str,
        name: &str,
        files: &[(&str, u64)],
    ) -> Res<TorrentId> {
        let total: usize = files.iter().map(|(_, n)| *n as usize).sum();
        let pieces = total.div_ceil(16_384);
        let hashes: Vec<_> = (0..pieces)
            .map(|i| sha1_digest(&vec![i as u8 + 1; 16_384]))
            .collect();
        let bytes = makemeta(&MakemetaInput {
            name,
            files,
            piece_size: 16_384,
            piece_hashes: &hashes,
            ..Default::default()
        })?;
        let meta = parse_torrent(&bytes)?;
        let hash = meta.info_hash.ok_or("hash")?;
        Ok(st.torrents.add(AddTorrentParams {
            info_hash: hash,
            metainfo: Some(meta),
            resume_bytes: None,
            is_new_torrent: false,
            ctor_paused: Some(true),
            download_dir: dl.to_owned(),
            incomplete_dir: None,
            now_unix: 10,
            has_local_data_override: None,
        })?)
    }

    #[test]
    fn f21_prevalidate_dnd_skip_relocating_skip_and_verify_on_start() -> Res {
        let ns = std::time::UNIX_EPOCH.elapsed()?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-f21-{}-{ns}", std::process::id()));
        let (cfg_dir, dl) = (root.join("cfg"), root.join("dl"));
        fs::create_dir_all(&cfg_dir)?;
        fs::create_dir_all(&dl)?;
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
        let dl_s = dl.to_string_lossy().into_owned();
        let t1 = add_one(
            &mut st,
            &dl_s,
            "two",
            &[("a.bin", 16_384), ("b.bin", 16_384)],
        )?;
        let t2 = add_one(&mut st, &dl_s, "one", &[("c.bin", 16_384)])?;
        let mut disc = crate::session::cmd_torrent::cmd_torrent_set::test_discovery()?;
        let mut ctx = TorrentCommands {
            state: &mut st,
            config: &cfg,
            seams: &seams,
            discovery: &mut disc,
            dns: None,
            torrent_jobs: &jobs,
        };
        fn get<'a>(
            c: &'a TorrentCommands<'_>,
            id: TorrentId,
        ) -> Result<&'a crate::torrent::state::TorrentEntry, &'static str> {
            c.state.torrents.torrents.get(&id).ok_or("entry")
        }
        let both = Value::from(vec![Value::from(1u64), Value::from(2u64)]);
        let bad = object([
            ("ids", both.clone()),
            ("labels", Value::from(vec![Value::from("mutated")])),
            ("files_wanted", Value::from(vec![Value::from(1u64)])),
        ]);
        assert!(ctx.set(&bad).is_err() && get(&ctx, t1)?.resume.labels.is_empty());
        let (one, idx0) = (Value::from(1u64), Value::from(vec![Value::from(0u64)]));
        ctx.set(&object([
            ("ids", one.clone()),
            ("labels", Value::from(vec![Value::from("ok")])),
        ]))?;
        ctx.set(&object([
            ("ids", one.clone()),
            ("files_wanted", idx0.clone()),
        ]))?;
        assert_eq!(get(&ctx, t1)?.flags.dnd_epoch, 0);
        ctx.set(&object([("ids", one), ("files_unwanted", idx0)]))?;
        assert_eq!(get(&ctx, t1)?.flags.dnd_epoch, 1);
        if let Some(e) = ctx.state.torrents.torrents.get_mut(&t2) {
            e.torrent.state = TorrentState::Relocating(crate::disk::MoveJournal {
                info_hash: e.torrent.info_hash,
                source_root: dl.clone(),
                destination_root: dl.clone(),
                files: Vec::new(),
                phase: crate::disk::MovePhase::Copying,
            });
        }
        let err = ctx
            .action(&parse_ids(Some(&Value::from(2u64))), TorrentAction::Start)
            .err()
            .ok_or("busy")?;
        assert_eq!(
            EngineHandleError::from_engine_error(&err),
            Some(EngineHandleError::Busy)
        );
        let both_ids = parse_ids(Some(&both));
        ctx.action(&both_ids, TorrentAction::Start)?;
        assert_eq!(get(&ctx, t1)?.torrent.state, TorrentState::Running);
        assert!(matches!(
            get(&ctx, t2)?.torrent.state,
            TorrentState::Relocating(_)
        ));
        ctx.action(&both_ids, TorrentAction::Reannounce)?;
        ctx.action(&both_ids, TorrentAction::Stop)?;
        assert_eq!(get(&ctx, t1)?.torrent.state, TorrentState::Stopped);
        if let Some(e) = ctx.state.torrents.torrents.get_mut(&t1) {
            e.flags.needs_verify_on_start = true;
        }
        ctx.action(&parse_ids(Some(&Value::from(1u64))), TorrentAction::Start)?;
        let e1 = get(&ctx, t1)?;
        assert_eq!(e1.torrent.state, TorrentState::Verifying);
        assert!(e1.flags.start_when_stable && !e1.flags.needs_verify_on_start);
        Ok(())
    }
}
