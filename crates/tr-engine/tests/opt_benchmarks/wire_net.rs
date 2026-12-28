use std::{net::SocketAddr, time::Duration};

use bytes::Bytes;
use tokio::{
    net::{TcpListener, TcpStream},
    sync::mpsc,
    time::{Instant as TokioInstant, sleep, timeout},
};
use tr_codec::{PeerId, crypto::Rc4};
use tr_engine::net::{
    FamilyPolicy, IpFamily,
    bind::{BindAddresses, SocketOptions},
    udp_mux::{DualUdpSockets, UdpMux},
};
use tr_engine::peer::handshake::{
    BtHandshakeFlags, HandshakeCiphers, HandshakeCrypto, HandshakeOutcome, HandshakeTorrent,
};
use tr_engine::peer::{
    PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerIoCommand, PeerIoEvent,
    PeerIoEvents, PeerIoMailbox,
    io::{PeerIo, PeerTransport},
    peer_io_channels, peer_io_event_channel,
    utp::{Mux, UtpCommandRx, UtpEvent, UtpMux as _, UtpStream},
};
use tr_engine::spawner::ReactorTasks;
use tr_engine::torrent::TorrentId;
use tr_engine::{EngineError, PrivacyProfile, RngMode, UdpMode};

use super::{BUDGET, common::TestResult, hash};

fn spawn_peer(
    id: u64,
    addr: PeerAddr,
    direction: PeerDirection,
    tr: PeerTransport,
    crypto: HandshakeCrypto,
    tasks: &mut ReactorTasks<()>,
) -> TestResult<(PeerIoMailbox, PeerIoEvents)> {
    let conn = PeerConnection {
        id: PeerConnectionId(id),
        torrent: TorrentId(1),
        addr,
        transport: tr.kind(),
        direction,
        source: tr_engine::peer::PeerSource::Incoming,
    };
    let outcome = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: TorrentId(1),
            info_hash: hash(1),
            peer_id: PeerId([1; 20]),
            private: false,
        },
        peer: addr,
        peer_id: PeerId([2; 20]),
        flags: BtHandshakeFlags::default(),
        transport: tr.kind(),
        direction,
        crypto,
        buffered: Bytes::new(),
    };
    let (ev_tx, ev_rx) = peer_io_event_channel();
    let (mailbox, channels) = peer_io_channels(ev_tx);
    PeerIo::new(conn, tr, outcome, channels)?.start(tasks)?;
    Ok((mailbox, ev_rx))
}

fn send_payload(w: &PeerIoMailbox, r: &PeerIoMailbox, payload: &Bytes) -> TestResult {
    r.try_send(PeerIoCommand::ReadAllowance(payload.len()))?;
    w.try_send(PeerIoCommand::Bandwidth {
        read: 0,
        write: payload.len(),
    })?;
    w.try_send(PeerIoCommand::Write {
        data: payload.clone(),
        upload_credit: 0,
        is_piece: false,
    })?;
    Ok(())
}

struct Cap(mpsc::Sender<(SocketAddr, Vec<u8>)>);
impl UdpMux for Cap {
    fn dht_packet(&mut self, _: SocketAddr, _: &[u8]) {}
    fn tracker_packet(&mut self, _: SocketAddr, _: &[u8]) {}
    fn utp_packet(&mut self, src: SocketAddr, pkt: &[u8]) -> bool {
        self.0.try_send((src, pkt.to_vec())).is_ok()
    }
    fn issue_deferred_acks(&mut self) {}
}

type BoundUdp = (
    SocketAddr,
    Mux,
    UtpCommandRx,
    mpsc::Receiver<(SocketAddr, Vec<u8>)>,
);

fn bind_udp(seed: u64, tasks: &mut ReactorTasks<Result<(), EngineError>>) -> TestResult<BoundUdp> {
    let s = DualUdpSockets::bind(
        BindAddresses::parse("127.0.0.1", "", PrivacyProfile::VpnStrict)?,
        0,
        SocketOptions::default(),
        UdpMode::Kernel,
    )?;
    let (addr, (tx, rx)) = (
        s.local_addr(IpFamily::V4)?.ok_or("no v4")?,
        mpsc::channel(256),
    );
    let (mux, cmds) = Mux::new(
        s.start(Cap(tx), tasks)?,
        FamilyPolicy::V4Only,
        RngMode::Seeded(seed),
    );
    Ok((addr, mux, cmds, rx))
}

fn step_mux(
    m: &mut Mux,
    c: &mut UtpCommandRx,
    r: &mut mpsc::Receiver<(SocketAddr, Vec<u8>)>,
    ms: u64,
) -> TestResult {
    while let Ok(cmd) = c.try_recv() {
        m.handle_command(cmd, ms).map_err(|(_, e)| e)?;
    }
    while let Ok((src, pkt)) = r.try_recv() {
        m.handle_packet(src, &pkt, ms);
    }
    m.issue_deferred_acks();
    m.tick(ms);
    Ok(())
}

