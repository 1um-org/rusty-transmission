use super::*;
use crate::net::udp_mux::UdpTx;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn begin(tracker: &mut UdpTracker, tx: &UdpTx, now: Instant) -> Result<SocketAddr, EngineError> {
    let target = SocketAddr::from(([192, 0, 2, 9], 6969));
    let options = UdpOptions {
        family: FamilyPolicy::DualStack,
        profile: PrivacyProfile::UpstreamCompat,
        proxied: false,
        now,
    };
    let request = TrackerRequest::Scrape(vec![InfoHash::from_bytes([1; 20])]);
    tracker.begin(tx, &mut RngMode::Seeded(7), target, request, options)?;
    Ok(target)
}

fn connect_reply(connect: &[u8]) -> Option<Vec<u8>> {
    let mut reply = vec![0; 4];
    reply.extend_from_slice(connect.get(12..16)?);
    reply.extend_from_slice(&17_u64.to_be_bytes());
    Some(reply)
}

#[test]
fn unanswered_connect_is_repeated_once_within_the_same_deadline() -> TestResult {
    let ((tx, mut rx), now) = (UdpTx::channel(), Instant::now());
    let mut tracker = UdpTracker::default();
    let target = begin(&mut tracker, &tx, now)?;
    let first = rx.try_recv()?;
    let early = CONNECT_RETRANSMIT - Duration::from_millis(1);
    tracker.retransmit(&tx, now + early);
    assert!(rx.try_recv().is_err());
    tracker.retransmit(&tx, now + CONNECT_RETRANSMIT);
    let second = rx.try_recv()?;
    assert_eq!(second.destination, target);
    assert_eq!(second.payload, first.payload);
    for seconds in 16..=60 {
        tracker.retransmit(&tx, now + Duration::from_secs(seconds));
    }
    assert!(rx.try_recv().is_err());
    assert!(tracker.expire(now + Duration::from_secs(29)).is_empty());
    assert_eq!(tracker.expire(now + CONNECT_TIMEOUT).len(), 1);
    assert_eq!(tracker.timeouts, [1, 0, 0]);
    Ok(())
}

#[test]
fn a_reply_after_the_repeat_continues_and_a_second_reply_is_ignored() -> TestResult {
    let ((tx, mut rx), now) = (UdpTx::channel(), Instant::now());
    let mut tracker = UdpTracker::default();
    let target = begin(&mut tracker, &tx, now)?;
    let _lost = rx.try_recv()?;
    tracker.retransmit(&tx, now + CONNECT_RETRANSMIT);
    let reply = connect_reply(&rx.try_recv()?.payload).ok_or("connect request")?;
    let later = now + Duration::from_secs(16);
    assert!(tracker.receive(&tx, target, &reply, later).is_none());
    assert_eq!(rx.try_recv()?.payload.get(8..12), Some(&[0, 0, 0, 2][..]));
    assert!(tracker.receive(&tx, target, &reply, later).is_none());
    tracker.retransmit(&tx, later + CONNECT_RETRANSMIT);
    assert!(rx.try_recv().is_err());
    assert_eq!(tracker.pending.len(), 1);
    Ok(())
}

#[test]
fn an_answered_connect_is_not_repeated_and_an_overdue_one_only_expires() -> TestResult {
    let ((tx, mut rx), now) = (UdpTx::channel(), Instant::now());
    let mut tracker = UdpTracker::default();
    let target = begin(&mut tracker, &tx, now)?;
    let reply = connect_reply(&rx.try_recv()?.payload).ok_or("connect request")?;
    assert!(tracker.receive(&tx, target, &reply, now).is_none());
    let _scrape = rx.try_recv()?;
    tracker.retransmit(&tx, now + CONNECT_RETRANSMIT);
    assert!(rx.try_recv().is_err());

    let mut late = UdpTracker::default();
    begin(&mut late, &tx, now)?;
    let _connect = rx.try_recv()?;
    late.retransmit(&tx, now + CONNECT_TIMEOUT);
    assert!(rx.try_recv().is_err());
    Ok(())
}

