//! In-memory uTP pair: two muxes joined by a zero-latency link driven by a simulated clock.

use std::net::SocketAddr;

use bytes::Bytes;
use tokio::sync::mpsc;
use tr_engine::net::FamilyPolicy;
use tr_engine::net::udp_mux::{UdpOutPacket, UdpTx};
use tr_engine::peer::utp::{Mux, UtpCommandRx, UtpEvent, UtpMux, UtpStream};
use tr_engine::seams::RngMode;

use super::TestResult;

pub struct Node {
    pub mux: Mux,
    pub output: mpsc::Receiver<UdpOutPacket>,
    pub commands: UtpCommandRx,
    pub addr: SocketAddr,
}

impl Node {
    pub fn new(seed: u64, addr: &str) -> TestResult<Self> {
        let (tx, output) = UdpTx::channel();
        let (mux, commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(seed));
        Ok(Self {
            mux,
            output,
            commands,
            addr: addr.parse()?,
        })
    }

    /// Delivers packets addressed to `other`; everything else is dropped on the floor.
    pub fn forward_to(&mut self, other: &mut Self, now: u64) {
        while let Ok(packet) = self.output.try_recv() {
            if packet.destination == other.addr {
                other.mux.handle_packet(self.addr, &packet.payload, now);
            }
        }
    }

    pub fn service(&mut self, now: u64) -> TestResult {
        while let Ok(command) = self.commands.try_recv() {
            self.mux
                .handle_command(command, now)
                .map_err(|(_, error)| error)?;
        }
        self.mux.issue_deferred_acks();
        self.mux.tick(now);
        Ok(())
    }

    pub fn stream(&mut self) -> Option<UtpStream> {
        self.mux
            .drain_events()
            .into_iter()
            .find_map(|event| match event {
                UtpEvent::Connected { stream, .. } => Some(stream),
                _ => None,
            })
    }
}

/// One simulated millisecond of link activity in both directions.
pub fn step(a: &mut Node, b: &mut Node, now: u64) -> TestResult {
    a.service(now)?;
    a.forward_to(b, now);
    b.service(now)?;
    b.forward_to(a, now);
    Ok(())
}

/// Establishes a connection `client -> server` and returns both stream halves.
pub fn connect(client: &mut Node, server: &mut Node) -> TestResult<(UtpStream, UtpStream)> {
    client.mux.connect(server.addr, 0)?;
    let (mut out, mut inc, mut probed) = (None, None, false);
    for now in 1..200 {
        step(client, server, now)?;
        out = out.or_else(|| client.stream());
        if let Some(stream) = &out
            && !probed
        {
            // The server leaves SynReceived only once the client's first packet arrives.
            stream.try_write(Bytes::from_static(b"\0"))?;
            probed = true;
        }
        inc = inc.or_else(|| server.stream());
        if out.is_some() && inc.is_some() {
            break;
        }
    }
    if let Some(stream) = &mut inc {
        step(client, server, 200)?;
        while stream.try_recv().is_ok() {}
        let _ = stream.read_drained();
    }
    out.zip(inc)
        .ok_or_else(|| "uTP handshake did not complete".into())
}

/// Streams `total` bytes of a constant pattern; returns `(simulated_ms, bytes_received)`.
pub fn transfer(
    (a, b): (&mut Node, &mut Node),
    (tx, rx): (&UtpStream, &mut UtpStream),
    total: usize,
    mut now: u64,
) -> TestResult<(u64, usize)> {
    const CHUNK: usize = 16 * 1024;
    let (start, mut sent, mut got) = (now, 0usize, 0usize);
    while got < total && now.saturating_sub(start) < 60_000 {
        while sent < total {
            let len = CHUNK.min(total - sent);
            if tx.try_write(Bytes::from(vec![0xA5; len])).is_err() {
                break;
            }
            sent += len;
        }
        now += 1;
        step(a, b, now)?;
        let mut drained = false;
        while let Ok(bytes) = rx.try_recv() {
            assert!(bytes.iter().all(|&byte| byte == 0xA5));
            got += bytes.len();
            drained = true;
        }
        if drained {
            let _ = rx.read_drained();
        }
    }
    Ok((now.saturating_sub(start), got))
}
