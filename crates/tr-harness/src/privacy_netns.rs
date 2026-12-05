//! Docker orchestration for the isolated two-network privacy gate.

use std::io;
use std::time::Duration;

use serde_json::json;

use crate::HarnessError;
use crate::netns_pcap::Traffic;

#[path = "privacy_netns_docker.rs"]
pub(crate) mod docker;
#[path = "privacy_netns_http.rs"]
mod http;

pub use http::{Worker, worker};

use docker::{Fixture, HELPER, Result, docker, fail, product_image, result, rpc, stop, wait_for};

pub const RPC: &str = "127.0.0.1:9091";
const DIRECT: &str = "http://fixture.test:8080/announce";
const MAGNET: &str = "magnet:?xt=urn:btih:0123456789012345678901234567890123456789";
const PREFLIGHT: u32 = 15;

pub(crate) struct Netns {
    pub(crate) slot: u8,
    fixture: Fixture,
    vpn: String,
    physical: String,
    stub: String,
}

impl Netns {
    fn new(slot: u8) -> Result<Self> {
        let mut fixture = Fixture::new()?;
        let vpn = fixture.network("net-vpn", &format!("10.200.{}.0/24", 10 * slot + 1), &format!("fd00:200:{}1::/64", slot))?;
        let physical = fixture.network("net-phys", &format!("10.200.{}.0/24", 10 * slot + 2), &format!("fd00:200:{}2::/64", slot))?;
        let vpn_stub = v4(slot, 1, 10);
        let phys_stub = v4(slot, 2, 10);
        let stub = fixture.worker(
            &[
                "--network",
                &vpn,
                "--ip",
                &vpn_stub,
                "--ip6",
                &v6(slot, 1, 10),
                "--env",
                &format!("TR_NETNS_SLOT={slot}"),
            ],
            &["privacy-netns", "--stub-worker"],
        )?;
        connect(&physical, &stub, &phys_stub, &v6(slot, 2, 10))?;
        docker(&["start", &stub])?;
        wait_for(Duration::from_secs(10), || {
            Ok(docker(&[
                "exec",
                &stub,
                HELPER,
                "privacy-netns",
                "--http-worker",
                &format!("{vpn_stub}:8080"),
                "/payload",
            ])
            .is_ok())
        })?;
        Ok(Self {
            slot, fixture,
            vpn,
            physical,
            stub,
        })
    }

    fn daemon(
        &mut self,
        strict: bool,
        bind: &str,
        proxy: &str,
        allow: bool,
        discovery: bool,
    ) -> Result<String> {
        let profile = if strict {
            "vpn-strict"
        } else {
            "upstream-compat"
        };
        let private = if allow {
            "--allow-private-fetch"
        } else {
            "--allow-private-fetch=false"
        };
        let prod_platform = self.fixture.product_platform().to_owned();
        let id = self.fixture.create(
            &[
                "--platform",
                &prod_platform,
                "--network",
                &self.vpn,
                "--ip",
                &v4(self.slot, 1, 20),
                "--ip6",
                &v6(self.slot, 1, 20),
                "--dns",
                &v4(self.slot, 1, 10),
                "--cap-drop",
                "ALL",
                "--read-only",
                "--security-opt",
                "no-new-privileges",
                "--tmpfs",
                "/tmp",
                "--env",
                &format!("TR_PRIVACY_PROFILE={profile}"),
                "--env",
                &format!("TR_SETTING_BIND_ADDRESS_IPV4={bind}"),
                "--env",
                &format!("TR_SETTING_PROXY_URL={proxy}"),
                "--env",
                &format!("TR_SETTING_DHT_ENABLED={discovery}"),
                "--env",
                &format!("TR_SETTING_LPD_ENABLED={discovery}"),
                "--env",
                &format!("TR_SETTING_PORT_FORWARDING_ENABLED={discovery}"),
                "--env",
                "TR_SETTING_RPC_BIND_ADDRESS=127.0.0.1",
                "--env",
                "TR_SETTING_WATCH_DIR_ENABLED=false",
            ],
            &product_image(),
            &[private, "--log-debug"],
        )?;
        connect(&self.physical, &id, &v4(self.slot, 2, 20), &v6(self.slot, 2, 20))?;
        docker(&["start", &id])?;
        docker::ready(&id, Duration::from_secs(15))?;
        Ok(id)
    }

    fn observe(
        &mut self,
        daemon: &str,
        seconds: u32,
        trigger: impl FnOnce(&str) -> Result<()>,
    ) -> Result<Traffic> {
        self.observe_hash(daemon, seconds, None, trigger)
    }