#[test]
fn concurrent_connects_coalesce_and_share_reply_or_expiry() -> TestResult {
    let ((tx, mut rx), now) = (UdpTx::channel(), Instant::now());
    let mut tracker = UdpTracker::default();
    let target = SocketAddr::from(([198, 51, 100, 10], 6969));
    let fallback_addr = SocketAddr::from(([198, 51, 100, 11], 6969));
    let mut rng = RngMode::Seeded(33);
    let opts = UdpOptions {
        family: FamilyPolicy::DualStack,
        profile: PrivacyProfile::UpstreamCompat,
        proxied: false,
        now,
    };
    let req1 = TrackerRequest::Scrape(vec![InfoHash::from_bytes([1; 20])]);
    let req2 = TrackerRequest::Scrape(vec![InfoHash::from_bytes([2; 20])]);
    let req3 = TrackerRequest::Scrape(vec![InfoHash::from_bytes([3; 20])]);

    let tx1 = tracker.begin(&tx, &mut rng, target, req1, opts)?;
    let opts_later = UdpOptions {
        now: now + Duration::from_secs(2),
        ..opts
    };
    let tx2 = tracker.begin(&tx, &mut rng, target, req2, opts_later)?;
    let tx3 = tracker.begin(&tx, &mut rng, target, req3, opts_later)?;
    assert_eq!(tracker.udp_connect_coalesced(), 2);

    // Only one connect datagram is sent initially and once on retransmit.
    let connect = rx.try_recv()?;
    assert!(rx.try_recv().is_err());
    tracker.retransmit(&tx, now + CONNECT_RETRANSMIT);
    let repeat = rx.try_recv()?;
    assert_eq!(repeat.payload, connect.payload);
    assert!(rx.try_recv().is_err());

    // One connect reply dispatches all three waiting requests.
    let reply = connect_reply(&connect.payload).ok_or("connect reply")?;
    assert!(
        tracker
            .receive(&tx, target, &reply, now + Duration::from_secs(16))
            .is_none()
    );
    let sent_tids: Vec<u32> = (0..3)
        .map(|_| {
            let pkt = rx.try_recv()?;
            let bytes = pkt.payload.get(12..16).ok_or("tid")?;
            Ok::<u32, Box<dyn std::error::Error>>(u32::from_be_bytes(bytes.try_into()?))
        })
        .collect::<Result<_, _>>()?;
    assert!(rx.try_recv().is_err());
    assert!(sent_tids.contains(&tx1));
    assert!(sent_tids.contains(&tx2));
    assert!(sent_tids.contains(&tx3));

    // Coalesced expiry fails all waiters, counts connect timeout once, and arms endpoint cooldown.
    let mut failing = UdpTracker::default();
    let f1 = TrackerRequest::Scrape(vec![InfoHash::from_bytes([4; 20])]);
    let f2 = TrackerRequest::Scrape(vec![InfoHash::from_bytes([5; 20])]);
    failing.arm_fallback(target, f1.clone(), vec![fallback_addr]);
    failing.begin(&tx, &mut rng, target, f1, opts)?;
    failing.arm_fallback(target, f2.clone(), vec![fallback_addr]);
    failing.begin(&tx, &mut rng, target, f2, opts_later)?;
    assert_eq!(failing.udp_connect_coalesced(), 1);
    let _only_connect = rx.try_recv()?;
    assert!(rx.try_recv().is_err());

    let expired = failing.expire(now + CONNECT_TIMEOUT);
    assert_eq!(expired.len(), 2);
    assert!(expired.iter().all(|o| o.fallback.is_some()));
    assert_eq!(failing.timeouts, [1, 0, 0]);
    assert_eq!(failing.endpoint_failures(target), 1);
    assert!(
        failing
            .endpoint_cooldown(target, now + CONNECT_TIMEOUT)
            .is_some()
    );

    // Another torrent targeting the dead endpoint during cooldown is blocked without sending.
    let blocked = failing.begin(
        &tx,
        &mut rng,
        target,
        TrackerRequest::Scrape(vec![InfoHash::from_bytes([6; 20])]),
        UdpOptions {
            now: now + CONNECT_TIMEOUT + Duration::from_secs(5),
            ..opts
        },
    );
    assert!(blocked.is_err());
    assert!(rx.try_recv().is_err());

    // After cooldown expires, probing is allowed and a success resets endpoint health.
    let probe_now = now + CONNECT_TIMEOUT + Duration::from_secs(20);
    let tx_ok = failing.begin(
        &tx,
        &mut rng,
        target,
        TrackerRequest::Scrape(vec![InfoHash::from_bytes([7; 20])]),
        UdpOptions {
            now: probe_now,
            ..opts
        },
    )?;
    let probe_connect = rx.try_recv()?;
    let probe_reply = connect_reply(&probe_connect.payload).ok_or("probe reply")?;
    assert!(
        failing
            .receive(&tx, target, &probe_reply, probe_now)
            .is_none()
    );
    let _scrape = rx.try_recv()?;
    assert_eq!(failing.endpoint_failures(target), 0);
    assert!(failing.endpoint_cooldown(target, probe_now).is_none());
    let mut scrape_reply = 2_u32.to_be_bytes().to_vec();
    scrape_reply.extend_from_slice(&tx_ok.to_be_bytes());
    scrape_reply.extend_from_slice(&[0; 12]);
    assert!(
        failing
            .receive(&tx, target, &scrape_reply, probe_now)
            .is_some()
    );
    Ok(())
}

#[test]
fn cancelling_the_leader_keeps_the_shared_connect_repeat() -> TestResult {
    let ((tx, mut rx), now) = (UdpTx::channel(), Instant::now());
    let mut tracker = UdpTracker::default();
    begin(&mut tracker, &tx, now)?;
    let first = rx.try_recv()?;
    let leader = *tracker.pending.keys().next().ok_or("leader")?;
    let options = UdpOptions {
        family: FamilyPolicy::DualStack,
        profile: PrivacyProfile::UpstreamCompat,
        proxied: false,
        now,
    };
    let request = TrackerRequest::Scrape(vec![InfoHash::from_bytes([2; 20])]);
    let mut rng = RngMode::Seeded(9);
    tracker.begin(&tx, &mut rng, first.destination, request, options)?;
    assert!(tracker.cancel_connecting(leader));
    tracker.retransmit(&tx, now + CONNECT_RETRANSMIT);
    assert_eq!(rx.try_recv()?.payload, first.payload);
    Ok(())
}
