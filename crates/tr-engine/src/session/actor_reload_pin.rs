#![forbid(unsafe_code)]

//! Boot-pinned security policy, deferred SIGHUP reload state, and actor helper logs.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;

use tr_codec::{InfoHash, json::Value};

use crate::error::EngineError;
use crate::net::proxy::ProxyConfig;
use crate::peer::{PeerAddr, PeerConnectionId, utp::UtpConnectionId};
use crate::session::actor::SessionActor;
use crate::session::actor::actor_commands::respond;
use crate::session::actor::actor_dial::WantPlan;
use crate::session::actor::actor_network::HandshakeReady;
use crate::session::{EngineConfig, EngineHandleError, Reply};

#[derive(Default)]
pub(in crate::session::actor) struct RemovedLog {
    pub(in crate::session::actor) by_age: BTreeSet<(i64, u32)>,
}

impl RemovedLog {
    /// Drops entries recorded at or before `cutoff`.
    pub(in crate::session::actor) fn prune(&mut self, cutoff: i64) {
        if self.by_age.first().is_some_and(|&(at, _)| at <= cutoff) {
            self.by_age.retain(|&(at, _)| at > cutoff);
        }
    }

    /// Sorted, deduplicated ids removed at or after `cutoff`.
    pub(in crate::session::actor) fn since(&self, cutoff: i64) -> Vec<u32> {
        let mut ids: Vec<_> = self.by_age.range((cutoff, 0)..).map(|p| p.1).collect();
        ids.dedup();
        ids
    }

    pub(in crate::session::actor) fn push(&mut self, id: u32, at: i64) {
        self.by_age.insert((at, id));
    }
}

pub(in crate::session::actor) struct DialState {
    pub(in crate::session::actor) proxy: Option<ProxyConfig>,
    /// Outbound uTP dials: `(info_hash, peer, transport_connected)`.
    pub(in crate::session::actor) waiting: BTreeMap<UtpConnectionId, (InfoHash, PeerAddr, bool)>,
    pub(in crate::session::actor) in_flight_proxy: BTreeSet<(InfoHash, SocketAddr)>,
    pub(in crate::session::actor) cursor: BTreeMap<PeerConnectionId, u32>,
    pub(in crate::session::actor) want_plans: BTreeMap<crate::torrent::TorrentId, WantPlan>,
}

impl DialState {
    pub(in crate::session::actor) fn new(
        config: &EngineConfig,
        env: &crate::seams::EnvMode,
    ) -> Result<Self, EngineError> {
        let url = config.raw_settings.get("proxy_url").and_then(Value::as_str);
        let proxy = ProxyConfig::from_settings(url, env)?;
        Ok(Self {
            proxy,
            waiting: BTreeMap::new(),
            in_flight_proxy: BTreeSet::new(),
            cursor: BTreeMap::new(),
            want_plans: BTreeMap::new(),
        })
    }
}

pub(in crate::session::actor) struct DialDone {
    pub(in crate::session::actor) target: (InfoHash, SocketAddr),
    pub(in crate::session::actor) result: Result<HandshakeReady, EngineError>,
    pub(in crate::session::actor) retry: Option<crate::session::listeners::HandshakeRetry>,
    pub(in crate::session::actor) proxy_ok: Option<bool>,
}

/// Boot-pinned security controls and deferred reload/remove queues while a save is in flight.
pub(in crate::session::actor) struct ReloadPin {
    allow_scripts: bool,
    hook_root: Option<PathBuf>,
    allow_private_fetch: bool,
    allow_any_fetch_target: bool,
    allowed_redirect_origins: Vec<String>,
    live_rpc_port: u16,
    deferred: Option<(EngineConfig, Reply<()>)>,
    deferred_removes: VecDeque<(Value, Reply<Value>)>,
}

impl ReloadPin {
    pub(in crate::session::actor) fn from_boot(config: &EngineConfig) -> Result<Self, EngineError> {
        let port = config
            .raw_settings
            .get("rpc_port")
            .or_else(|| config.raw_settings.get("rpc-port"))
            .and_then(Value::as_u64)
            .unwrap_or(9091);
        let live_rpc_port = u16::try_from(port).map_err(io::Error::other)?;
        Ok(Self {
            allow_scripts: config.allow_scripts,
            hook_root: config.hook_root.clone(),
            allow_private_fetch: config.allow_private_fetch,
            allow_any_fetch_target: config.allow_any_fetch_target,
            allowed_redirect_origins: config.allowed_redirect_origins.clone(),
            live_rpc_port,
            deferred: None,
            deferred_removes: VecDeque::new(),
        })
    }

    pub(in crate::session::actor) fn live_rpc_port(&self) -> u16 {
        self.live_rpc_port
    }

    pub(in crate::session::actor) fn allow_private_fetch(&self) -> bool {
        self.allow_private_fetch
    }

    pub(in crate::session::actor) fn allow_any_fetch_target(&self) -> bool {
        self.allow_any_fetch_target
    }

    pub(in crate::session::actor) fn allowed_redirect_origins(&self) -> &[String] {
        &self.allowed_redirect_origins
    }

    pub(in crate::session::actor) fn matches_boot(&self, config: &EngineConfig) -> bool {
        config.allow_scripts == self.allow_scripts
            && config.hook_root == self.hook_root
            && config.allow_private_fetch == self.allow_private_fetch
            && config.allow_any_fetch_target == self.allow_any_fetch_target
            && config.allowed_redirect_origins == self.allowed_redirect_origins
    }

