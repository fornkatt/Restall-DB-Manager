// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use crate::work::WorkRequest;
use crate::{ResultSink, WorkResult};
use application::Failure;
use application::renodx::game_mods::{GameModDraft, GameModsSession, LoadGameMods, StoreGameMods};
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread::JoinHandle;
use std::{io, thread};

#[cfg(test)]
mod tests;

const THREAD_NAME: &str = "worker";

#[derive(Debug)]
pub struct Worker {
    pub requests: WorkRequests,
    pub thread: WorkerThread,
}

#[derive(Debug)]
pub struct WorkRequests {
    requests: Sender<WorkRequest>,
}

#[derive(Debug)]
pub struct WorkerThread {
    requests: Sender<WorkRequest>,
    thread: JoinHandle<()>,
}

impl Worker {
    pub fn start<F, S>(game_mods_file: F, sink: S) -> io::Result<Worker>
    where
        F: LoadGameMods + StoreGameMods + Send + 'static,
        S: ResultSink,
    {
        let (requests, pending_requests) = mpsc::channel();
        let stop_requests = requests.clone();
        let thread = thread::Builder::new()
            .name(THREAD_NAME.to_string())
            .spawn(move || serve_requests(&game_mods_file, &sink, &pending_requests))?;

        Ok(Worker {
            requests: WorkRequests { requests },
            thread: WorkerThread {
                requests: stop_requests,
                thread,
            },
        })
    }
}

impl WorkRequests {
    pub fn open_game_mods(&self) -> Result<(), Failure> {
        self.send(WorkRequest::OpenGameMods)
    }

    pub fn discard_changes_and_open_game_mods(&self) -> Result<(), Failure> {
        self.send(WorkRequest::DiscardChangesAndOpenGameMods)
    }

    pub fn select_game_mod(&self, list_revision: u32, entry_index: usize) -> Result<(), Failure> {
        self.send(WorkRequest::SelectGameMod {
            list_revision,
            entry_index,
        })
    }

    pub fn apply_game_mod(
        &self,
        list_revision: u32,
        entry_index: usize,
        draft: GameModDraft,
    ) -> Result<(), Failure> {
        self.send(WorkRequest::ApplyGameMod {
            list_revision,
            entry_index,
            draft: Box::new(draft),
        })
    }

    pub fn save_game_mods(&self) -> Result<(), Failure> {
        self.send(WorkRequest::SaveGameMods)
    }

    fn send(&self, request: WorkRequest) -> Result<(), Failure> {
        if self.requests.send(request).is_ok() {
            Ok(())
        } else {
            tracing::error!("the request was not sent because the worker thread ended");
            Err(worker_stopped_failure())
        }
    }
}

impl WorkerThread {
    /// Lets the worker answer the requests it already has, then waits for it to end.
    pub fn finish(self) -> thread::Result<()> {
        // A failed send means the thread has already ended, and `join` reports why.
        let _ = self.requests.send(WorkRequest::Stop);

        self.thread.join()
    }
}

fn serve_requests<F, S>(game_mods_file: &F, sink: &S, pending_requests: &Receiver<WorkRequest>)
where
    F: LoadGameMods + StoreGameMods,
    S: ResultSink,
{
    let mut game_mods = GameModsSession::new();

    tracing::debug!("worker thread started");

    for request in pending_requests {
        let result = match request {
            WorkRequest::OpenGameMods => WorkResult::OpenGameMods(game_mods.open(game_mods_file)),
            WorkRequest::DiscardChangesAndOpenGameMods => {
                WorkResult::DiscardChangesAndOpenGameMods(
                    game_mods.discard_changes_and_open(game_mods_file),
                )
            }
            WorkRequest::SelectGameMod {
                list_revision,
                entry_index,
            } => WorkResult::SelectGameMod(
                game_mods
                    .select_game_mod(list_revision, entry_index)
                    .map(Box::new),
            ),
            WorkRequest::ApplyGameMod {
                list_revision,
                entry_index,
                draft,
            } => WorkResult::ApplyGameMod(game_mods.apply_game_mod(
                list_revision,
                entry_index,
                &draft,
            )),
            WorkRequest::SaveGameMods => WorkResult::SaveGameMods(game_mods.save(game_mods_file)),
            WorkRequest::Stop => break,
        };
        sink.deliver(result);
    }
    tracing::debug!("worker thread stopped");
}

fn worker_stopped_failure() -> Failure {
    Failure {
        summary: "The background worker stopped unexpectedly.".to_string(),
        details: vec!["Restart the app.".to_string()],
    }
}
