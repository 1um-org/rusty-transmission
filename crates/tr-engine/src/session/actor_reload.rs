#![forbid(unsafe_code)]

//! Apply reload settings and read local blocklists through the disk pool.

use std::io;

use tr_codec::json::Value;

use crate::discovery::blocklist::Blocklist;
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::init::load_blocklist;
use crate::session::{EngineConfig, EngineEvent, Reply, settings};

use super::actor_commands::{object, respond};
use super::{Completion, SessionActor, busy};

pub(super) enum BlocklistReply {
    Update(Reply<Value>),
    Reload(Reply<()>),
}

impl SessionActor {
    pub(super) fn reload(&mut self, mut config: EngineConfig, reply: Reply<()>) {
        let prior = &self.inbox.config;
        if config.config_dir != prior.config_dir
            || config.profile != prior.profile
            || config.roots.roots() != prior.roots.roots()
        {
            return respond(
                reply,
                Err(EngineError::PrivacyBlocked(
                    "startup configuration differs".into(),
                )),
            );
        }
        if let Err(error) = settings::normalize(&mut config.raw_settings) {
            return respond(reply, Err(error));
        }
        if self.work.reloading_blocklist || self.work.blocklist_updates != 0 {
            return respond(reply, Err(busy("blocklist work is pending")));
        }
        let dir = match self
            .work
            .reserve()
            .and_then(|()| self.inbox.state.dirs.blocklists.try_clone())
        {
            Ok(dir) => dir,
            Err(error) => return respond(reply, Err(error)),
        };
        let change = settings::SettingsChange {
            rebind: config.raw_settings.get("peer_port") != prior.raw_settings.get("peer_port"),
            raw: config.raw_settings.clone(),
        };
        if let Err(error) = self.apply_settings(change) {
            return respond(reply, Err(error));
        }
        self.inbox.config = config.clone();
        let work = match self
            .work
            .disk
            .try_submit(DiskJobKind::Read, move || load_blocklist(&dir, &config))
        {
            Ok(work) => work,
            Err(error) => return respond(reply, Err(busy(error))),
        };
        if let Err(error) = self.work.spawn(async move {
            Completion::Blocklist(
                BlocklistReply::Reload(reply),
                work.await
                    .map_err(io::Error::other)
                    .map_err(EngineError::from)
                    .and_then(std::convert::identity),
            )
        }) {
            log::warn!("Blocklist reload could not start: {error}");
        } else {
            self.work.reloading_blocklist = true;
        }
    }

    pub(super) fn finish_blocklist(
        &mut self,
        reply: BlocklistReply,
        result: Result<Blocklist, EngineError>,
    ) {
        match &reply {
            BlocklistReply::Update(_) => {
                self.work.blocklist_updates = self.work.blocklist_updates.saturating_sub(1);
            }
            BlocklistReply::Reload(_) => self.work.reloading_blocklist = false,
        }
        let result = result.map(|mut blocklist| {
            blocklist.set_enabled(self.inbox.state.blocklist.is_enabled());
            let blocked = self.network.manager.prune_blocked(&blocklist);
            for peer in blocked {
                self.disconnect(peer);
            }
            let count = blocklist.ranges().len();
            self.inbox.state.blocklist = blocklist;
            self.publish(EngineEvent::SessionChanged);
            count
        });
        match reply {
            BlocklistReply::Update(reply) => respond(
                reply,
                result.map(|count| object([("blocklist_size", count.into())])),
            ),
            BlocklistReply::Reload(reply) => respond(reply, result.map(|_| ())),
        }
    }
}
