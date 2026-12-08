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
