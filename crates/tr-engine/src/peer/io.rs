//! A single task owns the peer transport, its ciphers, and its ordered write queue.

use std::collections::VecDeque;
use std::future::{Future, poll_fn};
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::{Buf, BufMut as _, Bytes, BytesMut};
use tokio::io::{AsyncReadExt as _, AsyncWrite};

pub use super::{account_io, grant_bandwidth};
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome};
use crate::peer::wire::UPLOAD_CREDIT_LIMIT;
use crate::peer::{PeerConnection, PeerIoChannels, PeerIoCommand, PeerIoEvent, PeerIoEventSender};
use crate::spawner::ReactorTasks;

#[path = "io_transport.rs"]
mod io_transport;
use io_transport::IO_CHUNK;
pub use io_transport::PeerTransport;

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
}

struct QueuedWrite {
    data: Bytes,
    credit: usize,
    is_piece: bool,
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
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "peer handshake and transport differ",
            ));
        }
        Ok(Self {
            connection,
            transport,
            channels,
            crypto: handshake.crypto,
            prefetched: handshake.buffered,
            // Initial burst so the first exchange does not wait for a bandwidth grant.
            read_allowance: IO_CHUNK,
            write_allowance: IO_CHUNK,
            queued_bytes: 0,
            outbound: VecDeque::new(),
            flushing: false,
        })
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
        let (mut read_buf, peer) = (BytesMut::new(), self.connection.id);
        loop {
            if !self.prefetched.is_empty() && self.read_allowance != 0 {
                let n = self.prefetched.len().min(self.read_allowance);
                let bytes = self.prefetched.split_to(n);
                self.read_allowance -= bytes.len();
                send_event(&self.channels.events, PeerIoEvent::Read { peer, bytes }).await?;
                continue;
            }
            while let Ok(cmd) = self.channels.commands.try_recv() {
                if matches!(cmd, PeerIoCommand::Close) {
                    return Ok(());
                }
                self.command(cmd)?;
            }
            let front = self.outbound.front().map(|entry| {
                entry
                    .data
                    .slice(..entry.data.len().min(self.write_allowance))
            });
            let output = front.as_ref();
            tokio::select! {
                command = self.channels.commands.recv() => match command {
                    None | Some(PeerIoCommand::Close) => return Ok(()),
                    Some(command) => self.command(command)?,
                },
                io = poll_fn(|cx| poll_progress(cx, &mut self.transport, &mut self.flushing, &mut read_buf, self.read_allowance, output)) => {
                    match io? {
                        Progress::Read(mut bytes) => {
                            if let HandshakeCrypto::Rc4(ciphers) = &mut self.crypto {
                                bytes = cipher_bytes(bytes, &mut ciphers.read);
                            }
                            self.read_allowance -= bytes.len();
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
                self.read_allowance = read;
                self.write_allowance = write;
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
                    return Err(io::Error::new(
                        io::ErrorKind::WouldBlock,
                        "peer output queue is full",
                    ));
                }
                if !data.is_empty() {
                    if let HandshakeCrypto::Rc4(ciphers) = &mut self.crypto {
                        data = cipher_bytes(data, &mut ciphers.write);
                    }
                    self.queued_bytes += data.len();
                    if !is_piece
                        && let Some(back) = self.outbound.back_mut()
                        && !back.is_piece
                        && back.data.len() + data.len() <= 4096
                    {
                        let mut merged = BytesMut::with_capacity(back.data.len() + data.len());
                        merged.extend_from_slice(&back.data);
                        merged.extend_from_slice(&data);
                        back.data = merged.freeze();
                        back.credit += upload_credit;
                    } else {
                        self.outbound.push_back(QueuedWrite {
                            data,
                            credit: upload_credit,
                            is_piece,
                        });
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
        front.data.advance(bytes);
        let credit = front.credit.min(bytes);
        let piece_bytes = if front.is_piece { bytes } else { 0 };
        front.credit -= credit;
        if front.data.is_empty() {
            self.outbound.pop_front();
        }
        self.queued_bytes -= bytes;
        self.write_allowance -= bytes;
        (credit, piece_bytes)
    }
}

async fn send_event(sender: &PeerIoEventSender, event: PeerIoEvent) -> io::Result<()> {
    sender
        .send(event)
        .await
        .map_err(|_| io::ErrorKind::BrokenPipe.into())
}

fn poll_progress(
    cx: &mut Context<'_>,
    transport: &mut PeerTransport,
    flushing: &mut bool,
    read_buf: &mut BytesMut,
    read: usize,
    output: Option<&Bytes>,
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
    let size = read.min(IO_CHUNK);
    if size != 0 {
        if let Some(stream) = transport.tcp_stream_mut() {
            return poll_tcp_burst(stream, cx, size, read_buf);
        }
        read_buf.reserve(IO_CHUNK);
        let mut reader = (&mut *transport).take(size as u64);
        let fut = std::pin::pin!(reader.read_buf(read_buf));
        if let Poll::Ready(result) = fut.poll(cx) {
            if result? == 0 {
                return Poll::Ready(Ok(Progress::Eof));
            }
            let bytes = read_buf.split().freeze();
            return Poll::Ready(Ok(Progress::Read(bytes)));
        }
    }
    Poll::Pending
}

fn poll_tcp_burst(
    stream: &mut tokio::net::TcpStream,
    cx: &mut Context<'_>,
    limit: usize,
    buf: &mut BytesMut,
) -> Poll<io::Result<Progress>> {
    loop {
        std::task::ready!(stream.poll_read_ready(cx))?;
        buf.reserve(limit);
        let mut eof = false;
        while buf.len() < limit {
            let rem = limit - buf.len();
            let mut dst = (&mut *buf).limit(rem);
            match stream.try_read_buf(&mut dst) {
                Ok(0) => {
                    eof = true;
                    break;
                }
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Poll::Ready(Err(e)),
            }
        }
        if !buf.is_empty() {
            return Poll::Ready(Ok(Progress::Read(buf.split().freeze())));
        }
        if eof {
            return Poll::Ready(Ok(Progress::Eof));
        }
    }
}

fn cipher_bytes(bytes: Bytes, cipher: &mut tr_codec::crypto::Rc4) -> Bytes {
    let mut m = bytes
        .try_into_mut()
        .unwrap_or_else(|s| BytesMut::from(s.as_ref()));
    cipher.apply(&mut m);
    m.freeze()
}
