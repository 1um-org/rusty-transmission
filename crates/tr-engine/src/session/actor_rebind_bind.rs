#![forbid(unsafe_code)]

//! Async listener rebind with socket-task drain, rollback, and session identity preservation.

use std::mem::{replace, swap, take};
use std::net::IpAddr;

use tokio::sync::mpsc;
use tr_codec::Port;
use tr_codec::json::Value;

use crate::error::EngineError;
use crate::net::{bind::BindAddresses, proxy::ProxyConfig, udp_mux::UdpTx};
use crate::session::actor::{Network, SessionActor};
use crate::session::layout_queue::LayoutQueue;
use crate::session::listeners::{UdpIngressReceiver, dht_event_channel};

use super::busy_dns;

pub(super) fn str_setting<'a>(src: &'a Value, key: &str) -> &'a str {
    src.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn ip_clash(a: Option<IpAddr>, b: Option<IpAddr>) -> bool {
    matches!((a, b), (Some(x), Some(y)) if x == y || x.is_unspecified() || y.is_unspecified())
}

impl SessionActor {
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
        let live_rpc_port = self.reload_pin.live_rpc_port();
        let dns = self.work.dns.as_mut().ok_or_else(busy_dns)?;
        let (state, seams) = (&self.inbox.state, &self.inbox.seams);
        // Fallible bind happens before teardown unless the new IP/port overlaps live sockets.
        let next = match Network::start(&config, state, seams, dns, live_rpc_port) {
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

    async fn rollback_network(&mut self, prior_port: Option<Port>) {
        let Some(dns) = self.work.dns.as_mut() else {
            return;
        };
        let (state, seams, rpc) = (
            &self.inbox.state,
            &self.inbox.seams,
            self.reload_pin.live_rpc_port(),
        );
        let start = |cfg, dns: &mut crate::spawner::DnsProcPool| {
            Network::start(cfg, state, seams, dns, rpc)
        };
        let mut rollback = self.inbox.config.clone();
        let was_zero = rollback
            .raw_settings
            .get("peer_port")
            .and_then(Value::as_u64)
            == Some(0);
        let restored = if was_zero
            && let Some(port) = prior_port
            && let Some(map) = rollback.raw_settings.as_object_mut()
        {
            map.insert("peer_port".into(), Value::from(u64::from(port.get())));
            match start(&rollback, dns) {
                Ok(net) => Ok(net),
                Err(_) => start(&self.inbox.config, dns),
            }
        } else {
            start(&self.inbox.config, dns)
        };
        match restored {
            Ok(net) => {
                let raw = self.inbox.config.raw_settings.clone();
                self.install_network(net, raw).await;
            }
            Err(err) => log::warn!("Rollback rebind failed to restore prior listeners: {err}"),
        }
    }

    async fn install_network(&mut self, mut next: Network, raw: Value) {
        next.local.generation = self.network.local.generation.wrapping_add(1);
        next.local.lpd_gen = self.network.local.lpd_gen.wrapping_add(1);
        self.disconnect_all();
        let mut old = replace(&mut self.network, next);
        // Old UDP txids die with the old socket: reset in-flight markers, drop the jobs.
        old.discovery.announcer.abort_udp_in_flight();
        old.tracker_jobs.clear();
        let net = &mut self.network;
        net.peer_id = old.peer_id;
        net.tracker_key = old.tracker_key;
        net.timers.set_origin(old.timers.origin());
        if net.discovery.policy.binds() == old.discovery.policy.binds() {
            swap(&mut net.discovery.ip_cache, &mut old.discovery.ip_cache);
        }
        net.layouts = take(&mut old.layouts);
        net.metadata = take(&mut old.metadata);
        net.active_webseeds = take(&mut old.active_webseeds);
        net.layout_queue = replace(&mut old.layout_queue, LayoutQueue::new(64));
        net.layout_gen = take(&mut old.layout_gen);
        net.layout_epoch = old.layout_epoch;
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
        let ann = &mut self.network.discovery.announcer;
        swap(ann, &mut old.discovery.announcer);
        old.sockets.shutdown().await;
        old.tasks.shutdown().await;
        old.handshakes.shutdown().await;
        self.pump_layouts();
    }

    async fn drop_sockets(&mut self) {
        self.disconnect_all();
        let n = &mut self.network;
        (n.discovery.lpd, n.discovery.dht, n.discovery.portmap) = (None, None, None);
        n.local.reset_portmap();
        n.local.reset_lpd();
        let (tx, packets) = (UdpTx::channel().0, mpsc::channel(1).1);
        n.tcp = mpsc::channel(1).1;
        n.udp = UdpIngressReceiver { tx, packets };
        n.dht = dht_event_channel().1;
        let mut old_tasks = take(&mut n.tasks);
        let mut old_sockets = take(&mut n.sockets);
        let mut old_handshakes = take(&mut n.handshakes);
        n.port = None;
        n.utp.set_enabled(false);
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
        let (a, b) = (
            same_port && addresses == old,
            req.is_some() && same_port && ov,
        );
        Some((a, b))
    }

    pub(in crate::session::actor) fn same_listener_binding(&self, raw: &Value) -> bool {
        let cfg = &self.inbox.config.raw_settings;
        self.parse_binding(raw).is_some_and(|(s, _)| s)
            && str_setting(cfg, "proxy_url") == str_setting(raw, "proxy_url")
    }
}

#[cfg(test)]
mod tests {
    use tr_codec::Port;
    use tr_codec::json::Value;

    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::settings::SettingsChange;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn free_non_ephemeral_port(start: u16) -> Result<u16, Box<dyn std::error::Error>> {
        for p in start..start + 256 {
            let v6_tcp = std::net::TcpListener::bind(("::", p))
                .map_or_else(|e| e.kind() != std::io::ErrorKind::AddrInUse, |_| true);
            let v6_udp = std::net::UdpSocket::bind(("::", p))
                .map_or_else(|e| e.kind() != std::io::ErrorKind::AddrInUse, |_| true);
            if std::net::TcpListener::bind(("0.0.0.0", p)).is_ok()
                && std::net::UdpSocket::bind(("0.0.0.0", p)).is_ok()
                && v6_tcp
                && v6_udp
            {
                return Ok(p);
            }
        }
        Err(std::io::Error::other("could not allocate free non-ephemeral port").into())
    }

