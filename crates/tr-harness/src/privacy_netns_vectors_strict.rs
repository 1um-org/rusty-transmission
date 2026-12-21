//! Strict-profile V1..V5 leak checks and `vpn-netns` private-torrent DHT isolation.

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::bencode::{self, MAX_DEPTH_METAINFO};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};

use crate::privacy_netns::docker::{
    PRODUCT_SANDBOX, Result, docker, fail, product_image, ready, result, rpc, wait_for,
};
use crate::privacy_netns::{
    DIRECT, Netns, PREFLIGHT, RPC, add_tracker, check, connect, fetch, remove_daemon, route, v4, v6,
};

pub(super) fn assert_rpc_error(vector: u8, reply: &Value, expected: &str) -> Result<()> {
    let err = reply.pointer("/error/data/error_string");
    let actual = err.and_then(Value::as_str).unwrap_or_default();
    let ok = reply.get("error").is_some() && actual.contains(expected);
    check(vector, ok, format!("expected `{expected}`, got {reply}"))
}

pub(super) fn strict_v1_v5(net: &mut Netns) -> Result<()> {
    let (strict, slot) = (net.daemon(true, "", "", false, true)?, net.slot);
    let traffic = net.observe(&strict, PREFLIGHT, |w| {
        result(rpc(w, RPC, "session_set", json!({"peer_port": 51414}))?)?;
        add_tracker(w, DIRECT)?;
        for (key, value) in [
            ("dht_enabled", json!(false)),
            ("lpd_enabled", json!(false)),
            ("port_forwarding_enabled", json!(false)),
            ("blocklist_url", json!("http://fixture.test:8080/payload")),
        ] {
            let reply = rpc(w, RPC, "session_set", json!({ key: value }))?;
            assert_rpc_error(4, &reply, &format!("session setting {key} is locked"))?;
        }
        let pt = rpc(w, RPC, "port_test", json!({}))?;
        assert_rpc_error(5, &pt, "port testing is disabled")?;
        fetch(w, &format!("http://{}:8080/payload", v4(slot, 1, 10)))
    })?;
    for v in 1..=5 {
        check(v, !traffic.leak(v), format!("strict traffic: {traffic:?}"))?;
    }
    remove_daemon(&strict)
}

fn write_fixture_torrent(
    net: &Netns,
    stem: &str,
    payload: &[u8],
    tracker: &AnnounceList,
    is_private: bool,
) -> Result<(std::path::PathBuf, String, Vec<u8>)> {
    let name = format!("{stem}.bin");
    let bytes = makemeta(&MakemetaInput {
        name: &name,
        files: &[(&name, payload.len() as u64)],
        piece_size: 16_384,
        piece_hashes: &[tr_codec::crypto::sha1_digest(payload)],
        announce_list: Some(tracker),
        is_private,
        ..MakemetaInput::default()
    })
    .map_err(std::io::Error::other)?;
    let parsed = parse_torrent(&bytes).map_err(std::io::Error::other)?;
    let hash = parsed
        .info_hash
        .ok_or_else(|| fail("missing v1 hash"))?
        .to_string();
    let root = bencode::decode(&bytes, MAX_DEPTH_METAINFO).map_err(std::io::Error::other)?;
    let info = root
        .get(b"info")
        .map(bencode::encode)
        .ok_or_else(|| fail("missing info"))?;
    let path = net.fixture.temporary(&format!("{stem}.torrent"));
    std::fs::write(&path, bytes)?;
    Ok((path, hash, info))
}

fn start_vpn_netns_daemon(net: &mut Netns) -> Result<String> {
    let plat = net.fixture.product_platform().to_owned();
    let (v4_ip, v6_ip, dns) = (
        v4(net.slot, 1, 20),
        v6(net.slot, 1, 20),
        v4(net.slot, 1, 10),
    );
    let envs = [
        "TR_PRIVACY_PROFILE=vpn-netns",
        "TR_SETTING_BIND_ADDRESS_IPV4=",
        "TR_SETTING_DHT_ENABLED=true",
        "TR_SETTING_LPD_ENABLED=false",
        "TR_SETTING_PORT_FORWARDING_ENABLED=false",
        "TR_SETTING_RPC_BIND_ADDRESS=127.0.0.1",
        "TR_SETTING_WATCH_DIR_ENABLED=false",
    ];
    let mut args = vec!["--platform", &plat, "--network", &net.vpn, "--ip", &v4_ip];
    args.extend_from_slice(&["--ip6", &v6_ip, "--dns", &dns, "--tmpfs", "/tmp"]);
    args.extend_from_slice(PRODUCT_SANDBOX);
    args.extend(envs.into_iter().flat_map(|e| ["--env", e]));
    let cmd = ["--allow-private-fetch", "--log-debug"];
    let id = net.fixture.create(&args, &product_image(), &cmd)?;
    let (p4, p6) = (v4(net.slot, 2, 20), v6(net.slot, 2, 20));
    connect(&net.physical, &id, &p4, &p6)?;
    docker(&["start", &id])?;
    ready(&id, Duration::from_secs(15))?;
    route::add_default_route(&net.fixture, &id, &dns)?;
    Ok(id)
}

