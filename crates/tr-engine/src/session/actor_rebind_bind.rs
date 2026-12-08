#![forbid(unsafe_code)]

//! Async listener rebind with socket-task drain, rollback, and session identity preservation.

use std::io::ErrorKind;
use std::mem::{replace, swap, take};
use std::{net::IpAddr, time::Duration};

use tokio::{sync::mpsc, time::Instant};
use tr_codec::{Port, json::Value};

use super::busy_dns;
use crate::discovery::portmap::Portmap;
use crate::error::EngineError;
use crate::net::{bind::BindAddresses, proxy::ProxyConfig, udp_mux::UdpTx};
use crate::session::actor::{Network, SessionActor};
use crate::session::listeners::{UdpIngressReceiver, dht_event_channel};
use crate::session::{EngineConfig, layout_queue::LayoutQueue};

pub(super) fn str_setting<'a>(src: &'a Value, key: &str) -> &'a str {
    src.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn ip_clash(a: Option<IpAddr>, b: Option<IpAddr>) -> bool {
    matches!((a, b), (Some(x), Some(y)) if x == y || x.is_unspecified() || y.is_unspecified())
}

async fn unmap_portmap(pm: Option<Portmap>) {
    if let Some(pm) = pm {
        let _ = pm.shutdown(Instant::now() + Duration::from_secs(2)).await;
    }
}

