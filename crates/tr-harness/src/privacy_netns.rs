//! Docker orchestration for the isolated two-network privacy gate.

use std::io::{self, Write as _};
use std::time::Duration;

use serde_json::json;

use crate::netns_pcap::Traffic;

#[path = "privacy_netns_docker.rs"]
pub(crate) mod docker;
#[path = "privacy_netns_http.rs"]
mod http;
#[path = "privacy_netns_route.rs"]
pub(crate) mod route;

pub use http::{Worker, worker};
pub(crate) use http::{check, connect, fetch_torrent as fetch, remove_daemon, v4, v6};

use docker::{
    Fixture, HELPER, PRODUCT_SANDBOX, Result, docker, fail, product_image, result, rpc, stop,
    wait_for,
};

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
        let mut fixture = Fixture::new(slot)?;
        let vpn = fixture.network(
            "net-vpn",
            &format!("10.200.{}.0/24", 10 * slot + 1),
            &format!("fd00:200:{}1::/64", slot),
        )?;
        let physical = fixture.network(
            "net-phys",
            &format!("10.200.{}.0/24", 10 * slot + 2),
            &format!("fd00:200:{}2::/64", slot),
        )?;
        let (vpn_stub, phys_stub) = (v4(slot, 1, 10), v4(slot, 2, 10));
        let (v6_vpn, slot_env) = (v6(slot, 1, 10), format!("TR_NETNS_SLOT={slot}"));
        let stub = fixture.worker(
            &[
                "--network",
                &vpn,
                "--ip",
                &vpn_stub,
                "--ip6",
                &v6_vpn,
                "--env",
                &slot_env,
            ],
            &["privacy-netns", "--stub-worker"],
        )?;
        connect(&physical, &stub, &phys_stub, &v6(slot, 2, 10))?;
        docker(&["start", &stub])?;
        wait_for(Duration::from_secs(10), || {
            let tgt = format!("{vpn_stub}:8080");
            Ok(docker(&[
                "exec",
                &stub,
                HELPER,
                "privacy-netns",
                "--http-worker",
                &tgt,
                "/payload",
            ])
            .is_ok())
        })?;
        Ok(Self {
            slot,
            fixture,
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
        let pick = |ok, a, b| if ok { a } else { b };
        let profile = pick(strict, "vpn-strict", "upstream-compat");
        let private = pick(
            allow,
            "--allow-private-fetch",
            "--allow-private-fetch=false",
        );
        let prod_platform = self.fixture.product_platform().to_owned();
        let (v4_ip, v6_ip, dns) = (
            v4(self.slot, 1, 20),
            v6(self.slot, 1, 20),
            v4(self.slot, 1, 10),
        );
        let envs = [
            format!("TR_PRIVACY_PROFILE={profile}"),
            format!("TR_SETTING_BIND_ADDRESS_IPV4={bind}"),
            format!("TR_SETTING_PROXY_URL={proxy}"),
            format!("TR_SETTING_DHT_ENABLED={discovery}"),
            format!("TR_SETTING_LPD_ENABLED={discovery}"),
            format!("TR_SETTING_PORT_FORWARDING_ENABLED={discovery}"),
            "TR_SETTING_RPC_BIND_ADDRESS=127.0.0.1".into(),
            "TR_SETTING_WATCH_DIR_ENABLED=false".into(),
        ];
        let mut args = vec!["--platform", &prod_platform, "--network", &self.vpn];
        args.extend(["--ip", &v4_ip, "--ip6", &v6_ip]);
        args.extend(["--dns", &dns, "--tmpfs", "/tmp"]);
        args.extend_from_slice(PRODUCT_SANDBOX);
        for e in &envs {
            args.extend(["--env", e.as_str()]);
        }
        let id = self
            .fixture
            .create(&args, &product_image(), &[private, "--log-debug"])?;
        connect(
            &self.physical,
            &id,
            &v4(self.slot, 2, 20),
            &v6(self.slot, 2, 20),
        )?;
        docker(&["start", &id])?;
        docker::ready(&id, Duration::from_secs(15))?;
        route::add_default_route(&self.fixture, &id, &v4(self.slot, 1, 10))?;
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
        let net_arg = format!("container:{daemon}");
        let flags = [
            "--network",
            &net_arg,
            "--cap-drop",
            "ALL",
            "--cap-add",
            "NET_RAW",
            "--security-opt",
            "no-new-privileges",
        ];
        let observer = self.fixture.worker(&flags, &args)?;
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
        let (stub, slot) = (self.stub.clone(), self.slot);
        let mut traffic = self.observe(&direct, PREFLIGHT, |worker| {
            let probe = format!("{}:51413", v4(slot, 1, 20));
            let args = [
                "exec",
                &stub,
                HELPER,
                "privacy-netns",
                "--probe-worker",
                &probe,
            ];
            docker(&args)?;
            result(rpc(worker, RPC, "session_set", json!({"peer_port":51414}))?)?;
            add_tracker(worker, DIRECT)?;
            let url = format!("http://[{}]:8080/payload", v6(slot, 1, 10));
            let _ = rpc(worker, RPC, "torrent_add", json!({"filename": url}))?;
            Ok(())
        })?;
        check(
            2,
            traffic.cross_leg_http == 0,
            "SSDP responder advertised a foreign HTTP target",
        )?;
        remove_daemon(&direct)?;
        let socks = format!("socks5h://{}:1080", v4(self.slot, 1, 10));
        let proxy = self.daemon(false, &v4(self.slot, 1, 20), &socks, true, false)?;
        let url = "http://fixture.test:8080/payload";
        traffic.proxy = self.observe(&proxy, PREFLIGHT, |w| fetch(w, url))?.proxy;
        remove_daemon(&proxy)?;
        if let Some(class) = traffic.missing_control() {
            return Err(fail(format!(
                "slot {} positive-control preflight did not observe {class}",
                self.slot
            )));
        }
        progress(&format!("slot {} preflight ok (direct + proxy)", self.slot));
        Ok(())
    }
}