fn push_bep9_private_metadata(stub: &str, ip: &str, hash_hex: &str, info: &[u8]) -> Result<()> {
    let hex: String = info.iter().map(|b| format!("{b:02x}")).collect();
    let py = "import socket,struct,sys\nip,ih,raw=sys.argv[1],bytes.fromhex(sys.argv[2]),bytes.fromhex(sys.argv[3])\ns=socket.create_connection((ip,51413),5);s.settimeout(5)\ns.sendall(b'\\x13BitTorrent protocol\\x00\\x00\\x00\\x00\\x00\\x10\\x00\\x00'+ih+b'-TR4140-123456789012')\nh=b''\nwhile len(h)<68:h+=s.recv(68-len(h))\ne=f'd1:md11:ut_metadatai1ee13:metadata_sizei{len(raw)}ee'.encode()\ns.sendall(struct.pack('>IBB',2+len(e),20,0)+e)\nut=1\nfor _ in range(8):\n r=b''\n while len(r)<4:r+=s.recv(4-len(r))\n n,=struct.unpack('>I',r)\n if n==0:continue\n b=b''\n while len(b)<n:b+=s.recv(n-len(b))\n if b[:2]==b'\\x14\\x00' and b'11:ut_metadatai' in b:\n  i=b.find(b'11:ut_metadatai')+15;ut=int(b[i:b.find(b'e',i)]);break\nd=f'd8:msg_typei1e5:piecei0e10:total_sizei{len(raw)}ee'.encode()+raw\ns.sendall(struct.pack('>IBB',2+len(d),20,ut)+d);s.close()";
    docker(&["exec", stub, "python3", "-c", py, ip, hash_hex, &hex]).map(|_| ())
}

pub(super) fn private_torrent(net: &mut Netns) -> Result<()> {
    let mut tracker = AnnounceList::new();
    tracker.add(&format!("http://{}:8080/announce", v4(net.slot, 1, 10)), 0);
    let (priv_p, priv_h, _) = write_fixture_torrent(net, "private", b"test", &tracker, true)?;
    let (pub_p, _, _) = write_fixture_torrent(net, "public", b"public", &tracker, false)?;
    let (_, late_h, late_info) = write_fixture_torrent(net, "late", b"late", &tracker, true)?;
    let (id, ready_at) = (start_vpn_netns_daemon(net)?, Instant::now());
    for (src, name) in [(&priv_p, "private.torrent"), (&pub_p, "public.torrent")] {
        net.fixture
            .copy(src, &format!("{id}:/downloads/complete/{name}"))?;
    }
    if let Some(rem) = Duration::from_secs(2).checked_sub(ready_at.elapsed()) {
        std::thread::sleep(rem);
    }
    let add_t = |w: &str, f: &str| {
        result(rpc(
            w,
            RPC,
            "torrent_add",
            json!({"filename": f, "paused": false}),
        )?)
    };
    let known = net.observe_hash(&id, 25, Some(&priv_h), |w| {
        add_t(w, "/downloads/complete/private.torrent")?;
        add_t(w, "/downloads/complete/public.torrent").map(|_| ())
    })?;
    let ok = known.dht > 0 && known.public_dht > 0 && known.private_dht == 0;
    check(4, ok, format!("known: {known:?}"))?;
    let (stub, dip) = (net.stub.clone(), v4(net.slot, 1, 20));
    let mag = format!("magnet:?xt=urn:btih:{late_h}");
    net.observe_hash(&id, 12, Some(&late_h), |w| {
        let tid = add_t(w, &mag)?
            .pointer("/torrent_added/id")
            .cloned()
            .ok_or_else(|| fail("id"))?;
        push_bep9_private_metadata(&stub, &dip, &late_h, &late_info)?;
        wait_for(Duration::from_secs(5), || {
            let args = json!({"ids": [tid], "fields": ["is_private"]});
            let g = result(rpc(w, RPC, "torrent_get", args)?)?;
            Ok(g.pointer("/torrents/0/is_private").and_then(Value::as_bool) == Some(true))
        })
    })?;
    let post = net.observe_hash(&id, 12, Some(&late_h), |_| Ok(()))?;
    check(4, post.private_dht == 0, format!("post: {post:?}"))?;
    remove_daemon(&id)
}

