//! Advance torrent verification through bounded disk jobs.

use tr_codec::wire::ltep::UtMetadata;

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::peer::PeerConnectionId;
use crate::peer::wire::WireOptions;
use crate::session::io_faults::IoFault;
use crate::session::on_io::{
    MetadataServeDone, VerifyResult, can_serve_metadata, on_verify_result, prepare_metadata_serve,
    read_metadata_piece,
};
use crate::torrent::TorrentId;
use crate::torrent::completion::{Completeness, completeness, paths_equal};
use crate::torrent::verify::VerifyStep;

use super::{
    SessionActor, accepts_wire,
    actor_metadata::MetadataDiskDone,
    actor_persist::Completion,
    actor_work::{VerifyCompletion, VerifySlot},
};

#[path = "actor_verify_post.rs"]
pub(super) mod post;
#[path = "actor_verify_start.rs"]
mod start;

impl SessionActor {
    pub(super) fn serve_metadata(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        piece: u32,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let torrents = &self.inbox.state.torrents.torrents;
        let Some(entry) = torrents.get(&torrent).filter(|e| accepts_wire(e)) else {
            return Ok(());
        };
        let dir = &self.inbox.state.dirs.torrents;
        let Some((dir, hash, meta, total_size)) = prepare_metadata_serve(entry, dir, piece)? else {
            return self.send_metadata_msg(peer, UtMetadata::Reject { piece }, options, now);
        };
        let profile = self.inbox.config.profile;
        let sent = self.work.disk(
            DiskJobKind::Read,
            move || read_metadata_piece(&dir, hash, &meta, piece, profile),
            move |res| {
                Completion::Metadata(Box::new(MetadataDiskDone::Serve(MetadataServeDone {
                    peer,
                    torrent,
                    piece,
                    total_size,
                    bytes: res.and_then(std::convert::identity),
                })))
            },
        );
        if sent.is_err() {
            self.send_metadata_msg(peer, UtMetadata::Reject { piece }, options, now)?;
        }
        Ok(())
    }
    pub(super) fn finish_serve_metadata(&mut self, done: MetadataServeDone) {
        let torrents = &self.inbox.state.torrents.torrents;
        if self.network.peers_by_id.get(&done.peer) == Some(&done.torrent)
            && torrents.get(&done.torrent).is_some_and(can_serve_metadata)
        {
            let (options, now) = (self.wire_options(), self.now_utp());
            let _ = self.send_metadata_msg(done.peer, done.into_msg(), options, now);
        }
    }
    pub(super) fn finish_verify(&mut self, mut c: VerifyCompletion) {
        self.work.verifying = VerifySlot::Idle;
        self.count_verify_bytes(&c);
        self.network.dial.want_plans.remove(&c.id);
        let (id, vgen, now) = (c.id, c.generation, self.inbox.seams.clock.now_unix());
        if !self.inbox.state.torrents.verify.is_current(id, vgen) {
            if let Ok((ref mut next, ..)) = c.result {
                self.fold_verify_files(next.as_mut());
            }
            let t = self.tel();
            t.verify_superseded = t.verify_superseded.saturating_add(1);
            self.work.torrent_jobs.remove(&id);
            self.pump_layouts();
            return;
        }
        let (mut next, step, any_found, verified_root, _) = match c.result {
            Ok(v) => v,
            Err(error) => {
                self.work.torrent_jobs.remove(&id);
                self.fail_torrent_io(id, IoFault::Verify, &error.to_string(), now);
                self.pump_layouts();
                let _ = self.start_verify();
                return;
            }
        };
        self.fold_verify_files(next.as_mut());
        let st = &mut self.inbox.state;
        if any_found == Some(true)
            && let Some(h) = st.torrents.torrents.get(&id).map(|e| e.torrent.info_hash)
            && st.data_found_clears_preserve(&h)
            && let Some(e) = st.torrents.torrents.get_mut(&id)
        {
            e.flags.mark_dirty(&mut e.torrent);
        }
        if next.is_none()
            && any_found == Some(false)
            && let Some(hash) = self.preserved_unmounted_hash(id)
        {
            self.work.torrent_jobs.remove(&id);
            self.stop_faulted_torrent(id, now, |e| {
                e.flags.local_error = Some("No data found!".into());
            });
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id) {
                e.flags.clear_dirty(&mut e.torrent);
            }
            self.inbox.state.enter_preserve_resume(hash);
            self.pump_layouts();
            let _ = self.start_verify();
            return;
        }
        if next.is_none()
            && let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id)
        {
            for piece in 0..entry.torrent.blocks.piece_count() {
                crate::torrent::verify::apply_piece_result(&mut entry.torrent, piece, false);
            }
            entry.torrent.mark_changed(now);
            entry.flags.mark_dirty(&mut entry.torrent);
        } else if let VerifyStep::Piece(piece, passed, _) = step {
            let _ = on_verify_result(
                &mut self.inbox.state.torrents,
                id,
                vgen,
                VerifyResult::Piece { piece, passed },
                now,
            );
            self.touch_view();
        }
        if matches!(step, VerifyStep::Finished | VerifyStep::Piece(_, _, true)) {
            let done = self.tel().verify_completed.saturating_add(1);
            self.tel().verify_completed = done;
            let torrents = &mut self.inbox.state.torrents;
            let finished = on_verify_result(torrents, id, vgen, VerifyResult::Finished, now);
            let finished = matches!(finished, Ok(true));
            let torrents = &self.inbox.state.torrents.torrents;
            let running = torrents
                .get(&id)
                .filter(|e| e.torrent.state == crate::torrent::TorrentState::Running)
                .map(|e| e.torrent.info_hash);
            let (mut pending_move, mut in_dl) = (false, false);
            if let Some(e) = torrents.get(&id)
                && let Some(inc) = e.resume.incomplete_dir.as_deref().filter(|d| !d.is_empty())
                && completeness(e) != Completeness::Leech
            {
                let dl = e.resume.download_dir.as_deref().unwrap_or_default();
                let vr = verified_root.as_deref().and_then(|p| p.to_str());
                in_dl = vr.is_some_and(|vr| paths_equal(vr, dl)) || paths_equal(inc, dl);
                pending_move = !in_dl;
            }
            if finished && let Some(hash) = running {
                let ann = &mut self.network.discovery.announcer;
                if !ann.is_running(hash) {
                    ann.queue_event(hash, AnnounceEvent::Started, now);
                }
            }
            if finished
                && in_dl
                && let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id)
            {
                e.resume.incomplete_dir = None;
                e.flags.mark_dirty(&mut e.torrent);
            }
            let move_prev = (finished && pending_move).then(|| self.previous_completeness(id));
            self.refresh_verified_paths(id, now, finished, move_prev, verified_root);
            self.promote_queued(now);
            self.touch_view();
            let _ = self.start_verify();
            return;
        }
        if let Some(work) = next {
            // A queued remove fences the torrent: pause between steps so the remove can run.
            let fenced = self.work.mutation_fence.contains(&id);
            if fenced || self.work.reserve().is_err() || !self.work.disk.has_capacity() {
                self.work.torrent_jobs.remove(&id);
                self.work.verifying = VerifySlot::Paused(id, vgen, work);
                self.pump_layouts();
            } else {
                let progress = work.progress();
                let open = work.files.open_count();
                let job = move || Ok(start::step_verify_work(work));
                if self.dispatch_verify(id, vgen, progress, open, job).is_err() {
                    self.work.torrent_jobs.remove(&id);
                    self.pump_layouts();
                }
            }
        } else {
            self.work.torrent_jobs.remove(&id);
            self.pump_layouts();
        }
    }
    pub(super) fn promote_queued(&mut self, now: i64) {
        let mut ann = self.inbox.state.torrents.promote_queued(now);
        for (qid, qhash) in ann.drain(..) {
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&qid)
                && e.torrent.completed_blocks.count() > 0
            {
                e.flags.needs_tamper_check = true;
            }
            let ann = &mut self.network.discovery.announcer;
            if !ann.is_running(qhash) {
                ann.queue_event(qhash, AnnounceEvent::Started, now);
            }
            self.prepare_layout(qid);
            self.touch_view();
        }
    }
}

