use super::*;
use crate::discovery::dht::DhtTelemetrySnapshot;
use crate::discovery::{DiscoveryPolicy, DiscoveryToggles};
use crate::seams::{ManualClock, PrivacyProfile, RngMode};
use crate::session::actor::actor_local::LocalCompletion;
use crate::session::actor::actor_rebind::discovery_policy;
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

fn arm_dht(actor: &mut SessionActor, snap: DhtTelemetrySnapshot, delay: Duration) {
    let dht = DhtHandle::with_test_task(&mut actor.network.tasks, snap, delay);
    actor.network.discovery.dht = Some(dht);
}

fn dht_folded(actor: &SessionActor) -> (u64, u64) {
    let d = &actor.telemetry.discovery;
    (d.dht_queries_sent, d.dht_nodes_now)
}

async fn disable_dht(actor: &mut SessionActor) -> Result<(), Box<dyn std::error::Error>> {
    actor
        .inbox
        .config
        .raw_settings
        .as_object_mut()
        .ok_or("obj")?
        .insert("dht_enabled".into(), Value::Bool(true));
    let mut raw = actor.inbox.config.raw_settings.clone();
    raw.as_object_mut()
        .ok_or("obj")?
        .insert("dht_enabled".into(), Value::Bool(false));
    let change = SettingsChange {
        raw,
        rebind: false,
        network_flags_changed: true,
    };
    actor.apply_settings(change).await?;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn final_dht_snapshot_is_folded_on_drop_rebind_and_disable()
-> Result<(), Box<dyn std::error::Error>> {
    let snap = DhtTelemetrySnapshot {
        nodes_now: 4,
        queries_sent: 9,
        ..Default::default()
    };
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "dht-final")?;
    arm_dht(&mut actor, snap, Duration::ZERO);
    actor.drop_sockets().await;
    assert_eq!(dht_folded(&actor), (9, 0));
    // Rebind with the old DHT still attached (port is None, so apply_settings rebinds).
    arm_dht(&mut actor, snap, Duration::ZERO);
    let change = port_change(&actor.inbox.config.raw_settings, 0)?;
    actor.apply_settings(change).await?;
    assert!(actor.network.port.is_some());
    assert_eq!(dht_folded(&actor), (18, 0));
    // Settings-driven DHT disable with live listeners.
    arm_dht(&mut actor, snap, Duration::ZERO);
    disable_dht(&mut actor).await?;
    assert!(actor.network.discovery.dht.is_none());
    assert_eq!(dht_folded(&actor), (27, 0));
    tokio::join!(
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown()
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn delayed_dht_exit_past_100ms_and_edge_cases_fold_deterministically()
-> Result<(), Box<dyn std::error::Error>> {
    let snap = DhtTelemetrySnapshot {
        nodes_now: 4,
        queries_sent: 9,
        ..Default::default()
    };
    let slow = Duration::from_millis(150);
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "dht-slow")?;
    // Delayed final publish (>100ms) on drop_sockets.
    arm_dht(&mut actor, snap, slow);
    actor.drop_sockets().await;
    assert_eq!(dht_folded(&actor), (9, 0));
    // Delayed final publish (>100ms) on network rebind.
    arm_dht(&mut actor, snap, slow);
    let change = port_change(&actor.inbox.config.raw_settings, 0)?;
    actor.apply_settings(change).await?;
    assert!(actor.network.port.is_some());
    assert_eq!(dht_folded(&actor), (18, 0));
    // Delayed final publish (>100ms) on settings-driven disable also reaps the task.
    arm_dht(&mut actor, snap, slow);
    disable_dht(&mut actor).await?;
    assert!(actor.network.discovery.dht.is_none());
    assert_eq!(dht_folded(&actor), (27, 0));
    assert!(actor.network.tasks.join_next().await.is_none());
    // Already-exited DHT task (watch sender dropped before disable) still folds without hanging.
    let (wtx, wrx) = tokio::sync::watch::channel(DhtTelemetrySnapshot::default());
    wtx.send_replace(snap);
    drop(wtx);
    actor.network.discovery.dht = Some(DhtHandle::from_watch(wrx));
    disable_dht(&mut actor).await?;
    assert!(actor.network.discovery.dht.is_none());
    assert_eq!(dht_folded(&actor), (36, 0));
    // Missing handle on disable clears stale node gauge without hanging.
    actor.telemetry.discovery.dht_nodes_now = 5;
    disable_dht(&mut actor).await?;
    assert_eq!(dht_folded(&actor), (36, 0));
    tokio::join!(
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown()
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn rebind_drop_clears_dht_gauge_and_preserve_counts_only_transitions()
-> Result<(), Box<dyn std::error::Error>> {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_drop")?;
    actor.telemetry.discovery.dht_nodes_now = 9;
    actor.drop_sockets().await;
    assert_eq!(actor.telemetry.discovery.dht_nodes_now, 0);
    let h = tr_codec::InfoHash::from_bytes([9; 20]);
    let st = &mut actor.inbox.state;
    assert!(st.enter_preserve_resume(h) && !st.enter_preserve_resume(h));
    assert!(st.clear_preserve_resume(&h) && !st.clear_preserve_resume(&h));
    st.tel.skipped(true);
    actor.drain_subsystems();
    let t = actor.tel();
    let got = (
        t.preserve_resume_enters,
        t.preserve_resume_clears,
        t.preserve_resume_skips,
    );
    assert_eq!(got, (1, 1, 1));
    Ok(())
}

#[test]
fn vpn_netns_dht_follows_the_setting_and_the_proxy_block() -> Result<(), Box<dyn std::error::Error>>
{
    let p = PrivacyProfile::VpnNetns;
    let unbound = BindAddresses::parse("", "", p)?;
    let raw = |proxy: &str, dht: bool| {
        tr_codec::json::parse(
            format!(r#"{{"proxy_url":"{proxy}","dht_enabled":{dht}}}"#).as_bytes(),
        )
    };
    let dht = |raw: &Value| discovery_policy(p, unbound, raw).0.enabled().dht;
    assert!(dht(&raw("", true)?));
    assert!(!dht(&raw("", false)?));
    assert!(!dht(&raw("socks5://127.0.0.1:1080", true)?));
    Ok(())
}

#[test]
fn rebind_announces_once_for_idle_tier() -> Result<(), Box<dyn std::error::Error>> {
    check_rebind(true, false)
}

#[test]
fn rebind_announces_once_for_in_flight_tier() -> Result<(), Box<dyn std::error::Error>> {
    check_rebind(false, false)
}

#[test]
fn network_epoch_rebind_relocating() -> Result<(), Box<dyn std::error::Error>> {
    check_rebind(false, true)
}

fn check_rebind(idle: bool, moving: bool) -> Result<(), Box<dyn std::error::Error>> {
    use crate::torrent::lifecycle::AddTorrentParams;
    use tr_codec::{InfoHash, metainfo::AnnounceList};

    let mut torrents = TorrentLifecycle::default();
    let mut ann = Announcer::new(false);
    let list = AnnounceList::from_tiers(&[vec!["udp://t0.test:80/announce".into()]]);
    let running = InfoHash::from_bytes([1; 20]);
    for info_hash in [running, InfoHash::from_bytes([2; 20])] {
        let id = torrents.add(AddTorrentParams {
            info_hash,
            metainfo: None,
            resume_bytes: None,
            is_new_torrent: false,
            ctor_paused: Some(info_hash != running),
            download_dir: String::new(),
            incomplete_dir: None,
            now_unix: 100,
            has_local_data_override: None,
        })?;
        if moving && info_hash == running {
            torrents.torrents.get_mut(&id).ok_or("entry")?.torrent.state =
                crate::torrent::TorrentState::Relocating(crate::disk::MoveJournal {
                    info_hash,
                    source_root: "old".into(),
                    destination_root: "new".into(),
                    files: vec![],
                    phase: crate::disk::MovePhase::Copying,
                });
        }
        ann.register(info_hash, &list, 100);
    }
    let mut rng = RngMode::Seeded(1);
    ann.queue_event(running, AnnounceEvent::Started, 100);
    let old = ann.tick(100).announces.pop().ok_or("initial announce")?;
    let now = 101;
    if idle {
        assert!(ann.finish_announce(&old, Ok(Default::default()), now, &mut rng));
    }
    rebind_announcer(&mut ann, &torrents, now);
    let batch = ann.tick(now);
    assert_eq!(batch.announces.len(), 1);
    let req = batch.announces.first().ok_or("new announce")?;
    assert_eq!(req.tier.info_hash, running);
    assert_eq!(req.event, AnnounceEvent::Started);
    assert!(!ann.finish_announce(&old, Ok(Default::default()), now, &mut rng));
    assert!(ann.finish_announce(req, Ok(Default::default()), now, &mut rng));
    assert!(ann.tick(now).announces.is_empty());
    Ok(())
}
