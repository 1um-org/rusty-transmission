#![forbid(unsafe_code)]

use std::error::Error;
use std::io;

use bytes::{Bytes, BytesMut};
use tr_codec::wire::bt_msg::{BtMsg, encode};
use tr_codec::wire::handshake_frame::BtHandshakeFlags;
use tr_codec::wire::ltep::{LtepHandshake, UtMetadata};
use tr_codec::wire::{MAX_LTEP_FRAME_LEN, METADATA_REQ_Q, UT_METADATA_ID};
use tr_codec::{CodecError, Port};

use crate::peer::PeerConnectionId;

use super::inbound::{Inbound, InboundFrame};
use super::outbound::{FlushStatus, Outbound, QueueStatus};
use super::{
    PeerWire, UploadCredit, WireEvent, WireOptions, peer_io_channels, peer_io_event_channel,
};

#[path = "wire_outbound_tests.rs"]
mod wire_outbound_tests;
#[path = "wire_piece_tests.rs"]
mod wire_piece_tests;

type TestResult = Result<(), Box<dyn Error>>;
const OPTIONS: WireOptions = WireOptions {
    dht_enabled: true,
    pex_enabled: true,
};

fn peer(private: bool) -> PeerWire {
    PeerWire::new(
        private,
        BtHandshakeFlags {
            dht: true,
            ltep: true,
            fext: true,
        },
        0,
    )
}

fn frame(msg: BtMsg<'_>) -> Result<BytesMut, CodecError> {
    let mut encoded = Vec::new();
    encode(&msg, &mut encoded)?;
    Ok(Bytes::from(encoded).into())
}

fn receive(
    input: &mut Inbound,
    wire: &mut PeerWire,
    msg: BtMsg<'_>,
) -> Result<InboundFrame, CodecError> {
    input.receive(wire, &mut frame(msg)?, OPTIONS, 10)
}

#[test]
fn validates_every_wire_id_and_length() -> TestResult {
    let mut inbound = Inbound::new(Some(10));
    let mut wire = peer(false);
    let messages = [
        (BtMsg::Choke, 0, 1),
        (BtMsg::Unchoke, 1, 1),
        (BtMsg::Interested, 2, 1),
        (BtMsg::NotInterested, 3, 1),
        (BtMsg::Have(8), 4, 5),
        (BtMsg::Bitfield(&[0x80, 0x80]), 5, 3),
        (
            BtMsg::Request {
                index: 0,
                offset: 0,
                length: 3,
            },
            6,
            13,
        ),
        (
            BtMsg::Piece {
                index: 0,
                offset: 0,
                block: b"abc",
            },
            7,
            12,
        ),
        (
            BtMsg::Cancel {
                index: 0,
                offset: 0,
                length: 3,
            },
            8,
            13,
        ),
        (BtMsg::DhtPort(51413), 9, 3),
        (BtMsg::FextSuggest(1), 13, 5),
        (BtMsg::FextHaveAll, 14, 1),
        (BtMsg::FextHaveNone, 15, 1),
        (
            BtMsg::FextReject {
                index: 0,
                offset: 0,
                length: 3,
            },
            16,
            13,
        ),
        (BtMsg::FextAllowedFast(1), 17, 5),
        (
            BtMsg::Ltep {
                ext_id: 0,
                payload: b"de",
            },
            20,
            4,
        ),
    ];
    for (message, id, expected) in messages {
        let mut bytes = frame(message)?;
        assert_eq!(bytes.get(4), Some(&id));
        assert_eq!(bytes.len(), expected as usize + 4);
        assert!(
            matches!(
                inbound.receive(&mut wire, &mut bytes, OPTIONS, 10)?,
                InboundFrame::Event(_)
            ),
            "{message:?}"
        );
        assert!(bytes.is_empty());
        let wrong = match id {
            7 => 8_u32,
            20 => 1,
            _ => expected + 1,
        };
        let mut bytes = BytesMut::from(wrong.to_be_bytes().as_slice());
        bytes.extend_from_slice(&[id]);
        assert!(
            inbound.receive(&mut wire, &mut bytes, OPTIONS, 10).is_err(),
            "{message:?}"
        );
    }
    assert!(!wire.remote_choking);
    assert!(!wire.remote_interested);
    assert_eq!(wire.last_received_ms, 10);
    let mut oversized = BytesMut::from(((MAX_LTEP_FRAME_LEN + 1) as u32).to_be_bytes().as_slice());
    assert!(matches!(
        inbound.receive(&mut wire, &mut oversized, OPTIONS, 10),
        Err(CodecError::TooLarge { .. })
    ));
    wire.remote_flags.fext = false;
    assert!(receive(&mut inbound, &mut wire, BtMsg::FextHaveAll).is_err());
    Ok(())
}

