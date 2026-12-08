//! Per-torrent row construction for `torrent_get`.

use std::path::Path;

use tr_codec::json::Value;

use crate::bandwidth::{BandwidthScope, Direction, TorrentKey};
use crate::session::actor::SessionActor;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::state::TorrentEntry;
use crate::view::TorrentGetFormat;

use super::actor_view_metrics::Lazy;
use super::actor_view_scratch::Scratch;
use crate::view::torrent_nested::PeerView;
use crate::view::torrent_scalars::{TorrentMetrics, TorrentView};

#[derive(Clone, Copy)]
pub(super) struct RowCtx<'d, 'f> {
    pub(super) fields: &'f [&'f str],
    pub(super) format: TorrentGetFormat,
    pub(super) now: i64,
    pub(super) dir: &'d Path,
    pub(super) limit_defaults: SessionLimitValues,
    pub(super) lazy: Lazy,
}

/// O(1) bytes still missing: completed block count, with the short last block accounted for.
pub(super) fn missing_bytes(torrent: &crate::torrent::Torrent) -> u64 {
    let (blocks, done) = (torrent.blocks, &torrent.completed_blocks);
    let last = blocks
        .block_count()
        .checked_sub(1)
        .filter(|&l| done.test(l as usize));
    let full = (done.count() as u64).saturating_sub(u64::from(last.is_some()));
    let have = full * u64::from(tr_codec::geometry::BlockInfo::BLOCK_SIZE)
        + last.map_or(0, |l| u64::from(blocks.block_size_at(l)));
    blocks.total_size().saturating_sub(have)
}

impl SessionActor {
    pub(super) fn project_rows<'a>(
        &'a self,
        entries: impl Iterator<Item = &'a TorrentEntry>,
        ctx: RowCtx<'_, '_>,
        offset: usize,
        max_rows: Option<usize>,
    ) -> (Vec<Value>, bool) {
        let take_cap = max_rows.map_or(usize::MAX, |n| n.saturating_add(1));
        let cap = max_rows.unwrap_or_else(|| entries.size_hint().0);
        let mut rows = Vec::with_capacity(cap);
        let mut has_more = false;
        let mut scratch = Scratch::default();
        let mut peers = Vec::new();
        for entry in entries.skip(offset).take(take_cap) {
            if max_rows.is_some_and(|n| rows.len() >= n) {
                has_more = true;
                break;
            }
            if ctx.lazy.needs_scratch() {
                self.fill_scratch(entry, ctx.lazy, &mut scratch);
                if ctx.lazy.peers {
                    self.fill_peer_views(entry.torrent.id, &mut peers);
                }
            }
            let view = self.torrent_view(
                entry,
                (&scratch, &peers),
                ctx.dir,
                ctx.limit_defaults,
                ctx.lazy,
            );
            rows.push(view.project(ctx.fields, ctx.format, ctx.now));
        }
        (rows, has_more)
    }

    pub(super) fn torrent_view<'a>(
        &'a self,
        entry: &'a TorrentEntry,
        (scratch, peers): (&'a Scratch<'a>, &'a [PeerView<'a>]),
        dir: &'a Path,
        limit_defaults: SessionLimitValues,
        lazy: Lazy,
    ) -> TorrentView<'a> {
        let state = &self.inbox.state;
        let id = entry.torrent.id;
        let scope = BandwidthScope::Torrent(TorrentKey::from(id));
        let swarm = if lazy.needs_swarm() {
            let mut s = self.network.book.swarm_stats(&self.network.manager, id);
            s.webseeds_sending_to_us = self.work.webseeds.sending_to(id);
            s
        } else if lazy.peers_connected {
            let n = self
                .network
                .manager
                .swarm(id)
                .map_or(0, |s| s.connected.len());
            crate::torrent::peers_stats::SwarmStats {
                peers_connected: u16::try_from(n).unwrap_or(u16::MAX),
                ..Default::default()
            }
        } else {
            Default::default()
        };
        let magnet = (!entry.torrent.has_metadata() && !state.magnets.is_empty())
            .then(|| state.magnets.get(&entry.torrent.info_hash))
            .flatten();
        let mut metrics = TorrentMetrics {
            magnet,
            swarm,
            queue_position: if lazy.queue_position {
                state.torrents.queue.get_pos(id)
            } else {
                0
            },
            rate_download: if lazy.rate_download || lazy.needs_rates() {
                self.rate(scope, Direction::Download)
            } else {
                0
            },
            rate_upload: if lazy.rate_upload || lazy.needs_rates() {
                self.rate(scope, Direction::Upload)
            } else {
                0
            },
            ..TorrentMetrics::default()
        };
        self.fill_lazy_metrics(entry, limit_defaults, lazy, &mut metrics);
        if lazy.needs_scratch() {
            Self::apply_scratch(scratch, peers, &mut metrics);
        }
        TorrentView {
            entry,
            queue: &state.torrents.queue_cfg,
            limit_defaults,
            torrent_dir: dir,
            metrics,
        }
    }
}

