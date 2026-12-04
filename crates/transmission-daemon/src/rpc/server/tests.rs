use std::collections::BTreeMap;
use std::future::Future as _;
use std::io;
use std::net::{IpAddr, Ipv4Addr};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use tokio::io::{AsyncWrite, duplex};

use super::timeout_io::{TimeoutIo, WRITE_DEADLINE};
use super::{CONNECTION_LIMIT, PER_IP_LIMIT, has_capacity, release};

#[test]
fn per_ip_cap_is_eight_and_total_cap_bounds_accepts() {
    assert_eq!(PER_IP_LIMIT, 8);
    const { assert!(PER_IP_LIMIT < CONNECTION_LIMIT) };
    assert!(has_capacity(CONNECTION_LIMIT - 1));
    assert!(!has_capacity(CONNECTION_LIMIT));
}

#[test]
fn release_decrements_and_forgets_zeroed_entries() {
    let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let mut per_ip = BTreeMap::from([(ip, PER_IP_LIMIT)]);
    release(&mut per_ip, ip);
    assert_eq!(per_ip.get(&ip), Some(&(PER_IP_LIMIT - 1)));
    let mut single = BTreeMap::from([(ip, 1)]);
    release(&mut single, ip);
    assert!(single.is_empty());
    release(&mut single, ip);
    assert!(single.is_empty());
}

#[test]
fn write_deadline_is_fifteen_seconds() {
    assert_eq!(WRITE_DEADLINE, Duration::from_secs(15));
}

#[tokio::test]
async fn stalled_write_stays_pending_until_deadline_and_ready_writes_pass() -> io::Result<()> {
    let (near, mut far) = duplex(4);
    let mut io = TimeoutIo::new(near);
    let mut cx = Context::from_waker(Waker::noop());
    let first = Pin::new(&mut io).poll_write(&mut cx, b"abcdefgh");
    assert!(matches!(first, Poll::Ready(Ok(4))));
    // The peer is not draining, so the next write is pending (deadline armed), not failed.
    let stalled = Pin::new(&mut io).poll_write(&mut cx, b"more");
    assert!(stalled.is_pending());
    let mut drained = [0_u8; 4];
    tokio::io::AsyncReadExt::read_exact(&mut far, &mut drained).await?;
    assert_eq!(&drained, b"abcd");
    let resumed = pin!(std::future::poll_fn(
        |cx| Pin::new(&mut io).poll_write(cx, b"ok")
    ));
    assert!(matches!(resumed.poll(&mut cx), Poll::Ready(Ok(2))));
    Ok(())
}

#[test]
fn transient_accept_errors_are_classified() {
    use super::is_transient_accept;
    assert!(is_transient_accept(&io::Error::from_raw_os_error(24)));
    assert!(is_transient_accept(&io::Error::from(
        io::ErrorKind::ConnectionAborted
    )));
    assert!(!is_transient_accept(&io::Error::from(
        io::ErrorKind::PermissionDenied
    )));
}