impl SessionActor {
    async fn start_rebind(&mut self, cfg: &EngineConfig, ov: bool) -> Result<Network, EngineError> {
        let rpc = self.reload_pin.live_rpc_port();
        let dns = self.work.dns.as_mut().ok_or_else(busy_dns)?;
        let (st, s) = (&self.inbox.state, &self.inbox.seams);
        let mut res = Network::start(cfg, st, s, dns, rpc);
        if !cfg!(target_os = "linux") && ov {
            for _ in 0..8 {
                if !matches!(&res, Err(EngineError::Io(e)) if e.kind() == ErrorKind::AddrInUse) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(25)).await;
                res = Network::start(cfg, st, s, dns, rpc);
            }
        }
        res
    }

    fn disconnect_all(&mut self) {
        for peer in self.network.peers_by_id.keys().copied().collect::<Vec<_>>() {
            self.disconnect(peer);
        }
    }

    /// Swap listeners (TCP/UDP/LPD/portmap/DHT) while keeping layouts, metadata and announcer.
    pub(in crate::session::actor) async fn rebind_network(
        &mut self,
        raw: Value,
    ) -> Result<(), EngineError> {
        let mut config = self.inbox.config.clone();
        config.raw_settings = raw;
        if self.work.dns.is_none() {
            return Err(busy_dns());
        }
        let url = config.raw_settings.get("proxy_url").and_then(Value::as_str);
        let _ = ProxyConfig::from_settings(url, &self.inbox.seams.env)?;
        let prior_port = self.network.port;
        let overlap = self
            .parse_binding(&config.raw_settings)
            .is_some_and(|(_, o)| o);
        if overlap {
            self.drop_sockets().await;
        }
        // Fallible bind happens before teardown unless the new IP/port overlaps live sockets.
        let next = match self.start_rebind(&config, overlap).await {
            Ok(next) => next,
            Err(err) => {
                if overlap {
                    self.rollback_network(prior_port).await;
                }
                return Err(err);
            }
        };
        self.install_network(next, config.raw_settings).await;
        Ok(())
    }

    fn schedule_rebind_retry(&mut self, prior_port: Option<Port>) {
        self.network.local.rebind_retry =
            Some((prior_port, Instant::now() + Duration::from_secs(5)));
    }

    pub(in crate::session::actor) async fn rollback_network(&mut self, prior_port: Option<Port>) {
        self.note_vpn_rollback();
        if self.work.dns.is_none() {
            return self.schedule_rebind_retry(prior_port);
        }
        let base = self.inbox.config.clone();
        let mut rollback = base.clone();
        let rs = &mut rollback.raw_settings;
        let was_zero = rs.get("peer_port").and_then(Value::as_u64) == Some(0);
        let restored = if was_zero
            && let Some(port) = prior_port
            && let Some(map) = rs.as_object_mut()
        {
            map.insert("peer_port".into(), Value::from(u64::from(port.get())));
            match self.start_rebind(&rollback, true).await {
                Ok(net) => Ok(net),
                Err(_) => self.start_rebind(&base, true).await,
            }
        } else {
            self.start_rebind(&base, true).await
        };
        match restored {
            Ok(net) => {
                self.install_network(net, self.inbox.config.raw_settings.clone())
                    .await
            }
            Err(err) => {
                log::warn!("Rollback rebind failed to restore prior listeners: {err}");
                self.schedule_rebind_retry(prior_port);
            }
        }
    }

    pub(in crate::session::actor) async fn maybe_retry_rebind(&mut self) {
        if !self.work.closing
            && self.network.port.is_none()
            && let Some((prior_port, at)) = self.network.local.rebind_retry
            && Instant::now() >= at
        {
            self.network.local.rebind_retry = None;
            self.rollback_network(prior_port).await;
        }
    }

    async fn install_network(&mut self, mut next: Network, raw: Value) {
        next.local.generation = self.network.local.generation.wrapping_add(1);
        next.local.lpd_gen = self.network.local.lpd_gen.wrapping_add(1);
        next.local.rebind_retry = None;
        self.disconnect_all();
        let mut old = replace(&mut self.network, next);
        // Old UDP txids die with the old socket: reset in-flight markers, drop the jobs.
        old.discovery.announcer.abort_udp_in_flight();
        old.tracker_jobs.clear();
        let net = &mut self.network;
        (net.peer_id, net.tracker_key, net.layout_epoch) =
            (old.peer_id, old.tracker_key, old.layout_epoch);
        net.timers.set_origin(old.timers.origin());
        if net.discovery.policy.binds() == old.discovery.policy.binds() {
            swap(&mut net.discovery.ip_cache, &mut old.discovery.ip_cache);
        }
        net.layouts = take(&mut old.layouts);
        net.metadata = take(&mut old.metadata);
        net.active_webseeds = take(&mut old.active_webseeds);
        net.layout_gen = take(&mut old.layout_gen);
        net.layout_queue = replace(&mut old.layout_queue, LayoutQueue::new(64));
        swap(&mut net.http_in_flight, &mut old.http_in_flight);
        swap(&mut net.http_cancel, &mut old.http_cancel);
        swap(&mut net.tls, &mut old.tls);
        swap(&mut net.strikes, &mut old.strikes);
        swap(&mut net.dns, &mut old.dns);
        for &id in old.local.layout_pending.keys() {
            net.layout_queue.remove(id);
            net.local.reserve_layout(id);
            net.layout_queue.enqueue(id);
        }
        // register_torrents reads the live settings; expose the new ones until apply commits them.
        let prior = replace(&mut self.inbox.config.raw_settings, raw);
        self.register_torrents();
        self.inbox.config.raw_settings = prior;
        let net = &mut self.network;
        swap(&mut net.discovery.announcer, &mut old.discovery.announcer);
        old.local.cancel_portmap();
        unmap_portmap(old.discovery.portmap.take()).await;
        old.sockets.shutdown().await;
        old.tasks.shutdown().await;
        old.handshakes.shutdown().await;
        self.pump_layouts();
    }

    async fn drop_sockets(&mut self) {
        self.disconnect_all();
        let n = &mut self.network;
        let old_pm = n.discovery.portmap.take();
        (n.discovery.lpd, n.discovery.dht, n.port) = (None, None, None);
        n.local.reset_portmap();
        n.local.reset_lpd();
        n.utp.set_enabled(false);
        let (tx, packets) = (UdpTx::channel().0, mpsc::channel(1).1);
        n.tcp = mpsc::channel(1).1;
        n.udp = UdpIngressReceiver { tx, packets };
        n.dht = dht_event_channel().1;
        let mut old_tasks = take(&mut n.tasks);
        let mut old_sockets = take(&mut n.sockets);
        let mut old_handshakes = take(&mut n.handshakes);
        unmap_portmap(old_pm).await;
        old_sockets.shutdown().await;
        old_tasks.shutdown().await;
        old_handshakes.shutdown().await;
    }

    pub(in crate::session::actor) fn parse_binding(&self, raw: &Value) -> Option<(bool, bool)> {
        let v4 = str_setting(raw, "bind_address_ipv4");
        let v6 = str_setting(raw, "bind_address_ipv6");
        let addresses = BindAddresses::parse(v4, v6, self.inbox.config.profile).ok()?;
        let port_val = raw.get("peer_port").map(|p| p.as_u64().unwrap_or(51413));
        let req = port_val.map(u16::try_from).transpose().ok()?;
        let same_port = match (req, self.network.port) {
            (Some(r), Some(live)) => r == live.get(),
            (None, None) => true,
            _ => false,
        };
        let old = self.network.discovery.policy.binds();
        let ov = ip_clash(
            old.effective_ipv4().map(IpAddr::V4),
            addresses.effective_ipv4().map(IpAddr::V4),
        ) || ip_clash(old.ipv6.map(IpAddr::V6), addresses.ipv6.map(IpAddr::V6));
        Some((
            same_port && addresses == old,
            req.is_some() && same_port && ov,
        ))
    }

    pub(in crate::session::actor) fn same_listener_binding(&self, raw: &Value) -> bool {
        let cfg = &self.inbox.config.raw_settings;
        self.parse_binding(raw).is_some_and(|(s, _)| s)
            && str_setting(cfg, "proxy_url") == str_setting(raw, "proxy_url")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::{DiscoveryPolicy, DiscoveryToggles};
    use crate::seams::{ManualClock, PrivacyProfile, RngMode};
    use crate::session::actor::actor_local::LocalCompletion;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::settings::SettingsChange;

    fn port_change(base: &Value, port: u16) -> Result<SettingsChange, &'static str> {
        let mut raw = base.clone();
        let obj = raw.as_object_mut().ok_or("obj")?;
        obj.insert("peer_port".into(), Value::from(u64::from(port)));
        Ok(SettingsChange {
            raw,
            rebind: true,
            network_flags_changed: false,
        })
    }

    #[tokio::test(flavor = "current_thread", start_paused = true)]
    async fn apply_settings_clears_rebind_retry_and_stale_portmap_unmaps()
    -> Result<(), Box<dyn std::error::Error>> {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "rebind-clr")?;
        let blocker = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let blocker2 = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let old_port = Port::new(blocker.local_addr()?.port())?;
        let busy_port = blocker2.local_addr()?.port();
        let raw_old = port_change(&actor.inbox.config.raw_settings, old_port.get())?.raw;
        actor.inbox.config.raw_settings = raw_old;
        actor.rollback_network(Some(old_port)).await;
        assert!(actor.network.local.rebind_retry.is_some());
        // Rejected change to another occupied port must keep pending recovery intact.
        let bad = port_change(&actor.inbox.config.raw_settings, busy_port)?;
        assert!(actor.apply_settings(bad).await.is_err());
        assert!(actor.network.port.is_none() && actor.network.local.rebind_retry.is_some());
        drop(blocker);
        tokio::time::advance(Duration::from_secs(6)).await;
        actor.maybe_retry_rebind().await;
        assert_eq!(actor.network.port, Some(old_port));
        assert!(actor.network.local.rebind_retry.is_none());
        // Successful replacement clears any pending retry cleanly.
        actor.network.port = None;
        actor.rollback_network(Some(Port::new(busy_port)?)).await;
        let change = port_change(&actor.inbox.config.raw_settings, 0)?;
        actor.apply_settings(change).await?;
        assert!(actor.network.port.is_some() && actor.network.local.rebind_retry.is_none());
        actor.network.port = None;
        tokio::time::advance(Duration::from_secs(6)).await;
        actor.maybe_retry_rebind().await;
        assert!(actor.network.port.is_none());
        drop(blocker2);
        let prof = PrivacyProfile::UpstreamCompat;
        let binds = BindAddresses::parse("127.0.0.1", "", prof)?;
        let pol = DiscoveryPolicy::new(prof, binds, DiscoveryToggles::default());
        let pm = Portmap::new(pol, old_port, &mut RngMode::Seeded(1))?;
        let stale = actor.network.local.generation.wrapping_sub(1);
        actor.finish_local(LocalCompletion::Portmap(stale, pm));
        assert!(actor.work.portmap_unmaps.join_next().await.is_some());
        tokio::join!(
            actor.network.sockets.shutdown(),
            actor.network.tasks.shutdown()
        );
        Ok(())
    }
}