#[cfg(test)]
mod rebind_tests {
    use tr_codec::{Port, json::Value};

    use crate::seams::ManualClock;
    use crate::session::actor::SessionActor;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::settings::SettingsChange;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn bind_any_v4(a: &mut SessionActor) -> Result<u16, Box<dyn std::error::Error>> {
        let mut last = None;
        for _ in 0..8 {
            match a.apply_settings(change("0.0.0.0", 0)).await {
                Ok(()) => return Ok(a.network.port.ok_or("bound port")?.get()),
                Err(err) => last = Some(err),
            }
        }
        Err(last.ok_or("bind_any_v4 failed")?.into())
    }
    fn change(v4: &str, port: u16) -> SettingsChange {
        let pairs = [
            ("bind_address_ipv4", Value::from(v4)),
            ("bind_address_ipv6", Value::from("")),
            ("peer_port", Value::from(u64::from(port))),
            ("dht_enabled", Value::from(false)),
            ("lpd_enabled", Value::from(false)),
            ("port_forwarding_enabled", Value::from(false)),
        ];
        let raw = Value::Object(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect());
        SettingsChange {
            raw,
            rebind: true,
            network_flags_changed: false,
        }
    }
    #[tokio::test(flavor = "current_thread")]
    async fn c14_03_same_port_rebind_succeeds_and_failed_rebind_rolls_back() -> TestResult {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "c1403")?;
        let orig_origin = actor.network.timers.origin();
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
        let p1 = bind_any_v4(&mut actor).await?;
        let expected1 = Port::new(p1)?;
        let id_key = (actor.network.peer_id, actor.network.tracker_key);
        assert_eq!(actor.network.port, Some(expected1));
        assert_eq!(actor.network.timers.origin(), orig_origin);
        let ok_state = |a: &SessionActor, p: Port| {
            assert_eq!(a.network.port, Some(p));
            assert!(a.session_view().tcp_enabled);
            assert_eq!((a.network.peer_id, a.network.tracker_key), id_key);
            assert_eq!(a.network.timers.origin(), orig_origin);
        };
        actor.apply_settings(change("127.0.0.1", p1)).await?;
        ok_state(&actor, expected1);
        let _c1 = tokio::net::TcpStream::connect(("127.0.0.1", p1)).await?;
        assert!(actor.network.tcp.recv().await.is_some());
        let p2 = bind_any_v4(&mut actor).await?;
        assert!(actor.apply_settings(change("192.0.2.1", p2)).await.is_err());
        ok_state(&actor, Port::new(p2)?);
        let _c2 = tokio::net::TcpStream::connect(("127.0.0.1", p2)).await?;
        assert!(actor.network.tcp.recv().await.is_some());
        tokio::join!(
            actor.network.sockets.shutdown(),
            actor.network.tasks.shutdown()
        );
        Ok(())
    }
}
