// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use application::Failure;
use application::renodx::game_mods::{OpenedGameMods, SelectedGameMod};

#[derive(Debug)]
pub(crate) enum WorkRequest {
    OpenGameMods,
    SelectGameMod { entry_index: usize },
    Stop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkResult {
    OpenGameMods(Result<OpenedGameMods, Failure>),
    SelectGameMod(Result<Box<SelectedGameMod>, Failure>),
}

pub trait ResultSink: Send + 'static {
    fn deliver(&self, result: WorkResult);
}
