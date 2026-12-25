use super::*;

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