#[test]
fn keepalive_fragment_and_bitfield_state_are_preserved() -> TestResult {
    let mut inbound = Inbound::new(None);
    let mut wire = peer(false);
    assert!(!wire.keepalive_due(99_999));
    assert!(wire.keepalive_due(100_000));
    let mut partial = BytesMut::from([0_u8, 0, 0].as_slice());
    assert_eq!(
        inbound.receive(&mut wire, &mut partial, OPTIONS, 70)?,
        InboundFrame::Incomplete
    );
    assert_eq!(partial.len(), 3);
    partial.extend_from_slice(&[0]);
    partial.extend_from_slice(&frame(BtMsg::Bitfield(&[0x80, 0x80]))?);
    assert_eq!(
        inbound.receive(&mut wire, &mut partial, OPTIONS, 70)?,
        InboundFrame::Event(WireEvent::KeepAlive)
    );
    assert!(matches!(
        inbound.receive(&mut wire, &mut partial, OPTIONS, 71)?,
        InboundFrame::Event(WireEvent::Bitfield(_))
    ));
    inbound.set_piece_count(10)?;
    assert!(inbound.availability().test(8));
    assert!(!inbound.availability().test(9));
    receive(&mut inbound, &mut wire, BtMsg::Have(9))?;
    assert!(inbound.availability().test(9));
    receive(&mut inbound, &mut wire, BtMsg::FextHaveAll)?;
    assert!(inbound.availability().has_all());
    receive(&mut inbound, &mut wire, BtMsg::FextHaveNone)?;
    assert!(inbound.availability().has_none());
    Ok(())
}

#[test]
fn private_dht_and_metadata_are_blocked_on_both_paths() -> TestResult {
    let mut inbound = Inbound::new(None);
    let mut wire = peer(true);
    let mut outbound = Outbound::new(PeerConnectionId(1));
    let mut credit = UploadCredit::default();
    let (events, _) = peer_io_event_channel();
    let (mailbox, mut task) = peer_io_channels(events);
    assert_eq!(
        receive(&mut inbound, &mut wire, BtMsg::DhtPort(51413))?,
        InboundFrame::Ignored
    );
    assert_eq!(
        outbound.enqueue(&wire, &mut credit, OPTIONS, BtMsg::DhtPort(51413))?,
        QueueStatus::Suppressed
    );
    let malformed = BtMsg::Ltep {
        ext_id: UT_METADATA_ID,
        payload: b"not bencode",
    };
    assert_eq!(
        receive(&mut inbound, &mut wire, malformed)?,
        InboundFrame::Ignored
    );
    let handshake = LtepHandshake {
        metadata_size: Some(123),
        ..LtepHandshake::default()
    };
    let private = wire
        .extension_handshake(&handshake, OPTIONS)?
        .ok_or_else(|| io::Error::other("missing LTEP handshake"))?;
    let advertised = LtepHandshake::decode(&private.payload)?;
    assert_eq!(advertised.metadata_size, None);
    assert_eq!(advertised.extensions.ut_metadata, None);
    assert_eq!(advertised.extensions.ut_pex, None);
    assert_eq!(advertised.reqq, Some(2000));

    wire.set_private(false);
    assert_eq!(
        receive(&mut inbound, &mut wire, BtMsg::DhtPort(51413))?,
        InboundFrame::Event(WireEvent::DhtPort(Port::new(51413)?))
    );
    assert!(receive(&mut inbound, &mut wire, malformed).is_err());
    assert_eq!(
        outbound.enqueue(&wire, &mut credit, OPTIONS, BtMsg::DhtPort(51413))?,
        QueueStatus::Queued
    );
    wire.set_private(true);
    assert_eq!(
        outbound.flush_one(&mut wire, &mut credit, OPTIONS, &mailbox, 11),
        FlushStatus::Empty
    );
    assert!(task.commands.try_recv().is_err());
    Ok(())
}

#[test]
fn ltep_remaps_outgoing_ids_and_bounds_pending_metadata_requests() -> TestResult {
    let mut inbound = Inbound::new(None);
    let mut wire = peer(false);
    assert_eq!(wire.remote_request_limit, 500);
    let extension = BtMsg::Ltep {
        ext_id: 0,
        payload: b"d1:md11:ut_metadatai9e6:ut_pexi7ee4:reqqi12ee",
    };
    assert!(matches!(
        receive(&mut inbound, &mut wire, extension)?,
        InboundFrame::Event(WireEvent::ExtensionHandshake(_))
    ));
    assert_eq!(wire.remote_request_limit, 12);
    assert_eq!(wire.remote_extensions.ut_pex, Some(7));
    let frame = wire
        .encode_metadata(UtMetadata::Request { piece: 0 })?
        .ok_or_else(|| io::Error::other("metadata not negotiated"))?;
    assert_eq!(frame.id, 9);
    let request = BtMsg::Ltep {
        ext_id: UT_METADATA_ID,
        payload: &frame.payload,
    };
    for _ in 0..METADATA_REQ_Q {
        assert_eq!(
            receive(&mut inbound, &mut wire, request)?,
            InboundFrame::Event(WireEvent::MetadataRequest(0))
        );
    }
    assert_eq!(
        receive(&mut inbound, &mut wire, request)?,
        InboundFrame::RejectMetadata(0)
    );
    assert_eq!(wire.pop_metadata_request(), Some(0));
    assert!(matches!(
        receive(&mut inbound, &mut wire, request)?,
        InboundFrame::Event(WireEvent::MetadataRequest(0))
    ));
    wire.set_private(true);
    assert_eq!(wire.pop_metadata_request(), None);
    assert!(
        wire.encode_metadata(UtMetadata::Request { piece: 0 })?
            .is_none()
    );
    Ok(())
}
