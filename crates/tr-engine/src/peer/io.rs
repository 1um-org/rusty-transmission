//! A single task owns the peer transport, its ciphers, and its ordered write queue.

use std::collections::VecDeque;
use std::future::poll_fn;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::{Buf, Bytes};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::mpsc::error::TrySendError;

use crate::bandwidth::{BandwidthTree, Direction, PeerKey};
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome};
use crate::peer::wire::{UPLOAD_CREDIT_LIMIT, UploadCredit};
use crate::peer::{
    PeerConnection, PeerConnectionId, PeerIoChannels, PeerIoCommand, PeerIoEvent,
    PeerIoEventSender, PeerIoMailbox,
};
use crate::spawner::ReactorTasks;

#[path = "io_transport.rs"]
mod io_transport;
use io_transport::IO_CHUNK;
pub use io_transport::PeerTransport;

const MAX_PENDING_WRITES: usize = 128;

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
            read_allowance: 0,
            write_allowance: 0,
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
        let event = PeerIoEvent::Closed {
            peer: self.connection.id,
            error,
        };
        let _ = send_event(&self.channels.events, event).await;
    }

    async fn pump(&mut self) -> io::Result<()> {
        let mut input = [0; IO_CHUNK];
        loop {
            let peer = self.connection.id;
            if !self.prefetched.is_empty() && self.read_allowance != 0 {
                let bytes = self
                    .prefetched
                    .split_to(self.prefetched.len().min(self.read_allowance));
                self.read_allowance -= bytes.len();
                send_event(&self.channels.events, PeerIoEvent::Read { peer, bytes }).await?;
                continue;
            }
            let output = self
                .outbound
                .front()
                .and_then(|entry| entry.data.get(..entry.data.len().min(self.write_allowance)));
            tokio::select! {
                command = self.channels.commands.recv() => match command {
                    None | Some(PeerIoCommand::Close) => return Ok(()),
                    Some(command) => self.command(command)?,
                },
                io = poll_fn(|cx| poll_progress(cx, &mut self.transport, &mut self.flushing, &mut input, self.read_allowance, output)) => {
                    match io? {
                        Progress::Read(mut bytes) => {
                            if let HandshakeCrypto::Rc4(ciphers) = &mut self.crypto {
                                bytes = cipher_bytes(bytes, &mut ciphers.read);
                            }
                            self.read_allowance -= bytes.len();
                            send_event(&self.channels.events, PeerIoEvent::Read { peer, bytes }).await?;
                        }
                        Progress::Write(bytes) => {
                            let credit = self.commit_write(bytes);
                            send_event(&self.channels.events, PeerIoEvent::Written { peer, bytes, upload_credit: credit }).await?;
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
                    self.outbound.push_back(QueuedWrite {
                        data,
                        credit: upload_credit,
                    });
                }
            }
            PeerIoCommand::Close => {}
        }
        Ok(())
    }

    fn commit_write(&mut self, bytes: usize) -> usize {
        let Some(front) = self.outbound.front_mut() else {
            return 0;
        };
        front.data.advance(bytes);
        let credit = front.credit.min(bytes);
        front.credit -= credit;
        if front.data.is_empty() {
            self.outbound.pop_front();
        }
        self.queued_bytes -= bytes;
        self.write_allowance -= bytes;
        credit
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
    input: &mut [u8],
    read: usize,
    output: Option<&[u8]>,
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
        && let Poll::Ready(result) = Pin::new(&mut *transport).poll_write(cx, output)
    {
        let bytes = result?;
        if bytes == 0 {
            return Poll::Ready(Err(io::ErrorKind::WriteZero.into()));
        }
        *flushing = true;
        return Poll::Ready(Ok(Progress::Write(bytes)));
    }
    let size = read.min(input.len());
    if size != 0
        && let Some(buffer) = input.get_mut(..size)
    {
        let mut buffer = ReadBuf::new(buffer);
        if let Poll::Ready(result) = Pin::new(transport).poll_read(cx, &mut buffer) {
            result?;
            let data = buffer.filled();
            return Poll::Ready(Ok(if data.is_empty() {
                Progress::Eof
            } else {
                Progress::Read(Bytes::copy_from_slice(data))
            }));
        }
    }
    Poll::Pending
}

fn cipher_bytes(bytes: Bytes, cipher: &mut tr_codec::crypto::Rc4) -> Bytes {
    let mut mutable = bytes
        .try_into_mut()
        .unwrap_or_else(|shared| bytes::BytesMut::from(shared.as_ref()));
    cipher.apply(&mut mutable);
    mutable.freeze()
}

pub fn grant_bandwidth(
    tree: &BandwidthTree,
    peer: PeerConnectionId,
    mailbox: &PeerIoMailbox,
    read: u64,
    write: u64,
) -> Result<(), TrySendError<PeerIoCommand>> {
    let peer = PeerKey(peer.0);
    let read = usize::try_from(tree.clamp(peer, Direction::Download, read)).unwrap_or(usize::MAX);
    let write = usize::try_from(tree.clamp(peer, Direction::Upload, write)).unwrap_or(usize::MAX);
    mailbox.try_send(PeerIoCommand::Bandwidth { read, write })
}

pub fn account_io(
    tree: &mut BandwidthTree,
    credit: &mut UploadCredit,
    event: &PeerIoEvent,
    now_ms: i64,
) {
    match event {
        PeerIoEvent::Read { peer, bytes } => tree.consume(
            PeerKey(peer.0),
            Direction::Download,
            bytes.len() as u64,
            false,
            now_ms,
        ),
        PeerIoEvent::Written {
            peer,
            bytes,
            upload_credit,
        } => {
            tree.consume(
                PeerKey(peer.0),
                Direction::Upload,
                *bytes as u64,
                false,
                now_ms,
            );
            credit.release(*peer, *upload_credit);
        }
        PeerIoEvent::UploadReleased { peer, bytes } => {
            credit.release(*peer, *bytes);
        }
        PeerIoEvent::Closed { peer, .. } => {
            credit.release_peer(*peer);
        }
    }
}