/// OPT-W2, OPT-W3, OPT-W4, OPT-W5: encrypted TCP RX, public UDP/uTP loopback, and <=128B slack guard.
#[tokio::test(flavor = "current_thread")]
async fn opt_w2_to_w5_encrypted_tcp_and_udp_utp_loopback() -> TestResult {
    let mut tasks = ReactorTasks::default();
    let payload: Bytes = (0..65_536usize)
        .map(|i| (i % 251) as u8)
        .collect::<Vec<_>>()
        .into();
    assert_eq!(
        payload.slice_ref(payload.get(64..).ok_or("s")?).as_ptr(),
        payload.get(64..).ok_or("s")?.as_ptr()
    );
    assert_ne!(
        Bytes::copy_from_slice(payload.get(256..).ok_or("s")?).as_ptr(),
        payload.get(256..).ok_or("s")?.as_ptr()
    );

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let (cli_r, acc_r) = tokio::join!(
        TcpStream::connect(listener.local_addr()?),
        listener.accept()
    );
    let (cli, (srv, srv_peer)) = (cli_r?, acc_r?);
    let (ca, sa) = (PeerAddr::new(cli.peer_addr()?)?, PeerAddr::new(srv_peer)?);
    let rc4 = || -> TestResult<HandshakeCrypto> {
        Ok(HandshakeCrypto::Rc4(Box::new(HandshakeCiphers {
            read: Rc4::new_mse(b"k")?,
            write: Rc4::new_mse(b"k")?,
        })))
    };
    let (w_mb, _) = spawn_peer(
        1,
        ca,
        PeerDirection::Outbound,
        PeerTransport::tcp(cli, ca, FamilyPolicy::V4Only)?,
        rc4()?,
        &mut tasks,
    )?;
    let (r_mb, mut r_ev) = spawn_peer(
        2,
        sa,
        PeerDirection::Inbound,
        PeerTransport::tcp(srv, sa, FamilyPolicy::V4Only)?,
        rc4()?,
        &mut tasks,
    )?;
    send_payload(&w_mb, &r_mb, &payload)?;
    let mut got = Vec::with_capacity(payload.len());
    timeout(BUDGET, async {
        while got.len() < payload.len() {
            if let Some(PeerIoEvent::Read { bytes, .. }) = r_ev.recv().await {
                got.extend_from_slice(&bytes);
            }
        }
    })
    .await
    .map_err(|_| "tcp timeout")?;
    assert_eq!(got, payload.as_ref());
    let _ = (
        w_mb.try_send(PeerIoCommand::Close),
        r_mb.try_send(PeerIoCommand::Close),
    );

    let mut sock_tasks = ReactorTasks::default();
    let ((la, mut lm, mut lc, mut lr), (ra, mut rm, mut rc, mut rr)) =
        (bind_udp(1, &mut sock_tasks)?, bind_udp(2, &mut sock_tasks)?);
    lm.connect(ra, 1)?;
    let (mut ls, mut rs, mut probed, start): (Option<UtpStream>, Option<UtpStream>, bool, _) =
        (None, None, false, TokioInstant::now());
    let ms_since = || u64::try_from(start.elapsed().as_millis()).map_or(1, |m| m + 10);
    timeout(BUDGET, async {
        while ls.is_none() || rs.is_none() {
            let ms = ms_since();
            step_mux(&mut lm, &mut lc, &mut lr, ms)?;
            step_mux(&mut rm, &mut rc, &mut rr, ms)?;
            for ev in lm.drain_events() {
                if let UtpEvent::Connected { stream, .. } = ev {
                    ls = Some(stream);
                }
            }
            if let Some(s) = &ls
                && !probed
            {
                s.try_write(Bytes::from_static(b"\0"))?;
                probed = true;
            }
            for ev in rm.drain_events() {
                if let UtpEvent::Connected { stream, .. } = ev {
                    rs = Some(stream);
                }
            }
            sleep(Duration::from_millis(2)).await;
        }
        TestResult::Ok(())
    })
    .await
    .map_err(|_| "utp connect timeout")??;
    let (ls, mut rs) = (ls.ok_or("l")?, rs.ok_or("r")?);
    timeout(BUDGET, async {
        while rs.try_recv().is_err() {
            let ms = ms_since();
            step_mux(&mut lm, &mut lc, &mut lr, ms)?;
            step_mux(&mut rm, &mut rc, &mut rr, ms)?;
            sleep(Duration::from_millis(2)).await;
        }
        rs.read_drained()?;
        TestResult::Ok(())
    })
    .await
    .map_err(|_| "utp probe timeout")??;
    let (lpa, rpa) = (PeerAddr::new(ra)?, PeerAddr::new(la)?);
    let (uw, _) = spawn_peer(
        3,
        lpa,
        PeerDirection::Outbound,
        PeerTransport::utp(ls, lpa, FamilyPolicy::V4Only)?,
        HandshakeCrypto::Plaintext,
        &mut tasks,
    )?;
    let (ur, mut uev) = spawn_peer(
        4,
        rpa,
        PeerDirection::Inbound,
        PeerTransport::utp(rs, rpa, FamilyPolicy::V4Only)?,
        HandshakeCrypto::Plaintext,
        &mut tasks,
    )?;
    send_payload(&uw, &ur, &payload)?;
    let mut ugot = Vec::with_capacity(payload.len());
    timeout(BUDGET, async {
        while ugot.len() < payload.len() {
            let ms = ms_since();
            let _ = (
                step_mux(&mut lm, &mut lc, &mut lr, ms),
                step_mux(&mut rm, &mut rc, &mut rr, ms),
            );
            while let Ok(PeerIoEvent::Read { bytes, .. }) = uev.try_recv() {
                ugot.extend_from_slice(&bytes);
            }
            sleep(Duration::from_millis(2)).await;
        }
    })
    .await
    .map_err(|_| "utp data timeout")?;
    assert_eq!(ugot, payload.as_ref());
    tasks.shutdown().await;
    sock_tasks.shutdown().await;
    Ok(())
}
