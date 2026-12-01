use std::ffi::{OsStr, OsString};
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::sync::oneshot;
use tr_engine::EnvMode;
use tr_engine::net::udp_mux::{decode_relay_frame, encode_relay_frame};

use crate::cli::{self, Command};
use crate::oracle::{self, BindMount, LaunchOptions, Target};
use crate::udp_relay::{Datagram, Disposition, Faults, RelayQueue, UdpRelay};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn cd31_ipv4_and_ipv6_golden_frames() -> TestResult {
    for (endpoint, expected) in [
        (
            "127.0.0.1:51413",
            b"TR\x01\x04\x7f\0\0\x01\xc8\xd5".as_slice(),
        ),
        (
            "[::1]:51413",
            b"TR\x01\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\xc8\xd5".as_slice(),
        ),
    ] {
        let endpoint = endpoint.parse()?;
        let frame = encode_relay_frame(endpoint, b"fixture")?;
        assert!(matches!(expected.len(), 10 | 22));
        assert_eq!(frame.strip_suffix(b"fixture"), Some(expected));
        assert_eq!(
            decode_relay_frame(&frame)?,
            (endpoint, b"fixture".as_slice())
        );
        assert!(
            decode_relay_frame(expected.get(..expected.len() - 1).unwrap_or_default()).is_err()
        );
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
struct Replay {
    decisions: Vec<Disposition>,
    delivery: Vec<Datagram>,
}

fn replay(seed: u64, faults: Faults) -> TestResult<Replay> {
    let mut relay = RelayQueue::new(faults, seed)?;
    let address = "127.0.0.1:51413".parse()?;
    let decisions = (0..80u8)
        .map(|id| {
            relay.enqueue(
                Duration::from_millis(u64::from(id)),
                Datagram {
                    destination: address,
                    payload: vec![id],
                },
            )
        })
        .collect();
    let mut delivery = Vec::new();
    while let Some(packet) = relay.pop_due(Duration::from_secs(1)) {
        delivery.push(packet);
    }
    assert!(relay.next_due().is_none());
    Ok(Replay {
        decisions,
        delivery,
    })
}

#[test]
fn same_seed_replays_loss_jitter_and_reordered_delivery() -> TestResult {
    let faults = Faults {
        drop_per_mille: 170,
        reorder_per_mille: 400,
        reorder_delay_ms: 20,
        jitter_ms: 9,
    };
    let first = replay(128, faults)?;
    assert_eq!(first, replay(128, faults)?);
    assert_ne!(first, replay(129, faults)?);
    assert!(first.decisions.contains(&Disposition::Dropped));
    assert!(
        first.decisions.iter().enumerate().any(|(i, decision)| {
            matches!(decision, Disposition::Scheduled(at) if at.as_millis() - i as u128 > 20)
        }),
        "reordered packets retain bounded jitter"
    );
    assert!(
        first
            .delivery
            .windows(2)
            .any(|pair| matches!(pair, [a, b] if a.payload > b.payload))
    );
    Ok(())
}

#[test]
fn queue_limits_and_equal_deadlines_are_stable() -> TestResult {
    let destination = "127.0.0.1:1".parse()?;
    let packet = |id| Datagram {
        destination,
        payload: vec![id],
    };
    let mut queue = RelayQueue::new(Faults::default(), 0)?;
    let due = Duration::from_millis(1);
    for id in 0..=255u8 {
        assert_eq!(queue.enqueue(due, packet(id)), Disposition::Scheduled(due));
    }
    assert_eq!(queue.enqueue(due, packet(0)), Disposition::Full);
    assert!(queue.pop_due(Duration::ZERO).is_none());
    for id in 0..=255u8 {
        assert_eq!(queue.pop_due(due), Some(packet(id)));
    }
    assert!(queue.next_due().is_none());
    Ok(())
}

#[tokio::test]
async fn loopback_relay_round_trips_a_registered_fixture() -> TestResult {
    let listen: SocketAddr = "127.0.0.1:0".parse()?;
    let engine = UdpSocket::bind(listen).await?;
    let peer = UdpSocket::bind(listen).await?;
    let relay = UdpRelay::bind(listen, Faults::default(), 42).await?;
    let from_engine = engine.local_addr()?;
    let from_peer = peer.local_addr()?;
    let from_relay = relay.local_addr()?;
    let (stop_tx, stop_rx) = oneshot::channel();
    let server = relay.run(from_engine, [from_peer], async {
        let _ = stop_rx.await;
    });
    let client = async move {
        engine
            .send_to(&encode_relay_frame(from_peer, b"ping")?, from_relay)
            .await?;
        let mut datagram = [0u8; 64];
        let (size, address) = peer.recv_from(&mut datagram).await?;
        assert_eq!(address, from_relay);
        assert_eq!(datagram.get(..size), Some(b"ping".as_slice()));
        peer.send_to(b"pong", address).await?;
        let (size, address) = engine.recv_from(&mut datagram).await?;
        assert_eq!(address, from_relay);
        let (logical_source, payload) =
            decode_relay_frame(datagram.get(..size).unwrap_or_default())?;
        assert_eq!((logical_source, payload), (from_peer, b"pong".as_slice()));
        let _ = stop_tx.send(());
        Ok::<(), Box<dyn std::error::Error>>(())
    };
    let (server, client) = tokio::time::timeout(Duration::from_secs(2), async {
        tokio::join!(server, client)
    })
    .await?;
    server?;
    client?;
    Ok(())
}

#[test]
fn oracle_uses_pinned_local_images_and_bypasses_entrypoint_script() -> TestResult {
    let env = EnvMode::Fixed(Default::default());
    for (target, image) in [
        (Target::Reference, oracle::REFERENCE_IMAGE),
        (Target::Product, oracle::PRODUCT_IMAGE),
        (Target::Port, oracle::PORT_IMAGE),
    ] {
        let options = LaunchOptions {
            daemon_args: vec!["--version".into()],
            ..LaunchOptions::default()
        };
        let command = oracle::command(target, &options, &env)?;
        assert_eq!(command.get_program(), OsStr::new("docker"));
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [
                "run",
                "--rm",
                "--pull=never",
                "--entrypoint",
                oracle::DAEMON,
                "--network",
                "none",
                image,
                "-f",
                "-g",
                "/config",
                "--version"
            ]
            .map(OsStr::new)
        );
    }
    Ok(())
}

#[test]
fn oracle_overrides_and_cli_keep_argument_boundaries() -> TestResult {
    let env = EnvMode::Fixed([("TR_IMAGE".into(), "local/rewrite:fixture".into())].into());
    let options = LaunchOptions {
        mounts: vec![BindMount {
            source: "/tmp/oracle fixture".into(),
            destination: "/config".into(),
            read_only: true,
        }],
        ..LaunchOptions::default()
    };
    let command = oracle::command(Target::Product, &options, &env)?;
    let args: Vec<_> = command.get_args().collect();
    assert!(args.contains(&OsStr::new("local/rewrite:fixture")));
    assert!(args.contains(&OsStr::new(
        "type=bind,source=/tmp/oracle fixture,target=/config,readonly"
    )));
    let parsed = cli::parse(
        [
            "oracle",
            "port",
            "--image",
            "local/port:test",
            "--",
            "--version",
        ]
        .map(OsString::from),
    )?;
    assert!(
        matches!(parsed, Command::Oracle(Target::Port, options) if options.daemon_args == [OsStr::new("--version")])
    );
    assert!(cli::parse(["udp-relay", "--engine", "127.0.0.1:51413"].map(OsString::from)).is_err());
    Ok(())
}