#[cfg(test)]
mod tests {
    use std::{net::Ipv4Addr, net::SocketAddr, time::Duration};

    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcReply};
    use tr_codec::{InfoHash, Port};
    use tr_engine::discovery::{DiscoveryPolicy, DiscoveryToggles, dht::DhtConfig, dht::DhtHandle};
    use tr_engine::net::{bind::BindAddresses, udp_mux::UdpTx};
    use tr_engine::{
        ClockMode, EngineSeams, ManualClock, PrivacyProfile, RngMode, disk::ConfinedDir,
        spawner::ReactorTasks,
    };

    use crate::netns_pcap::{Frame, Traffic};

    #[tokio::test(flavor = "current_thread")]
    async fn vpn_netns_positive_public_lookup_zero_known_private_and_zero_post_transition()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let dir = crate::temp_root::unique_temp_root("tr-vpn-netns-dht");
        std::fs::create_dir(&dir)?;
        let prof = PrivacyProfile::VpnNetns;
        let toggles = DiscoveryToggles {
            dht: true,
            lpd: false,
            portmap: false,
            cookies: false,
        };
        let policy =
            DiscoveryPolicy::new(prof, BindAddresses::parse("0.0.0.0", "", prof)?, toggles);
        assert!(policy.enabled().dht);
        let clock = ClockMode::Manual(ManualClock::new(1_000_000));
        let seams = EngineSeams {
            clock,
            rng: RngMode::Seeded(19),
            ..Default::default()
        };
        let ((udp, mut out), (peers_tx, _)) = (UdpTx::channel(), tokio::sync::mpsc::channel(8));
        let (mut tasks, dns) = (
            ReactorTasks::default(),
            tr_engine::seams::DnsHandle::new(1, 8),
        );
        let cfg = DhtConfig {
            bootstrap_file: Default::default(),
            bootstrap_host: String::new(),
            max_nodes: 64,
            state_dir: ConfinedDir::open_root(&dir, prof)?,
            v4_enabled: true,
            v6_enabled: false,
        };
        let dht =
            DhtHandle::start_with_dns(cfg, &seams, policy, udp, peers_tx, &mut tasks, dns, true)?;
        let (remote, port) = (SocketAddr::from(([127, 0, 0, 1], 6881)), Port::new(51413)?);
        let reply = |tid, token| KrpcMessage {
            tid,
            body: KrpcBody::Reply(KrpcReply {
                id: [0x33; 20],
                token,
                ..Default::default()
            }),
        };
        dht.add_node(remote);
        for _ in 0..2 {
            let p = tokio::time::timeout(Duration::from_secs(1), out.recv())
                .await?
                .ok_or("boot")?;
            let msg = reply(KrpcMessage::decode(&p.payload)?.tid, None).encode()?;
            dht.handle_packet(remote, msg);
        }
        let [pub_h, priv_h, late_h] = [[1; 20], [2; 20], [3; 20]].map(InfoHash::from_bytes);
        for (h, prv) in [(priv_h, true), (pub_h, false), (late_h, false)] {
            dht.announce_torrent(h, port, prv);
        }
        let (mut known, mut late_tid) = (Traffic::default(), None);
        let src = SocketAddr::from((Ipv4Addr::new(10, 200, 1, 20), 51413));
        let dst = SocketAddr::from((Ipv4Addr::new(10, 200, 1, 10), 6881));
        let obs = |t: &mut Traffic, data: &[u8], h| {
            let f = Frame {
                src,
                dst,
                udp: true,
                data,
            };
            t.observe_dht(&f, true, Some(h));
        };
        for _ in 0..2 {
            let p = tokio::time::timeout(Duration::from_secs(1), out.recv())
                .await?
                .ok_or("q")?;
            obs(&mut known, &p.payload, &priv_h);
            let m = KrpcMessage::decode(&p.payload)?;
            if matches!(m.body, KrpcBody::Query(KrpcQuery::GetPeers { info_hash, .. }) if info_hash == late_h)
            {
                late_tid = Some(m.tid);
            }
        }
        assert!(known.public_dht > 0 && known.private_dht == 0);
        dht.cancel(late_h);
        let late_rep = reply(late_tid.ok_or("late")?, Some(vec![9, 9])).encode()?;
        dht.handle_packet(remote, late_rep);
        let mut post = Traffic::default();
        while let Ok(Some(p)) = tokio::time::timeout(Duration::from_millis(60), out.recv()).await {
            obs(&mut post, &p.payload, &late_h);
        }
        assert_eq!(post.private_dht, 0);
        drop(dht);
        tasks.shutdown().await;
        let _ = std::fs::remove_dir(&dir);
        Ok(())
    }
}
