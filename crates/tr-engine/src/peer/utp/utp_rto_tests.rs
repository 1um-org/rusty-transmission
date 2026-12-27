use super::*;

#[test]
fn rto_cuts_cwnd_before_resend_and_paces_oldest_packets_first() -> TestResult {
    use crate::net::{FamilyPolicy, udp_mux::UdpTx};
    use crate::peer::utp::{Mux, UtpCommand, UtpMux, UtpStreamCmd};
    use crate::seams::RngMode;

    let (udp, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(udp, FamilyPolicy::V4Only, RngMode::Seeded(11));
    let conn_id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut syn_ack = header(PacketKind::State, syn.connection_id, 10, syn.seq);
    syn_ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _ = mux.drain_events();

    // Emit 3 packets at t=10 so all share the same initial send timestamp.
    for _ in 0..3 {
        assert!(
            mux.handle_command(
                UtpCommand {
                    conn_id,
                    command: UtpStreamCmd::Write(Bytes::from_static(&[9; 100])),
                },
                10
            )
            .is_ok()
        );
    }
    let mut initial_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            initial_seqs.push(p.header.seq);
        }
    }
    let [s0, s1, s2] = initial_seqs.as_slice() else {
        return Err("expected 3 initial data packets".into());
    };
    let (s0, s1, s2) = (*s0, *s1, *s2);
    let _ = mux.take_telemetry();

    // At t=3010 (rto=3000), only 2 packets resend due to pacing; s2 stays at at=10.
    mux.tick(3010);
    let mut tick1_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            tick1_seqs.push(p.header.seq);
        }
    }
    assert_eq!(tick1_seqs, vec![s0, s1]);
    let tel1 = mux.take_telemetry();
    assert_eq!((tel1.rto, tel1.rto_events), (2, 1));

    // At t=9010 (new rto=6000), all 3 are expired, and s2 (at=10) is older than s0..=s1 (at=3010).
    mux.tick(9010);
    let mut tick2_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            tick2_seqs.push(p.header.seq);
        }
    }
    assert_eq!(tick2_seqs, vec![s2, s0]);
    let tel2 = mux.take_telemetry();
    assert_eq!((tel2.rto, tel2.rto_events), (2, 1));

    // Next tick in same RTO epoch (rto=12000) resends the remaining packet without another rto_event.
    mux.tick(9060);
    let mut tick3_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            tick3_seqs.push(p.header.seq);
        }
    }
    assert_eq!(tick3_seqs, vec![s1]);
    let tel3 = mux.take_telemetry();
    assert_eq!((tel3.rto, tel3.rto_events), (1, 0));
    Ok(())
}

#[test]
fn rto_cuts_cwnd_before_burst_runs() -> TestResult {
    use crate::net::{FamilyPolicy, udp_mux::UdpTx};
    use crate::peer::utp::{Mux, UtpCommand, UtpMux, UtpStreamCmd};
    use crate::seams::RngMode;

    let (udp, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(udp, FamilyPolicy::V4Only, RngMode::Seeded(12));
    let conn_id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut syn_ack = header(PacketKind::State, syn.connection_id, 10, syn.seq);
    syn_ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _connected = mux.drain_events();

    // Acknowledge an initial 969-byte packet to raise MTU floor to 989 (969 payload) and set rto=1000.
    assert!(
        mux.handle_command(
            UtpCommand {
                conn_id,
                command: UtpStreamCmd::Write(Bytes::from(vec![0x33; 969])),
            },
            10
        )
        .is_ok()
    );
    while output.try_recv().is_ok() {}

    let mut ack1 = header(
        PacketKind::State,
        syn.connection_id,
        10,
        syn.seq.wrapping_add(1),
    );
    ack1.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(ack1, &[])?, 11));

    // Fill the grown cwnd with non-probe segments and leave trailing bytes queued.
    for _ in 0..3 {
        assert!(
            mux.handle_command(
                UtpCommand {
                    conn_id,
                    command: UtpStreamCmd::Write(Bytes::from(vec![0x44; 500])),
                },
                12
            )
            .is_ok()
        );
    }
    assert!(
        mux.handle_command(
            UtpCommand {
                conn_id,
                command: UtpStreamCmd::Write(Bytes::from(vec![0x44; 4000])),
            },
            12
        )
        .is_ok()
    );
    let mut initial_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            initial_seqs.push(p.header.seq);
        }
    }
    assert!(initial_seqs.len() >= 3);
    let _ = mux.take_telemetry();

    mux.tick(5000);
    let mut resent_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            resent_seqs.push(p.header.seq);
        }
    }
    let tel = mux.take_telemetry();
    // Only the two oldest expired packets resend; burst() does not emit new data into the cut cwnd.
    assert_eq!((tel.rto, tel.rto_events, tel.mtu_probe_failures), (2, 1, 0));
    assert_eq!(Some(resent_seqs.as_slice()), initial_seqs.get(..2));
    Ok(())
}
