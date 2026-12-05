//! Peer codec contracts and post-handshake wire checks over memory streams.
use std::time::Duration;
use tr_codec::bitfield::Bitfield;
use tr_codec::crypto::{Rc4, Xoshiro256, dh768};
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::wire::tracker_dht::{
    UDP_ACTION_ANNOUNCE, UDP_ACTION_SCRAPE, UdpAnnounceReq, UdpEvent, UdpFamily, UdpResponse,
    encode_udp_scrape,
};
use tr_codec::{CompactAddr, InfoHash, PeerId, SocketAddr4, SocketAddr6};
use tr_engine::RngMode;
use tr_engine::peer::handshake::mse::{DhPool, drive_mse_handshake};
use tr_engine::peer::handshake::{
    EncryptionMode, HandshakeAttempt, HandshakeCrypto, HandshakeMediator, HandshakeOutcome,
    HandshakeTorrent,
};
use tr_engine::peer::{PeerAddr, PeerDirection, TransportKind};
use tr_engine::torrent::TorrentId;
use crate::HarnessError;
use super::{Transcript, ensure, failure};
const MAX_WORKERS: usize = 4;
pub(super) fn run(
    rng: &mut Xoshiro256,
    count: u32,
    sessions: u32,
    output: &mut Transcript,
) -> Result<(), HarnessError> {
    for case in 0..count {
        let tag = (rng.next_u64() % 250 + 1) as u8;
        let ipv4 = SocketAddr4 {
            ip: [192, 0, 2, tag],
            port: 6000 + u16::from(tag),
        };
        let ipv6 = SocketAddr6 {
            ip: std::net::Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, u16::from(tag)).octets(),
            port: ipv4.port,
        };
        let wire4 = CompactAddr::encode_v4(&[ipv4]);
        let wire6 = CompactAddr::encode_v6(&[ipv6]);
        ensure(
            CompactAddr::decode_v4(&wire4).map_err(failure)? == [ipv4]
                && CompactAddr::decode_v6(&wire6).map_err(failure)? == [ipv6],
            "compact endpoints",
        )?;
        output.record("compact", [wire4.as_slice(), wire6.as_slice()].concat());
        let flags: Vec<_> = (0..64).map(|bit| (bit + case) % 7 < 3).collect();
        let mut field = Bitfield::new(flags.len());
        field.set_from_bools(&flags).map_err(failure)?;
        ensure(
            flags
                .iter()
                .enumerate()
                .all(|(bit, &value)| field.test(bit) == value)
                && field.count() == flags.iter().filter(|&&value| value).count(),
            "MSB-first bitfield",
        )?;
        output.record(
            "bitfield",
            flags.iter().copied().map(u8::from).collect::<Vec<_>>(),
        );
        let mut id = *b"-TR4140-000000000000";
        let [.., last] = &mut id;
        *last = b'0' + tag % 10;
        let client = tr_codec::clients::identify_peer(&id);
        ensure(client == "Transmission 4.1.4", "Transmission peer ID")?;
        output.record("clientid", client);
        tracker(case, ipv4, id, output)?;
        mse_cipher(tag, output)?;
    }
    let address = PeerAddr::new(([127, 0, 0, 1], 6881).into()).map_err(failure)?;
    let seeds: Vec<_> = (0..sessions).map(|_| rng.next_u64()).collect();
    for (batch, chunk) in seeds.chunks(MAX_WORKERS).enumerate() {
        let results = std::thread::scope(|scope| {
            let workers: Vec<_> = chunk
                .iter()
                .enumerate()
                .map(|(offset, &seed)| scope.spawn(move || {
                    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build()?;
                    let mut transcript = Transcript::new();
                    runtime.block_on(session((batch * MAX_WORKERS + offset) as u32, address, seed, &mut transcript))?;
                    Ok::<_, HarnessError>(transcript)
                }))
                .collect();
            let mut results = Vec::with_capacity(workers.len());
            for worker in workers {
                results.push(worker.join().map_err(|_| failure("peer worker panicked"))??);
            }
            Ok::<_, HarnessError>(results)
        })?;
        for result in results { output.append(result); }
    }
    Ok(())
}
fn tracker(
    tid: u32,
    addr: SocketAddr4,
    id: [u8; 20],
    output: &mut Transcript,
) -> Result<(), HarnessError> {
    const CONN: u64 = 0x1122334455667788;
    let hash = InfoHash::from_bytes(id);
    let announce = UdpAnnounceReq {
        conn_id: CONN,
        tid,
        info_hash: hash,
        peer_id: PeerId::from_bytes(id),
        down: 0,
        left: 16_384,
        up: 0,
        event: UdpEvent::Started,
        ip_v4: 0,
        key: tid,
        num_want: 20,
        port: addr.port,
    }
    .encode();
    let header: Vec<_> = [UDP_ACTION_ANNOUNCE, tid]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect();
    ensure(
        announce.starts_with(&CONN.to_be_bytes())
            && announce.get(8..16) == Some(header.as_slice())
            && announce.ends_with(&addr.port.to_be_bytes()),
        "UDP announce frame",
    )?;
    let mut reply: Vec<_> = [UDP_ACTION_ANNOUNCE, tid, 900, 1, 2]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect();
    reply.extend(CompactAddr::encode_v4(&[addr]));
    ensure(
        UdpResponse::decode(&reply, UdpFamily::V4).map_err(failure)?
            == UdpResponse::Announce {
                tid,
                interval: 900,
                leechers: 1,
                seeders: 2,
                peers: vec![CompactAddr::V4(addr)],
            },
        "UDP announce reply",
    )?;
    output.record("announce", announce);
    let mut scrape = Vec::new();
    encode_udp_scrape(CONN, tid, &[hash], &mut scrape);
    ensure(
        scrape.len() == 36 && scrape.ends_with(hash.as_bytes()),
        "UDP scrape frame",
    )?;
    let reply: Vec<_> = [UDP_ACTION_SCRAPE, tid, 2, 9, 1]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect();
    ensure(
        UdpResponse::decode(&reply, UdpFamily::V4).map_err(failure)?
            == UdpResponse::Scrape {
                tid,
                entries: vec![[2, 9, 1]],
            },
        "UDP scrape reply",
    )?;
    output.record("scrape", scrape);
    Ok(())
}
fn mse_cipher(tag: u8, output: &mut Transcript) -> Result<(), HarnessError> {
    let hash = InfoHash::from_bytes([tag; 20]);
    let (a, b) = dh768::session_keys(&[tag; 96], &hash);
    let msg = BtMsg::Have(u32::from(tag));
    let mut plaintext = Vec::new();
    encode(&msg, &mut plaintext).map_err(failure)?;
    for key in [a, b] {
        let mut wire = plaintext.clone();
        Rc4::new_mse(&key).map_err(failure)?.apply(&mut wire);
        ensure(wire != plaintext, "MSE cipher did not change data")?;
        Rc4::new_mse(&key).map_err(failure)?.apply(&mut wire);
        ensure(wire == plaintext, "post-MSE decrypted frame")?;
    }
    output.record("mse", plaintext);
    Ok(())
}
struct Mediator(HandshakeTorrent);
impl HandshakeMediator for Mediator {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent> {
        (hash == &self.0.info_hash).then_some(self.0)
    }
    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent> {
        (*hash == self.0.obfuscated_hash()).then_some(self.0)
    }
    fn allows_dht(&self, _: TorrentId, _: PeerAddr) -> bool {
        true
    }
    fn set_utp_failed(&mut self, _: InfoHash, _: PeerAddr) {}
}
async fn session(
    case: u32,
    address: PeerAddr,
    seed: u64,
    output: &mut Transcript,
) -> Result<(), HarnessError> {
    let (mut left, mut right) = tokio::io::duplex(8192);
    let info_hash = InfoHash::from_bytes([47; 20]);
    let (a_id, b_id) = (PeerId::from_bytes([11; 20]), PeerId::from_bytes([19; 20]));
    let private = case.is_multiple_of(3);
    let mode = if case.is_multiple_of(2) {
        EncryptionMode::EncryptionRequired
    } else {
        EncryptionMode::ClearPreferred
    };
    let mediator = |peer_id| {
        Mediator(HandshakeTorrent {
            torrent: TorrentId(1),
            info_hash,
            peer_id,
            private,
        })
    };
    let attempt = |direction| HandshakeAttempt {
        peer: address,
        transport: TransportKind::Tcp,
        direction,
        expected_hash: (direction == PeerDirection::Outbound).then_some(info_hash),
    };
    let (a_med, b_med) = (mediator(a_id), mediator(b_id));
    let (mut a_pool, mut b_pool) = (DhPool::default(), DhPool::default());
    let (mut a_rng, mut b_rng) = (RngMode::Seeded(seed), RngMode::Seeded(seed ^ 0xf04f));
    let (mut a, mut b) = tokio::time::timeout(Duration::from_secs(2), async {
        tokio::try_join!(
            drive_mse_handshake(
                &mut left,
                attempt(PeerDirection::Outbound),
                mode,
                &a_med,
                &mut a_pool,
                &mut a_rng,
                false
            ),
            drive_mse_handshake(
                &mut right,
                attempt(PeerDirection::Inbound),
                mode,
                &b_med,
                &mut b_pool,
                &mut b_rng,
                false
            ),
        )
    })
    .await
    .map_err(failure)?
    .map_err(failure)?;
    let encrypted = matches!(a.crypto, HandshakeCrypto::Rc4(_));
    ensure(
        a.peer_id == b_id
            && b.peer_id == a_id
            && a.torrent.info_hash == info_hash
            && b.torrent.info_hash == info_hash
            && encrypted == case.is_multiple_of(2),
        "negotiated handshake mode or peer identity differs",
    )?;
    output.record("handshake", [u8::from(encrypted), u8::from(private)]);
    let index = case % 64;
    let chunk = seed.to_be_bytes();
    let piece = BtMsg::Piece {
        index,
        offset: 0,
        block: &chunk,
    };
    for message in [BtMsg::Have(index), piece] {
        check_message(&mut a, &mut b, message, output)?;
        check_message(&mut b, &mut a, message, output)?;
    }
    Ok(())
}
fn check_message(
    from: &mut HandshakeOutcome,
    to: &mut HandshakeOutcome,
    message: BtMsg<'_>,
    output: &mut Transcript,
) -> Result<(), HarnessError> {
    let mut plain = Vec::new();
    encode(&message, &mut plain).map_err(failure)?;
    let mut wire = plain.clone();
    match (&mut from.crypto, &mut to.crypto) {
        (HandshakeCrypto::Rc4(from), HandshakeCrypto::Rc4(to)) => {
            from.write.apply(&mut wire);
            to.read.apply(&mut wire);
        }
        (HandshakeCrypto::Plaintext, HandshakeCrypto::Plaintext) => {}
        _ => return Err(failure("asymmetric handshake modes")),
    }
    ensure(wire == plain, "post-handshake decrypted bytes differ")?;
    ensure(
        decode_frame(&wire, Some(64)).map_err(failure)? == Some((message, plain.len())),
        "peer wire frame",
    )?;
    output.record("msgs", wire);
    Ok(())
}