    pub(in crate::session::actor) fn defer(
        &mut self,
        config: EngineConfig,
        reply: Reply<()>,
    ) -> Option<(EngineConfig, Reply<()>)> {
        self.deferred.replace((config, reply))
    }

    pub(in crate::session::actor) fn take_deferred(&mut self) -> Option<(EngineConfig, Reply<()>)> {
        self.deferred.take()
    }

    pub(in crate::session::actor) fn defer_remove(
        &mut self,
        args: Value,
        reply: Reply<Value>,
    ) -> Result<(), Reply<Value>> {
        if self.deferred_removes.len() >= crate::session::ENGINE_COMMAND_CAPACITY {
            return Err(reply);
        }
        self.deferred_removes.push_back((args, reply));
        Ok(())
    }

    pub(in crate::session::actor) fn take_deferred_removes(
        &mut self,
    ) -> VecDeque<(Value, Reply<Value>)> {
        std::mem::take(&mut self.deferred_removes)
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn drain_deferred_removes(&mut self) {
        for (args, reply) in self.reload_pin.take_deferred_removes() {
            if self.work.closing {
                respond(reply, Err(EngineHandleError::Closed.into()));
            } else {
                self.torrent_disk(reply, |ctx| ctx.prepare_remove(&args));
            }
        }
    }

    pub(in crate::session::actor) async fn drain_deferred_reload(&mut self) {
        let Some((config, reply)) = self.reload_pin.take_deferred() else {
            return;
        };
        if self.work.closing {
            respond(reply, Err(EngineHandleError::Closed.into()));
            return;
        }
        self.reload(config, reply).await;
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::oneshot;
    use tr_codec::json::Value;

    use crate::error::EngineError;
    use crate::seams::ManualClock;
    use crate::session::actor::SessionActor;
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::{EngineConfig, EngineHandleError};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn drain_actor(actor: &mut SessionActor) -> TestResult {
        while actor.work.pending > 0 || actor.work.saving || actor.work.reloading_blocklist {
            actor.work.disk.pump();
            let ev = actor.work.completed.recv().await.ok_or("closed")?;
            actor.work.pending = actor.work.pending.saturating_sub(1);
            actor.on_completion(ev).await;
        }
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn boot_security_pin_rejects_loosening_and_pins_live_rpc_port() -> TestResult {
        let clock = ManualClock::new(200_000_000);
        let (mut actor, tmp) = make_actor(&clock, "reload-pin")?;
        let base = actor.inbox.config.clone();
        let edits: [fn(&mut EngineConfig, &std::path::Path); 5] = [
            |c, _| c.allow_scripts = true,
            |c, p| c.hook_root = Some(p.to_path_buf()),
            |c, _| c.allow_private_fetch = true,
            |c, _| c.allow_any_fetch_target = true,
            |c, _| c.allowed_redirect_origins = vec!["http://evil.example".into()],
        ];
        for edit in edits {
            let mut bad = base.clone();
            edit(&mut bad, &tmp.0);
            let (tx, rx) = oneshot::channel();
            actor.reload(bad, tx).await;
            assert!(matches!(rx.await?, Err(EngineError::PrivacyBlocked(_))));
        }
        // Changing rpc_port in settings.json on reload must NOT unprotect the live boot RPC port.
        let mut changed_rpc = base;
        let obj = changed_rpc
            .raw_settings
            .as_object_mut()
            .ok_or("settings object")?;
        obj.insert("rpc_port".into(), Value::from(9999u64));
        let (tx, rx) = oneshot::channel();
        actor.reload(changed_rpc, tx).await;
        drain_actor(&mut actor).await?;
        rx.await??;
        assert_eq!(actor.reload_pin.live_rpc_port(), 9091);
        let err = actor
            .ssrf_policy()?
            .check_target("127.0.0.1:9091".parse()?)
            .err()
            .ok_or("expected local RPC SSRF block")?;
        assert!(err.to_string().contains("local RPC service"), "{err}");
        actor.network.sockets.shutdown().await;
        actor.network.tasks.shutdown().await;
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn reload_defers_while_saving_and_runs_latest_when_save_finishes() -> TestResult {
        let clock = ManualClock::new(200_000_000);
        let (mut actor, _tmp) = make_actor(&clock, "reload-defer")?;
        actor.save_state(&mut None)?;
        assert!(actor.work.saving);

        let with_down = |v: u64| -> Result<EngineConfig, &'static str> {
            let mut c = actor.inbox.config.clone();
            let m = c.raw_settings.as_object_mut().ok_or("settings object")?;
            m.insert("speed_limit_down".into(), Value::from(v));
            Ok(c)
        };
        let (cfg1, cfg2) = (with_down(111)?, with_down(222)?);
        let (tx1, mut rx1) = oneshot::channel();
        actor.reload(cfg1, tx1).await;
        assert!(rx1.try_recv().is_err());
        let (tx2, mut rx2) = oneshot::channel();
        actor.reload(cfg2, tx2).await;
        let superseded = rx1.await?.err().ok_or("expected superseded error")?;
        assert_eq!(
            EngineHandleError::from_engine_error(&superseded),
            Some(EngineHandleError::Busy)
        );
        assert!(rx2.try_recv().is_err());
        drain_actor(&mut actor).await?;
        rx2.await??;
        let got = actor
            .inbox
            .config
            .raw_settings
            .get("speed_limit_down")
            .and_then(Value::as_u64);
        assert_eq!(got, Some(222));
        actor.network.sockets.shutdown().await;
        actor.network.tasks.shutdown().await;
        Ok(())
    }
}
