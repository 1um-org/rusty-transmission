//! A single task owns the peer transport, its ciphers, and its ordered write queue.

use std::collections::VecDeque;
use std::future::poll_fn;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::{Buf, Bytes, BytesMut};
use tokio::io::AsyncWrite;

pub use super::{account_io, grant_bandwidth};
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome};
use crate::peer::wire::UPLOAD_CREDIT_LIMIT;
use crate::peer::{PeerConnection, PeerIoChannels, PeerIoCommand, PeerIoEvent, PeerIoEventSender};
use crate::spawner::ReactorTasks;

#[path = "io_transport.rs"]
mod io_transport;
use io_transport::IO_CHUNK;
pub use io_transport::PeerTransport;
pub(crate) use io_transport::{READ_CHUNK, framed_ready_len};

const MAX_PENDING_WRITES: usize = 256;

pub struct PeerIo {
    connection: PeerConnection,
    transport: PeerTransport,
    channels: PeerIoChannels,
    crypto: HandshakeCrypto,
    prefetched: Bytes,
    read_allowance: usize,
    write_allowance: usize,
    queued_bytes: usize,
    outbound: VecDeque<QueuedWrite>,
    flushing: bool,
    framed: bool,
}

// Remaining frame, outstanding queue credit, remaining piece header (None for control).
struct QueuedWrite(Bytes, usize, Option<usize>);

impl QueuedWrite {
    fn advance(&mut self, bytes: usize) -> usize {
        self.0.advance(bytes);
        let Some(header) = &mut self.2 else { return 0 };
        let overhead = bytes.min(*header);
        *header -= overhead;
        bytes - overhead
    }
}

fn io_err(kind: io::ErrorKind, msg: &'static str) -> io::Error {
    io::Error::new(kind, msg)
}

enum Progress {
    Read(Bytes),
    Write(usize),
    Eof,
}

impl PeerIo {
    pub fn new(
        connection: PeerConnection,
        transport: PeerTransport,
        handshake: HandshakeOutcome,
        channels: PeerIoChannels,
    ) -> io::Result<Self> {
        if connection.addr != handshake.peer
            || connection.torrent != handshake.torrent.torrent
            || connection.direction != handshake.direction
            || connection.transport != handshake.transport
            || connection.transport != transport.kind()
        {
            return Err(io_err(io::ErrorKind::InvalidInput, "handshake mismatch"));
        }
        Ok(Self {
            connection,
            transport,
            channels,
            crypto: handshake.crypto,
            prefetched: handshake.buffered,
            read_allowance: 0,
            write_allowance: 0,
            queued_bytes: 0,
            outbound: VecDeque::new(),
            flushing: false,
            framed: false,
        })
    }

    /// Coalesce partial reads on BitTorrent wire frame boundaries before notifying the reactor.
    pub(crate) fn framed(mut self) -> Self {
        self.framed = true;
        self
    }

    pub fn start(self, tasks: &mut ReactorTasks<()>) -> io::Result<tokio::task::AbortHandle> {
        tasks.spawn(self.run()).map_err(io::Error::other)
    }

    pub async fn run(mut self) {
        let error = self.pump().await.err();
        self.transport.close();
        let peer = self.connection.id;
        let _ = send_event(&self.channels.events, PeerIoEvent::Closed { peer, error }).await;
    }