    fn change(v4: &str, port: u16) -> SettingsChange {
        SettingsChange {
            raw: Value::Object(
                [
                    ("bind_address_ipv4", Value::from(v4)),
                    ("bind_address_ipv6", Value::from("")),
                    ("peer_port", Value::from(u64::from(port))),
                    ("dht_enabled", Value::from(false)),
                    ("lpd_enabled", Value::from(false)),
                    ("port_forwarding_enabled", Value::from(false)),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v))
                .collect(),
            ),
            rebind: true,
            network_flags_changed: false,
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn c14_03_same_port_rebind_succeeds_and_failed_rebind_rolls_back() -> TestResult {
        let clock = ManualClock::new(200_000_000);
        let (mut actor, _tmp) = make_actor(&clock, "c1403")?;
        let orig_origin = actor.network.timers.origin();
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
        let base = 20_000u16 + u16::try_from(std::process::id() % 8_000).unwrap_or(0);
        let p1 = free_non_ephemeral_port(base)?;
        let expected1 = Port::new(p1)?;
        actor.apply_settings(change("0.0.0.0", p1)).await?;
        assert_eq!(actor.network.port, Some(expected1));
        assert_eq!(actor.network.timers.origin(), orig_origin);
        let (orig_peer_id, orig_key) = (actor.network.peer_id, actor.network.tracker_key);

        // Overlapping same-port rebind 0.0.0.0:P -> 127.0.0.1:P must succeed on current_thread.
        actor.apply_settings(change("127.0.0.1", p1)).await?;
        assert_eq!(actor.network.port, Some(expected1));
        assert!(actor.session_view().tcp_enabled);
        assert_eq!(
            (actor.network.peer_id, actor.network.tracker_key),
            (orig_peer_id, orig_key)
        );
        assert_eq!(actor.network.timers.origin(), orig_origin);
        let _c1 = tokio::net::TcpStream::connect(("127.0.0.1", p1)).await?;
        assert!(actor.network.tcp.recv().await.is_some());

        // Overlapping rebind to an unbindable IP on the same port must fail AND roll back live.
        let p2 = free_non_ephemeral_port(p1 + 1)?;
        let expected2 = Port::new(p2)?;
        actor.apply_settings(change("0.0.0.0", p2)).await?;
        assert!(actor.apply_settings(change("192.0.2.1", p2)).await.is_err());
        assert_eq!(actor.network.port, Some(expected2));
        assert!(actor.session_view().tcp_enabled);
        assert_eq!(
            (actor.network.peer_id, actor.network.tracker_key),
            (orig_peer_id, orig_key)
        );
        assert_eq!(actor.network.timers.origin(), orig_origin);
        let _c2 = tokio::net::TcpStream::connect(("127.0.0.1", p2)).await?;
        assert!(actor.network.tcp.recv().await.is_some());

        actor.network.sockets.shutdown().await;
        actor.network.tasks.shutdown().await;
        Ok(())
    }
}