#[cfg(test)]
mod portmap_close_tests {
    use std::{
        net::{SocketAddr, SocketAddrV4},
        time::Duration,
    };
    use tr_codec::{Port, json::Value};

    use crate::discovery::{DiscoveryPolicy, DiscoveryToggles, portmap::Portmap};
    use crate::disk::DiskJobKind;
    use crate::net::bind::BindAddresses;
    use crate::seams::{ManualClock, PrivacyProfile};
    use crate::session::actor::actor_local::LocalCompletion;
    use crate::session::actor::actor_verify::post::memleak_tests::{Tmp, make_actor};
    use crate::session::actor::{Completion, SessionActor, WORK_CAPACITY};
    use crate::session::settings::SettingsChange;

    type TestRes<T = ()> = Result<T, Box<dyn std::error::Error>>;
    type PmCtx = (
        SessionActor,
        Tmp,
        tokio::net::UdpSocket,
        SocketAddrV4,
        DiscoveryPolicy,
        Port,
    );

    async fn pm_setup(tag: &str, p: u16) -> TestRes<PmCtx> {
        let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), tag)?;
        let router = tokio::net::UdpSocket::bind("127.0.0.1:0").await?;
        let SocketAddr::V4(raddr) = router.local_addr()? else {
            return Err("v4".into());
        };
        let prof = PrivacyProfile::UpstreamCompat;
        let binds = BindAddresses::parse("127.0.0.1", "", prof)?;
        let pol = DiscoveryPolicy::new(prof, binds, DiscoveryToggles::default());
        let port = Port::new(p)?;
        actor.network.port = Some(port);
        actor.network.discovery.policy = pol;
        let obj = actor.inbox.config.raw_settings.as_object_mut().ok_or("o")?;
        obj.insert("port_forwarding_enabled".into(), Value::Bool(true));
        Ok((actor, tmp, router, raddr, pol, port))
    }
    async fn disable_forwarding(actor: &mut SessionActor) -> TestRes {
        let mut raw = actor.inbox.config.raw_settings.clone();
        let obj = raw.as_object_mut().ok_or("obj")?;
        obj.insert("port_forwarding_enabled".into(), Value::Bool(false));
        let ch = SettingsChange {
            raw,
            rebind: false,
            network_flags_changed: true,
        };
        actor.apply_settings(ch).await?;
        Ok(())
    }
    fn fill_work(actor: &mut SessionActor, n: usize) -> TestRes {
        for _ in 0..n {
            actor
                .work
                .completion
                .try_send(Completion::FreeSpaceRefresh(-1))?;
        }
        actor.work.pending = n;
        Ok(())
    }
    async fn serve_natpmp_unmap(router: &tokio::net::UdpSocket, port: Port) -> TestRes<bool> {
        let mut buf = [0u8; 32];
        let (n, src) =
            tokio::time::timeout(Duration::from_secs(4), router.recv_from(&mut buf)).await??;
        assert!(n == 12 && buf.get(..2) == Some(&[0, 2]) && buf.get(8..12) == Some(&[0; 4]));
        let mut rep = [0u8; 16];
        if let Some(h) = rep.get_mut(..2) {
            h.copy_from_slice(&[0, 130]);
        }
        if let Some(p) = rep.get_mut(8..10) {
            p.copy_from_slice(&port.get().to_be_bytes());
        }
        router.send_to(&rep, src).await?;
        Ok(true)
    }

    #[tokio::test(flavor = "current_thread")]
    async fn close_after_disabling_forwarding_unmaps_inflight_gateway_lease() -> TestRes {
        let (mut actor, _tmp, router, raddr, pol, port) = pm_setup("pm-close", 51413).await?;
        let pm = Portmap::with_test_tcp_lease(pol, port, raddr).await?;
        let (gate_tx, gate_rx) = tokio::sync::oneshot::channel::<()>();
        let generation = actor.network.local.generation;
        actor.work.disk(
            DiskJobKind::Read,
            move || {
                let _ = gate_rx.blocking_recv();
                Ok(None)
            },
            move |res| {
                Completion::Local(Box::new(LocalCompletion::Gateway(
                    generation,
                    pm,
                    res.and_then(std::convert::identity),
                )))
            },
        )?;
        actor.network.local.portmap_busy = true;
        actor.work.portmap_in_flight = 1;
        disable_forwarding(&mut actor).await?;
        assert!(!actor.network.local.portmap_busy() && actor.work.portmap_in_flight == 1);
        let lock = actor.lock.try_clone()?;
        let dl = tokio::time::Instant::now() + Duration::from_secs(5);
        let srv = async {
            tokio::time::sleep(Duration::from_millis(20)).await;
            let _ = gate_tx.send(());
            serve_natpmp_unmap(&router, port).await
        };
        let (unmapped, report) = tokio::join!(srv, actor.shutdown(&lock, (dl, false)));
        assert!(unmapped? && !report.timed_out);
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn stale_portmap_unmap_succeeds_when_work_channel_full_without_dropping_jobs() -> TestRes
    {
        let (mut actor, _tmp, router, raddr, pol, port) = pm_setup("pm-full", 51414).await?;
        actor.network.discovery.portmap =
            Some(Portmap::with_test_tcp_lease(pol, port, raddr).await?);
        fill_work(&mut actor, WORK_CAPACITY - 1)?;
        let (gate_tx, gate_rx) = tokio::sync::oneshot::channel::<()>();
        actor.work.spawn(async move {
            let _ = gate_rx.await;
            Completion::FreeSpaceRefresh(42)
        })?;
        disable_forwarding(&mut actor).await?;
        assert!(actor.work.pending == WORK_CAPACITY && actor.work.portmap_in_flight == 0);
        assert!(serve_natpmp_unmap(&router, port).await?);
        assert!(actor.work.portmap_unmaps.join_next().await.is_some());
        let _ = gate_tx.send(());
        let mut saw_job = false;
        for _ in 0..WORK_CAPACITY {
            let ev = tokio::time::timeout(Duration::from_secs(2), actor.work.completed.recv())
                .await?
                .ok_or("closed")?;
            saw_job |= matches!(ev, Completion::FreeSpaceRefresh(42));
        }
        assert!(saw_job);
        // Full completion channel (WORK_CAPACITY / WORK_CAPACITY) still settles stale unmap cleanly.
        fill_work(&mut actor, WORK_CAPACITY)?;
        actor.unmap_stale_portmap(Portmap::with_test_tcp_lease(pol, port, raddr).await?);
        let lock = actor.lock.try_clone()?;
        let dl = tokio::time::Instant::now() + Duration::from_secs(5);
        let srv = async {
            tokio::time::sleep(Duration::from_millis(20)).await;
            serve_natpmp_unmap(&router, port).await
        };
        let (unmapped, report) = tokio::join!(srv, actor.shutdown(&lock, (dl, false)));
        assert!(unmapped? && !report.timed_out);
        Ok(())
    }
}