fn add_tracker(worker: &str, url: &str) -> Result<()> {
    let add = json!({"filename": MAGNET, "paused": false});
    let added = result(rpc(worker, RPC, "torrent_add", add)?)?;
    let id = added
        .pointer("/torrent_added/id")
        .or_else(|| added.pointer("/torrent_duplicate/id"))
        .ok_or_else(|| fail("tracker fixture was not added"))?;
    let set = json!({"ids": [id], "tracker_add": [url]});
    result(rpc(worker, RPC, "torrent_set", set)?)?;
    let reannounce = json!({"ids": [id]});
    result(rpc(worker, RPC, "torrent_reannounce", reannounce)?)?;
    Ok(())
}

pub fn run() -> Result<()> {
    let (mut s0, mut s1, mut s2) = std::thread::scope(|scope| -> Result<_> {
        let (h0, h1, h2) = (
            scope.spawn(|| Netns::new(0)),
            scope.spawn(|| Netns::new(1)),
            scope.spawn(|| Netns::new(2)),
        );
        let (r0, r1, r2) = (join(h0), join(h1), join(h2));
        Ok((r0?, r1?, r2?))
    })?;
    std::thread::scope(|scope| {
        let (h0, h1, h2) = (
            scope.spawn(|| s0.preflight()),
            scope.spawn(|| s1.preflight()),
            scope.spawn(|| s2.preflight()),
        );
        let (r0, r1, r2) = (join(h0), join(h1), join(h2));
        r0?;
        r1?;
        r2
    })?;
    progress("preflight ok (slots 0, 1, 2 direct + proxy)");
    std::thread::scope(|scope| {
        let (h0, h1, h2) = (
            scope.spawn(|| vectors::check_slot0(&mut s0)),
            scope.spawn(|| vectors::dns_policy(&mut s1)),
            scope.spawn(|| vectors::rebind(&mut s2)),
        );
        let (r0, r1, r2) = (join(h0), join(h1), join(h2));
        r0?;
        r1?;
        r2
    })
}

fn join<T>(handle: std::thread::ScopedJoinHandle<'_, Result<T>>) -> Result<T> {
    handle
        .join()
        .map_err(|_| fail("privacy worker panicked"))
        .and_then(|res| res)
}

fn progress(msg: &str) {
    let _ = writeln!(io::stderr().lock(), "privacy-netns: {msg}");
}

#[path = "privacy_netns_vectors.rs"]
mod vectors;