    async fn pump(&mut self) -> io::Result<()> {
        let (mut read_buf, mut frame_rem, peer) = (BytesMut::new(), 0usize, self.connection.id);
        if self.framed && !self.prefetched.is_empty() {
            read_buf.extend_from_slice(&self.prefetched);
            self.prefetched = Bytes::new();
        }
        loop {
            if !self.prefetched.is_empty() && self.read_allowance != 0 {
                let n = self.prefetched.len().min(self.read_allowance);
                let bytes = self.prefetched.split_to(n);
                self.read_allowance = self.read_allowance.saturating_sub(bytes.len());
                send_event(&self.channels.events, PeerIoEvent::Read { peer, bytes }).await?;
                continue;
            }
            while let Ok(cmd) = self.channels.commands.try_recv() {
                if matches!(cmd, PeerIoCommand::Close) {
                    return Ok(());
                }
                self.command(cmd)?;
            }
            if self.framed && !read_buf.is_empty() {
                let ready = framed_ready_len(&read_buf, self.read_allowance, &mut frame_rem);
                if ready != 0 {
                    let bytes = read_buf.split_to(ready).freeze();
                    release_empty_utp_buf(&mut read_buf, self.transport.is_utp());
                    self.read_allowance = self.read_allowance.saturating_sub(bytes.len());
                    send_event(&self.channels.events, PeerIoEvent::Read { peer, bytes }).await?;
                    continue;
                }
            }
            let front = self.outbound.front().map(|e| match e.2 {
                Some(_) => e.0.slice(..e.0.len().min(self.write_allowance)),
                None => e.0.clone(),
            });
            let output = front.as_ref();
            let framed = self.framed;
            tokio::select! {
                command = self.channels.commands.recv() => match command {
                    None | Some(PeerIoCommand::Close) => return Ok(()),
                    Some(command) => self.command(command)?,
                },
                io = poll_fn(|cx| poll_progress(cx, &mut self.transport, &mut self.flushing, (&mut read_buf, &mut frame_rem, framed), self.read_allowance, output, &mut self.crypto)) => {
                    match io? {
                        Progress::Read(bytes) => {
                            self.read_allowance = self.read_allowance.saturating_sub(bytes.len());
                            send_event(&self.channels.events, PeerIoEvent::Read { peer, bytes }).await?;
                        }
                        Progress::Write(bytes) => {
                            let (upload_credit, piece_bytes) = self.commit_write(bytes);
                            let ev = PeerIoEvent::Written { peer, bytes, upload_credit, piece_bytes };
                            send_event(&self.channels.events, ev).await?;
                        }
                        Progress::Eof => return Ok(()),
                    }
                }
            }
        }
    }

    fn command(&mut self, command: PeerIoCommand) -> io::Result<()> {
        match command {
            PeerIoCommand::ReadAllowance(bytes) => self.read_allowance = bytes,
            PeerIoCommand::Bandwidth { read, write } => {
                (self.read_allowance, self.write_allowance) = (read, write);
            }
            PeerIoCommand::Write {
                mut data,
                upload_credit,
                is_piece,
            } => {
                if upload_credit > data.len()
                    || data.len() > UPLOAD_CREDIT_LIMIT - self.queued_bytes
                    || self.outbound.len() >= MAX_PENDING_WRITES
                {
                    return Err(io_err(io::ErrorKind::WouldBlock, "peer output queue full"));
                }
                if !data.is_empty() {
                    if let HandshakeCrypto::Rc4(ciphers) = &mut self.crypto {
                        data = cipher_bytes(data, &mut ciphers.write);
                    }
                    self.queued_bytes += data.len();
                    if !is_piece
                        && let Some(back) = self.outbound.back_mut()
                        && back.2.is_none()
                        && back.0.len() + data.len() <= 4096
                    {
                        let mut merged = BytesMut::with_capacity(back.0.len() + data.len());
                        merged.extend_from_slice(&back.0);
                        merged.extend_from_slice(&data);
                        (back.0, back.1) = (merged.freeze(), back.1 + upload_credit);
                    } else {
                        self.outbound.push_back(QueuedWrite(
                            data,
                            upload_credit,
                            is_piece.then_some(13),
                        ));
                    }
                }
            }
            PeerIoCommand::Close => {}
        }
        Ok(())
    }