    fn observe_hash(
        &mut self,
        daemon: &str,
        seconds: u32,
        hash: Option<&str>,
        trigger: impl FnOnce(&str) -> Result<()>,
    ) -> Result<Traffic> {
        let duration = seconds.to_string();
        let mut args = vec!["privacy-netns", "--capture-worker", &duration];
        args.extend(hash);
        let observer = self.fixture.worker(
            &[
                "--network",
                &format!("container:{daemon}"),
                "--cap-drop",
                "ALL",
                "--cap-add",
                "NET_RAW",
                "--security-opt",
                "no-new-privileges",
            ],
            &args,
        )?;
        docker(&["start", &observer])?;
        wait_for(Duration::from_secs(5), || {
            Ok(docker(&["logs", &observer])?
                .lines()
                .any(|line| line == "capture-ready"))
        })?;
        trigger(&observer)?;
        if docker(&["wait", &observer])? != "0" {
            return Err(fail("capture worker failed"));
        }
        let logs = docker(&["logs", &observer])?;
        let stats = logs
            .lines()
            .last()
            .ok_or_else(|| fail("capture returned no statistics"))?;
        let traffic = serde_json::from_str(stats).map_err(io::Error::other)?;
        docker(&["rm", &observer])?;
        Ok(traffic)
    }

    fn preflight(&mut self) -> Result<()> {
        let direct = self.daemon(false, &v4(self.slot, 1, 20), "", true, true)?;
        let stub = self.stub.clone();
        let mut traffic = self.observe(&direct, PREFLIGHT, |worker| {
            docker(&[
                "exec",
                &stub,
                HELPER,
                "privacy-netns",
                "--probe-worker",
                &format!("{}:51413", v4(self.slot, 1, 20)),
            ])?;
            result(rpc(worker, RPC, "session_set", json!({"peer_port":51414}))?)?;
            add_tracker(worker, DIRECT)?;
            let _ = rpc(
                worker,
                RPC,
                "torrent_add",
                json!({"filename":format!("http://[{}]:8080/payload", v6(self.slot, 1, 10))}),
            )?;
            Ok(())
        })?;
        check(
            2,
            traffic.cross_leg_http == 0,
            "SSDP responder advertised a foreign HTTP target",
        )?;
        remove_daemon(&direct)?;
        let proxy = self.daemon(false, &v4(self.slot, 1, 20), &format!("socks5h://{}:1080", v4(self.slot, 1, 10)), true, false)?;
        traffic.proxy = self
            .observe(&proxy, PREFLIGHT, |worker| {
                fetch(worker, "http://fixture.test:8080/payload")
            })?
            .proxy;
        remove_daemon(&proxy)?;
        if let Some(class) = traffic.missing_control() {
            return Err(fail(format!(
                "positive-control preflight did not observe {class}"
            )));
        }
        Ok(())
    }
}

fn connect(network: &str, id: &str, v4: &str, v6: &str) -> Result<()> {
    docker(&["network", "connect", "--ip", v4, "--ip6", v6, network, id]).map(|_| ())
}

fn remove_daemon(id: &str) -> Result<()> {
    stop(id)?;
    docker(&["rm", "-v", id]).map(|_| ())
}

fn fetch(worker: &str, url: &str) -> Result<()> {
    rpc(worker, RPC, "torrent_add", json!({"filename":url})).map(|_| ())
}

fn add_tracker(worker: &str, url: &str) -> Result<()> {
    let added = result(rpc(
        worker,
        RPC,
        "torrent_add",
        json!({"filename":MAGNET,"paused":false}),
    )?)?;
    let id = added
        .pointer("/torrent_added/id")
        .or_else(|| added.pointer("/torrent_duplicate/id"))
        .ok_or_else(|| fail("tracker fixture was not added"))?;
    result(rpc(
        worker,
        RPC,
        "torrent_set",
        json!({"ids":[id],"tracker_add":[url]}),
    )?)?;
    result(rpc(worker, RPC, "torrent_reannounce", json!({"ids":[id]}))?)?;
    Ok(())
}

fn check(vector: u8, condition: bool, details: impl Into<String>) -> Result<()> {
    condition
        .then_some(())
        .ok_or_else(|| HarnessError::Privacy {
            vector,
            detail: details.into(),
        })
}

pub fn run() -> Result<()> {
    std::thread::scope(|scope| {
        let workers = (0..=2).map(|slot| scope.spawn(move || run_slot(slot))).collect::<Vec<_>>();
        let mut error = None;
        for worker in workers {
            if let Err(err) = worker.join().map_err(|_| fail("privacy worker panicked")).and_then(|result| result) { error.get_or_insert(err); }
        }
        error.map_or(Ok(()), Err)
    })
}

fn run_slot(slot: u8) -> Result<()> {
    let mut sandbox = Netns::new(slot)?;
    sandbox.preflight()?;
    vectors::check_vectors(&mut sandbox)
}

pub(crate) fn v4(slot: u8, leg: u8, host: u8) -> String { format!("10.200.{}.{}", 10 * slot + leg, host) }
pub(crate) fn v6(slot: u8, leg: u8, host: u8) -> String { format!("fd00:200:{}::{}", 10 * slot + leg, host) }

#[path = "privacy_netns_vectors.rs"]
mod vectors;
