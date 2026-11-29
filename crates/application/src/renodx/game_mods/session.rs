// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use super::{GameModSummary, GameModsEditor, LoadGameMods, messages};
use crate::Failure;
use crate::renodx::game_mods::draft::GameModDraft;

#[cfg(test)]
mod tests;

/// What the user has open: nothing, or one game mods editor.
#[derive(Debug, Default)]
pub struct GameModsSession {
    editor: Option<GameModsEditor>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedGameMods {
    pub summaries: Vec<GameModSummary>,
    pub notices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedGameMod {
    pub entry_index: usize,
    pub draft: GameModDraft,
}

impl GameModsSession {
    pub fn new() -> GameModsSession {
        GameModsSession::default()
    }

    /// Reads the file again on every call. A failure keeps what was open before.
    pub fn open<F: LoadGameMods>(&mut self, file: &F) -> Result<OpenedGameMods, Failure> {
        let editor = GameModsEditor::open(file)?;
        let opened = OpenedGameMods {
            summaries: editor.summaries(),
            notices: editor.notices(),
        };

        self.editor = Some(editor);

        Ok(opened)
    }

    /// # Panics
    ///
    /// Panics if no file was opened before, which only a bug in the caller can cause.
    pub fn select_game_mod(&self, entry_index: usize) -> Result<SelectedGameMod, Failure> {
        let editor = self
            .editor
            .as_ref()
            .expect("a game mod should only be selected after the file was opened");

        match editor.draft(entry_index) {
            Some(draft) => Ok(SelectedGameMod { entry_index, draft }),
            None => Err(messages::game_mod_not_in_list_failure()),
        }
    }
}
