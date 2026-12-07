#![forbid(unsafe_code)]

//! Engine spawn and close for the session reactor.

use std::io;
use std::time::Duration;

use tokio::sync::{broadcast, oneshot, watch};
use tokio::time::{Instant, timeout_at};

use crate::disk::lock::ConfigLock;
use crate::error::EngineError;
use crate::log::LogRing;
use crate::seams::{EngineSeams, load_local_zone};
use crate::spawner::ReactorTasks;

use super::SessionActor;
use crate::session::init::StartupState;
use crate::session::settings;
use crate::session::{
    CloseReport, ENGINE_EVENT_CAPACITY, Engine, EngineConfig, EngineHandle, EngineInbox,
    MAX_CLOSE_TIME,
};

pub(in crate::session) fn spawn_actor(
    mut config: EngineConfig,
    seams: EngineSeams,
    lock: ConfigLock,
) -> Result<Engine, EngineError> {
    settings::normalize(&mut config.raw_settings)?;
    let mut state = StartupState::load(&config, &seams)?;
    settings::sync_alt_speeds(&mut config, &mut state);
    state.load_torrents(&config, &seams, false)?;
    let restored = state.torrents.torrents.keys().copied().collect();
    let log = LogRing::new(load_local_zone(&seams.env), None);
    let (handle, commands) = EngineHandle::channel();
    let (events, _) = broadcast::channel(ENGINE_EVENT_CAPACITY);
    let ((failure, died), (close, shutdown)) = (watch::channel(None), oneshot::channel());
    let inbox = EngineInbox {
        config,
        state,
        restored,
        seams,
        commands,
        events: events.clone(),
        failure,
        close: shutdown,
    };
    let actor = SessionActor::new(inbox, log.clone(), lock.try_clone()?)?;
    let mut task = ReactorTasks::default();
    task.spawn(actor.run()).map_err(io::Error::other)?;
    Ok(Engine {
        handle,
        log,
        events,
        died,
        close,
        task,
        lock,
    })
}

pub(in crate::session) async fn close_actor(
    mut engine: Engine,
    duration: Duration,
    may_write_config: bool,
) -> (CloseReport, ConfigLock) {
    let start = Instant::now();
    let deadline = start + duration.min(MAX_CLOSE_TIME);
    let _ = engine.close.send(deadline);
    let mut report = match timeout_at(deadline, engine.task.join_next()).await {
        Ok(Some(Ok(actor))) => {
            actor
                .shutdown(&engine.lock, (deadline, may_write_config))
                .await
        }
        Ok(Some(Err(error))) => {
            log::warn!("Session reactor stopped before shutdown: {error}");
            CloseReport::default()
        }
        Ok(None) => CloseReport::default(),
        Err(_) => {
            engine.task.shutdown().await;
            CloseReport {
                timed_out: true,
                ..CloseReport::default()
            }
        }
    };
    report.elapsed = start.elapsed();
    (report, engine.lock)
}
