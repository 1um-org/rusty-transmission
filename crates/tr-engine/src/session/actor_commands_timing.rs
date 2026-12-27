//! Mailbox wait and reactor time of engine commands.

use std::time::Instant;

use crate::session::EngineCommand;
use crate::session::actor::{SessionActor, actor_wire::micros};

impl SessionActor {
    /// `on_command` with the mailbox wait and the reactor time counted apart.
    pub(in crate::session::actor) async fn on_queued_command(
        &mut self,
        queued: Instant,
        command: EngineCommand,
    ) {
        let wait = micros(queued);
        let started = Instant::now();
        self.on_command(command).await;
        let exec = micros(started);
        let t = self.tel();
        t.commands = t.commands.saturating_add(1);
        t.command_queue_us = t.command_queue_us.saturating_add(wait);
        t.command_queue_max_us = t.command_queue_max_us.max(wait);
        t.command_exec_us = t.command_exec_us.saturating_add(exec);
        t.command_exec_max_us = t.command_exec_max_us.max(exec);
    }
}
