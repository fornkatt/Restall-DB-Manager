// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use application::Failure;
use application::renodx::game_mods::{
    ApplyGameModOutcome, GameModDraft, OpenedGameMods, SavedGameMods, SelectedGameMod,
};

#[derive(Debug)]
pub(crate) enum WorkRequest {
    OpenGameMods,
    DiscardChangesAndOpenGameMods,
    SelectGameMod {
        list_revision: u32,
        entry_index: usize,
    },
    ApplyGameMod {
        list_revision: u32,
        entry_index: usize,
        draft: Box<GameModDraft>,
    },
    SaveGameMods,
    Stop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkResult {
    OpenGameMods(Result<OpenedGameMods, Failure>),
    DiscardChangesAndOpenGameMods(Result<OpenedGameMods, Failure>),
    SelectGameMod(Result<Box<SelectedGameMod>, Failure>),
    ApplyGameMod(ApplyGameModOutcome),
    SaveGameMods(Result<SavedGameMods, Failure>),
}

pub trait ResultSink: Send + 'static {
    fn deliver(&self, result: WorkResult);
}
