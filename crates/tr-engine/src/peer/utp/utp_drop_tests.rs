use super::*;
use crate::seams::UtpRxDropReason;

#[test]
fn one_expiry_resends_many_packets_but_is_one_event() -> TestResult {
    use crate::peer::utp::{UtpCommand, UtpStreamCmd};
    use bytes::Bytes;

    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(11));
    let id = mux.connect(B, 0)?;
    let wire = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut syn_ack = header(PacketKind::State, wire.connection_id, 10, wire.seq);
    syn_ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _ = mux.drain_events();
    // Small writes leave as separate packets, all inside the initial window.
    for _ in 0..4 {
        let command = UtpStreamCmd::Write(Bytes::from_static(&[7; 100]));
        assert!(
            mux.handle_command(
                UtpCommand {
                    conn_id: id,
                    command
                },
                2
            )
            .is_ok()
        );
    }
    let _ = mux.take_telemetry();
    mux.tick(20_000);
    let t1 = mux.take_telemetry();
    assert_eq!((t1.rto, t1.rto_events, t1.mtu_probe_failures), (2, 1, 0));
    mux.tick(20_050);
    let t2 = mux.take_telemetry();
    assert_eq!((t2.rto, t2.rto_events, t2.mtu_probe_failures), (2, 0, 0));
    Ok(())
}

#[test]
fn mux_rx_drops_are_split_by_reason() -> TestResult {
    use crate::peer::utp::{UtpCommand, UtpStreamCmd};
    use bytes::Bytes;

    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(15));
    let conn_id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut syn_ack = header(PacketKind::State, syn.connection_id, 100, syn.seq);
    syn_ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _connected = mux.drain_events();
    let _ = mux.take_telemetry();

    // Window drop: sequence number beyond MAX_SEQUENCE_WINDOW (1024).
    assert!(mux.handle_packet(
        B,
        &frame(
            header(PacketKind::Data, syn.connection_id, 101 + 1500, syn.seq),
            b"win"
        )?,
        2
    ));

    // Reorder drop: exceed MAX_OOO_SMALL_PACKETS (64) out-of-order small packets.
    for offset in 1..=65u16 {
        assert!(mux.handle_packet(
            B,
            &frame(
                header(PacketKind::Data, syn.connection_id, 101 + offset, syn.seq),
                b"ooo"
            )?,
            3
        ));
    }

    // Space drop: consume nearly all global uTP buffer budget so the next packet fails room.
    let fill = UTP_IN_FLIGHT_LIMIT
        .saturating_sub(mux.buffered())
        .saturating_sub(4);
    assert!(
        mux.handle_command(
            UtpCommand {
                conn_id,
                command: UtpStreamCmd::Write(Bytes::from(vec![1u8; fill])),
            },
            4
        )
        .is_ok()
    );
    // Send a 64-byte packet when global room is <= 4.
    let space_payload = [2u8; 64];
    assert!(mux.handle_packet(
        B,
        &frame(
            header(PacketKind::Data, syn.connection_id, 101 + 66, syn.seq),
            &space_payload
        )?,
        5
    ));
    let tel = mux.take_telemetry();
    assert_eq!(tel.rx_drops, 3);
    assert_eq!(
        (
            tel.rx_drops_by_reason.get(UtpRxDropReason::Window.index()),
            tel.rx_drops_by_reason.get(UtpRxDropReason::Reorder.index()),
            tel.rx_drops_by_reason.get(UtpRxDropReason::Space.index()),
        ),
        (Some(&1), Some(&1), Some(&1))
    );
    Ok(())
}
