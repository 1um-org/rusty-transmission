#![forbid(unsafe_code)]

//! Initial peer-wire priming (Bitfield / HaveAll / HaveNone, Interested, LTEP handshake).

use tr_codec::wire::bt_msg::BtMsg;
use tr_codec::wire::ltep::{LtepExtIds, LtepHandshake};

use crate::peer::PeerConnectionId;
use crate::seams::CLIENT_LTEP_NAME;
use crate::session::actor::SessionActor;
use crate::session::on_peer::{PeerControl, advertised_reqq};
use crate::torrent::TorrentId;

use super::actor_dial_pieces::{wanted_pieces, wants_more};

fn build_ltep_handshake(
    listen_port: Option<u16>,
    metadata_size: Option<usize>,
    upload_only: bool,
    reqq: usize,
) -> LtepHandshake {
    LtepHandshake {
        listen_port,
        client_version: Some(CLIENT_LTEP_NAME.into()),
        metadata_size,
        upload_only: Some(upload_only),
        extensions: LtepExtIds {
            ut_pex: Some(1),
            ut_metadata: Some(tr_codec::wire::UT_METADATA_ID),
            ut_holepunch: None,
        },
        reqq: u32::try_from(reqq).ok(),
        ..LtepHandshake::default()
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn prime_peer(
        &mut self,
        id: PeerConnectionId,
        torrent: TorrentId,
    ) {
        let (have, interested, complete, metadata_size, has_metadata) = {
            let Some(entry) = self.inbox.state.torrents.torrents.get(&torrent) else {
                return;
            };
            let data = &entry.torrent;
            let have = data.checked_pieces.clone();
            let interested = wants_more(&wanted_pieces(entry), &have);
            let complete = have.size() > 0 && have.count() == have.size();
            let metadata_size = data
                .metainfo
                .as_ref()
                .filter(|m| {
                    !m.is_private
                        && (1..=tr_codec::wire::MAX_METADATA_SIZE).contains(&m.info_dict_size)
                })
                .map(|m| m.info_dict_size);
            (
                have,
                interested,
                complete,
                metadata_size,
                data.has_metadata(),
            )
        };
        let fext = self
            .network
            .book
            .get(id)
            .is_some_and(|a| a.wire.remote_flags.fext);
        let bitfield = have.raw();
        let reqq = advertised_reqq(&self.inbox.config.raw_settings);
        let (options, now) = (self.wire_options(), self.now_utp());
        let (state, net) = (&mut self.inbox.state, &mut self.network);
        let mut control = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let first = match (fext, complete, have.count()) {
            (true, true, _) => Some(BtMsg::FextHaveAll),
            (true, false, 0) => Some(BtMsg::FextHaveNone),
            (_, _, 0) => None,
            _ => Some(BtMsg::Bitfield(&bitfield)),
        };
        if let Some(msg) = first {
            let _ = net.book.queue(&mut control, id, msg, options, now);
        }
        if interested {
            let _ = net
                .book
                .queue(&mut control, id, BtMsg::Interested, options, now);
        }
        let handshake = build_ltep_handshake(
            net.port.map(|p| p.get()),
            metadata_size,
            has_metadata && !interested,
            reqq,
        );
        net.book.set_reqq(id, reqq);
        if let Some(a) = net.book.get(id)
            && let Ok(Some(f)) = a.wire.extension_handshake(&handshake, options)
        {
            let _ = net.book.queue_extension(&mut control, id, &f, options, now);
        }
        self.prune_utp_orphans();
    }
}

#[cfg(test)]
mod tests {
    use super::{advertised_reqq, build_ltep_handshake};
    use crate::bandwidth::BandwidthTree;
    use crate::discovery::blocklist::Blocklist;
    use crate::disk::{ConfinedDir, cache::BlockPool};
    use crate::net::FamilyPolicy;
    use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
    use crate::peer::io::PeerTransport;
    use crate::peer::mgr::PeerManager;
    use crate::peer::wire::inbound::{Inbound, InboundFrame};
    use crate::peer::wire::{PeerWire, WireEvent, WireOptions};
    use crate::peer::{
        BlockRequest, PeerAddr, PeerDirection, TransportKind, peer_io_event_channel,
    };
    use crate::seams::{CLIENT_LTEP_NAME, PrivacyProfile};
    use crate::session::on_peer::{PeerBook, PeerControl, UPLOAD_QUEUE_CAP, WireInput};
    use crate::spawner::ReactorTasks;
    use crate::torrent::{Torrent, TorrentId, TorrentState, state::TorrentEntry};
    use bytes::{Bytes, BytesMut};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
    use tr_codec::{InfoHash, PeerId, wire::handshake_frame::BtHandshakeFlags};

    #[test]
    fn ltep_handshake_advertises_client_ltep_name() {
        let hs = build_ltep_handshake(Some(51413), Some(4096), true, UPLOAD_QUEUE_CAP);
        assert_eq!(hs.client_version.as_deref(), Some(CLIENT_LTEP_NAME));
        assert_eq!(hs.client_version.as_deref(), Some("Transmission 4.1.4"));
        assert_eq!(hs.listen_port, Some(51413));
        assert_eq!(hs.metadata_size, Some(4096));
        assert_eq!(hs.upload_only, Some(true));
        assert_eq!(hs.reqq, Some(UPLOAD_QUEUE_CAP as u32));
    }

    #[test]
    fn inbound_suppresses_duplicate_have_all_and_have_none() -> Result<(), tr_codec::CodecError> {
        let flags = BtHandshakeFlags {
            fext: true,
            ..Default::default()
        };
        let (mut wire, mut inbound) = (PeerWire::new(false, flags, 0), Inbound::new(Some(8)));
        let opts = WireOptions::default();
        let raw = [
            0, 0, 0, 1, 14, 0, 0, 0, 1, 14, 0, 0, 0, 1, 15, 0, 0, 0, 1, 15,
        ];
        let mut buf = BytesMut::from(raw.as_slice());
        assert_eq!(
            inbound.receive(&mut wire, &mut buf, opts, 1)?,
            InboundFrame::Event(WireEvent::HaveAll)
        );
        assert_eq!(
            inbound.receive(&mut wire, &mut buf, opts, 2)?,
            InboundFrame::Ignored
        );
        assert_eq!(
            inbound.receive(&mut wire, &mut buf, opts, 3)?,
            InboundFrame::Event(WireEvent::HaveNone)
        );
        assert_eq!(
            inbound.receive(&mut wire, &mut buf, opts, 4)?,
            InboundFrame::Ignored
        );
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn apply_wire_choke_wires_on_remote_choke_for_non_fext_only()
    -> Result<(), Box<dyn std::error::Error>> {
        let tid = TorrentId(1);
        let hash = InfoHash::from_bytes([0x33; 20]);
        let meta = TorrentMetainfo {
            info_hash: Some(hash),
            name: "choke".into(),
            piece_size: 16_384,
            piece_count: 2,
            pieces: vec![[0x33; 20]; 2],
            total_size: 32_768,
            files: vec![TorrentFile {
                path: "choke".into(),
                length: 32_768,
                begin_piece: 0,
                end_piece: 2,
                is_pad: false,
            }],
            ..TorrentMetainfo::default()
        };
        let tor = Torrent::from_metainfo(tid, meta)?;
        let mut entry = TorrentEntry::new(tor, String::new(), None, 0);
        entry.torrent.state = TorrentState::Running;
        let (bl, dir) = (
            Blocklist::default(),
            ConfinedDir::open_root(std::env::temp_dir(), PrivacyProfile::UpstreamCompat)?,
        );
        let req = BlockRequest {
            piece: 0,
            offset: 0,
            length: 16_384,
        };
        for (fext, expected_pending) in [(false, 0usize), (true, 1usize)] {
            let ln = TcpListener::bind("127.0.0.1:0").await?;
            let addr = ln.local_addr()?;
            let (cli, _srv) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
            let peer = PeerAddr::new(addr)?;
            let tp = PeerTransport::tcp(cli, peer, FamilyPolicy::V4Only)?;
            let hs = HandshakeOutcome {
                torrent: HandshakeTorrent {
                    torrent: tid,
                    info_hash: hash,
                    peer_id: PeerId([1; 20]),
                    private: false,
                },
                peer,
                peer_id: PeerId([2; 20]),
                flags: BtHandshakeFlags {
                    fext,
                    ..Default::default()
                },
                transport: TransportKind::Tcp,
                direction: PeerDirection::Outbound,
                crypto: HandshakeCrypto::Plaintext,
                buffered: Bytes::new(),
            };
            let (mut mgr, mut bw, mut pool) = (
                PeerManager::new(10, FamilyPolicy::V4Only),
                BandwidthTree::default(),
                BlockPool::new(),
            );
            let mut ctrl = PeerControl {
                manager: &mut mgr,
                bandwidth: &mut bw,
                pool: &mut pool,
            };
            let (mut tasks, mut book) = (ReactorTasks::default(), PeerBook::default());
            let (tx, _rx) = peer_io_event_channel();
            let id = book.attach(&mut ctrl, &entry, hs, tp, &bl, (&mut tasks, tx))?;
            assert!(book.request_downloads(&mut ctrl, id, &[req], WireOptions::default(), 1)?);
            assert_eq!(book.get(id).map(|p| p.pieces.pending()), Some(1));
            let input = WireInput {
                entry: &mut entry,
                storage: None,
                blocklist: &bl,
                torrent_dir: &dir,
                now_unix: 1,
            };
            let _ = book.apply_wire(
                &mut ctrl,
                id,
                WireEvent::Choke(true),
                input,
                WireOptions::default(),
                2,
            )?;
            assert_eq!(
                book.get(id).map(|p| p.pieces.pending()),
                Some(expected_pending)
            );
            book.disconnect(&mut ctrl, id);
            tasks.shutdown().await;
        }
        Ok(())
    }

    #[test]
    fn advertised_reqq_follows_the_setting_within_bounds() -> Result<(), Box<dyn std::error::Error>>
    {
        for (raw, want) in [
            (r#"{}"#, 512),
            (r#"{"reqq":200}"#, 200),
            (r#"{"reqq":1}"#, 16),
            (r#"{"reqq":100000}"#, 512),
        ] {
            let raw = tr_codec::json::parse(raw.as_bytes())?;
            assert_eq!(advertised_reqq(&raw), want);
        }
        Ok(())
    }
}
