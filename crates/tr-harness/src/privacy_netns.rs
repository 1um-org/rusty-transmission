//! Docker orchestration for the isolated two-network privacy gate.

use std::io;
use std::time::Duration;

use serde_json::json;

use crate::netns_pcap::Traffic;

#[path = "privacy_netns_docker.rs"]
pub(crate) mod docker;
#[path = "privacy_netns_http.rs"]
mod http;

pub use http::{Worker, worker};
pub(crate) use http::{check, connect, fetch_torrent as fetch, remove_daemon, v4, v6};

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
        let mut fixture = Fixture::new(slot)?;
        let mut net_cfg =
            |name: &str, sub: String, sub6: String| fixture.network(name, &sub, &sub6);
        let vpn = net_cfg(
            "net-vpn",
            format!("10.200.{}.0/24", 10 * slot + 1),
            format!("fd00:200:{}1::/64", slot),
        )?;
        let physical = net_cfg(
            "net-phys",
            format!("10.200.{}.0/24", 10 * slot + 2),
            format!("fd00:200:{}2::/64", slot),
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
        let mut args = vec![
            "--platform",
            &prod_platform,
            "--network",
            &self.vpn,
            "--ip",
            &v4_ip,
            "--ip6",
            &v6_ip,
            "--dns",
            &dns,
            "--cap-drop",
            "ALL",
            "--read-only",
            "--security-opt",
            "no-new-privileges",
            "--tmpfs",
            "/tmp",
        ];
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
            docker(&[
                "exec",
                &stub,
                HELPER,
                "privacy-netns",
                "--probe-worker",
                &probe,
            ])?;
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
        let fetch_url = "http://fixture.test:8080/payload";
        traffic.proxy = self
            .observe(&proxy, PREFLIGHT, |w| fetch(w, fetch_url))?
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
pub fn run() -> Result<()> {
    std::thread::scope(|scope| {
        let workers = (0..=2)
            .map(|slot| scope.spawn(move || run_slot(slot)))
            .collect::<Vec<_>>();
        let mut error = None;
        for w in workers {
            let res = w
                .join()
                .map_err(|_| fail("privacy worker panicked"))
                .and_then(|r| r);
            if let Err(err) = res {
                error.get_or_insert(err);
            }
        }
        error.map_or(Ok(()), Err)
    })
}

fn run_slot(slot: u8) -> Result<()> {
    let mut sandbox = Netns::new(slot)?;
    sandbox.preflight()?;
    vectors::check_vectors(&mut sandbox)
}

#[path = "privacy_netns_vectors.rs"]
mod vectors;
