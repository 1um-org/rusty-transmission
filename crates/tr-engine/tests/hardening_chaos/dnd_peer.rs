//! Marking a file unwanted cancels its pending requests and refreshes `Interested`.

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tr_codec::bitfield::Bitfield;
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::{InfoHash, PeerId};
use tr_engine::bandwidth::BandwidthTree;
use tr_engine::disk::cache::BlockPool;
use tr_engine::net::FamilyPolicy;
use tr_engine::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use tr_engine::peer::io::PeerTransport;
use tr_engine::peer::mgr::PeerManager;
use tr_engine::peer::wire::{BlockRequest, WireOptions, peer_io_event_channel};
use tr_engine::peer::{PeerAddr, PeerConnectionId, PeerDirection, TransportKind, grant_bandwidth};
use tr_engine::session::on_peer::{PeerBook, PeerControl};
use tr_engine::spawner::ReactorTasks;

use super::common::{Fixture, TestResult};
use super::dnd::{lifecycle_with, two_files};

const BLOCK: u32 = 16 * 1024;
const WAIT: Duration = Duration::from_secs(5);

fn frame(msg: &BtMsg<'_>) -> TestResult<Vec<u8>> {
    let mut out = Vec::new();
    encode(msg, &mut out)?;
    Ok(out)
}

/// Reads frames from the remote socket until `want` returns true for the decoded set.
async fn collect(
    remote: &mut TcpStream,
    seen: &mut Vec<String>,
    want: impl Fn(&[String]) -> bool,
) -> TestResult {
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        while let Some((msg, used)) = decode_frame(&buf, Some(2))? {
            seen.push(format!("{msg:?}"));
            buf.drain(..used);
        }
        if want(seen) {
            return Ok(());
        }
        let read = timeout(WAIT, remote.read(&mut chunk)).await??;
        if read == 0 {
            return Err("remote closed".into());
        }
        buf.extend(chunk.iter().take(read));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn dnd_cancels_pending_requests_and_drops_interest() -> TestResult {
    let fixture = Fixture::new("dnd-peer")?;
    let built = two_files()?;
    let (lifecycle, id) = lifecycle_with(&fixture, &built)?;
    let entry = lifecycle.torrents.get(&id).ok_or("missing entry")?;

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (client, accepted) = tokio::join!(TcpStream::connect(addr), listener.accept());
    let (client, (mut remote, _)) = (client?, accepted?);
    let peer = PeerAddr::new(addr)?;
    let transport = PeerTransport::tcp(client, peer, FamilyPolicy::V4Only)?;
    let hash: InfoHash = built.hash;
    let handshake = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: id,
            info_hash: hash,
            peer_id: PeerId([1; 20]),
            private: false,
        },
        peer,
        peer_id: PeerId([2; 20]),
        flags: Default::default(),
        transport: TransportKind::Tcp,
        direction: PeerDirection::Outbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Default::default(),
    };
    let mut manager = PeerManager::new(50, FamilyPolicy::V4Only);
    let (mut bandwidth, mut pool) = (BandwidthTree::default(), BlockPool::new());
    let mut control = PeerControl {
        manager: &mut manager,
        bandwidth: &mut bandwidth,
        pool: &mut pool,
    };
    let (mut tasks, (tx, mut events)) = (ReactorTasks::default(), peer_io_event_channel());
    let mut book = PeerBook::default();
    let blocklist = Default::default();
    let conn = book.attach(
        &mut control,
        entry,
        handshake,
        transport,
        &blocklist,
        (&mut tasks, tx),
    )?;
    let options = WireOptions::default();

    // The remote advertises both pieces and unchokes us.
    let mut hello = frame(&BtMsg::Bitfield(&[0b1100_0000]))?;
    hello.extend(frame(&BtMsg::Unchoke)?);
    remote.write_all(&hello).await?;
    let mut ms = 1_000i64;
    let mut unchoked = false;
    for _ in 0..50 {
        grant(&mut control, &book, conn)?;
        let Ok(Some(event)) = timeout(Duration::from_millis(200), events.recv()).await else {
            continue;
        };
        ms += 10;
        let wire = book.on_event(&mut control, event, options, ms)?;
        unchoked |= wire
            .iter()
            .any(|e| format!("{e:?}").contains("Choke(false)"));
        if unchoked {
            break;
        }
    }
    assert!(unchoked, "remote unchoke was never delivered");

    // We want piece 1 (file b): express interest and request both of its blocks.
    assert!(book.queue(&mut control, conn, BtMsg::Interested, options, 2_000)?);
    let requests = [0, BLOCK].map(|offset| BlockRequest {
        piece: 1,
        offset,
        length: BLOCK,
    });
    assert!(book.request_downloads(&mut control, conn, &requests, options, 2_001)?);
    grant(&mut control, &book, conn)?;
    let mut seen = Vec::new();
    collect(&mut remote, &mut seen, |s| {
        s.iter().filter(|m| m.contains("Request")).count() == 2
    })
    .await?;
    assert!(seen.iter().any(|m| m.contains("Interested")));
    assert_eq!(pending(&book, conn)?, 2);
    assert!(book.get(conn).ok_or("peer gone")?.wire.local_interested);

    // File a (piece 0) is already on disk; file b becomes unwanted.
    let (mut wanted, mut have) = (Bitfield::new(2), Bitfield::new(2));
    wanted.set(0, true);
    have.set(0, true);
    book.sync_dnd(&mut control, id, (&wanted, &have), options, 3_000);
    grant(&mut control, &book, conn)?;
    let mut after = Vec::new();
    collect(&mut remote, &mut after, |s| {
        s.iter().filter(|m| m.contains("Cancel")).count() == 2
            && s.iter().any(|m| m.contains("NotInterested"))
    })
    .await?;
    assert_eq!(pending(&book, conn)?, 0);
    assert!(!book.get(conn).ok_or("peer gone")?.wire.local_interested);
    tasks.shutdown().await;
    Ok(())
}

fn grant(control: &mut PeerControl<'_>, book: &PeerBook, conn: PeerConnectionId) -> TestResult {
    let mailbox = book.mailbox(conn).ok_or("no mailbox")?;
    let _ = grant_bandwidth(control.bandwidth, conn, mailbox, 1 << 20, 1 << 20);
    Ok(())
}

fn pending(book: &PeerBook, conn: PeerConnectionId) -> TestResult<usize> {
    Ok(book.get(conn).ok_or("peer gone")?.pieces.pending())
}