    fn commit_write(&mut self, bytes: usize) -> (usize, usize) {
        let Some(front) = self.outbound.front_mut() else {
            return (0, 0);
        };
        let piece_bytes = front.advance(bytes);
        let credit = front.1.min(bytes);
        front.1 -= credit;
        if front.0.is_empty() {
            self.outbound.pop_front();
        }
        self.queued_bytes -= bytes;
        self.write_allowance = self.write_allowance.saturating_sub(piece_bytes);
        (credit, piece_bytes)
    }
}

async fn send_event(sender: &PeerIoEventSender, event: PeerIoEvent) -> io::Result<()> {
    let res = sender.send(event).await;
    res.map_err(|_| io::ErrorKind::BrokenPipe.into())
}

fn poll_progress(
    cx: &mut Context<'_>,
    transport: &mut PeerTransport,
    flushing: &mut bool,
    (read_buf, frame_rem, framed): (&mut BytesMut, &mut usize, bool),
    read: usize,
    output: Option<&Bytes>,
    crypto: &mut HandshakeCrypto,
) -> Poll<io::Result<Progress>> {
    if let Poll::Ready(Err(error)) = transport.poll_drained(cx) {
        return Poll::Ready(Err(error));
    }
    if *flushing && let Poll::Ready(result) = Pin::new(&mut *transport).poll_flush(cx) {
        result?;
        *flushing = false;
    }
    if !*flushing
        && let Some(output) = output.filter(|bytes| !bytes.is_empty())
        && let Poll::Ready(result) = transport.poll_write_bytes(cx, output)
    {
        let bytes = result?;
        if bytes == 0 {
            return Poll::Ready(Err(io::ErrorKind::WriteZero.into()));
        }
        *flushing = transport.tcp_stream_mut().is_none();
        return Poll::Ready(Ok(Progress::Write(bytes)));
    }
    loop {
        let chunk = if framed { READ_CHUNK } else { IO_CHUNK };
        let size = read.saturating_sub(read_buf.len()).min(chunk);
        if size == 0 {
            return Poll::Pending;
        }
        let start = read_buf.len();
        let ready = std::task::ready!(transport.poll_read_burst(cx, size, read_buf, framed))?;
        if !ready {
            return Poll::Ready(Ok(if read_buf.is_empty() {
                Progress::Eof
            } else {
                Progress::Read(std::mem::take(read_buf).freeze())
            }));
        }
        if let HandshakeCrypto::Rc4(ciphers) = crypto
            && let Some(slice) = read_buf.get_mut(start..)
        {
            ciphers.read.apply(slice);
        }
        let bytes = if !framed {
            std::mem::take(read_buf).freeze()
        } else {
            let n = framed_ready_len(read_buf, read, frame_rem);
            if n == 0 {
                continue;
            }
            let out = read_buf.split_to(n).freeze();
            release_empty_utp_buf(read_buf, transport.is_utp());
            out
        };
        return Poll::Ready(Ok(Progress::Read(bytes)));
    }
}

fn release_empty_utp_buf(read_buf: &mut BytesMut, is_utp: bool) {
    if is_utp && read_buf.is_empty() && read_buf.capacity() != 0 {
        *read_buf = BytesMut::new();
    }
}

fn cipher_bytes(bytes: Bytes, cipher: &mut tr_codec::crypto::Rc4) -> Bytes {
    let res = bytes.try_into_mut();
    let mut m = res.unwrap_or_else(|s| BytesMut::from(s.as_ref()));
    cipher.apply(&mut m);
    m.freeze()
}

#[cfg(test)]
#[path = "io_tests.rs"]
mod tests;

#[test]
fn partial_piece_writes_exclude_framing_once() {
    let mut frame = QueuedWrite(Bytes::from_static(&[0; 62]), 62, Some(13));
    assert_eq!(frame.advance(4), 0);
    assert_eq!(frame.advance(12), 3);
    assert_eq!(frame.advance(46), 46);
    let mut control = QueuedWrite(Bytes::from_static(&[0; 23]), 0, None);
    assert_eq!(control.advance(23), 0);
}
