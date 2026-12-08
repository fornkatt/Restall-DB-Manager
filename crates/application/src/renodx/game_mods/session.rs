// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use super::{GameModSummary, LoadGameMods, StoreGameMods, messages};
use crate::Failure;
use crate::renodx::game_mods::draft::{GameModDraft, GameModDraftErrors};
use crate::renodx::game_mods::editor::GameModsEditor;

#[cfg(test)]
mod tests;

/// What the user has open: nothing, or one game mods editor.
#[derive(Debug, Default)]
pub struct GameModsSession {
    editor: Option<GameModsEditor>,
    list_revision: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedGameMods {
    /// Changes whenever the entry indexes may point at other entries than before.
    pub list_revision: u32,
    pub summaries: Vec<GameModSummary>,
    pub notices: Vec<String>,
    pub unsaved_changes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedGameMod {
    pub entry_index: usize,
    pub draft: GameModDraft,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyGameModOutcome {
    Applied(Box<AppliedGameMod>),
    Invalid(Box<GameModDraftErrors>),
    Refused(Failure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedGameMod {
    pub summary: GameModSummary,
    pub draft: GameModDraft,
    pub notices: Vec<String>,
    pub unsaved_changes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedGameMods {
    pub message: String,
    pub unsaved_changes: bool,
}

impl GameModsSession {
    pub fn new() -> GameModsSession {
        GameModsSession::default()
    }

    /// Reads the file again, but refuses while there are unsaved changes.
    ///
    /// A failure keeps what was opened before attempting a re-open.
    pub fn open<F: LoadGameMods>(&mut self, file: &F) -> Result<OpenedGameMods, Failure> {
        if let Some(editor) = &self.editor
            && editor.has_unsaved_changes()
        {
            tracing::info!("refused to reopen file because there are unsaved changes");

            return Err(messages::unsaved_changes_failure());
        }
        self.replace_editor(file)
    }

    /// Reads the file again and drops any unsaved changes.
    ///
    /// A failure keeps what was opened before, including unsaved changes.
    pub fn discard_changes_and_open<F: LoadGameMods>(
        &mut self,
        file: &F,
    ) -> Result<OpenedGameMods, Failure> {
        self.replace_editor(file)
    }

    /// # Panics
    ///
    /// Panics if no file was opened before selecting a game mod, or if `entry_index` is not in
    /// the list with that revision.
    pub fn select_game_mod(
        &self,
        list_revision: u32,
        entry_index: usize,
    ) -> Result<SelectedGameMod, Failure> {
        let editor = self
            .editor
            .as_ref()
            .expect("a game mod should only be selectable after the file was opened");

        if list_revision != self.list_revision {
            tracing::warn!(
                list_revision,
                current_list_revision = self.list_revision,
                "refused to select because the list changed since it was opened"
            );

            return Err(messages::list_changed_failure());
        }

        let draft = editor.draft(entry_index);

        tracing::debug!(
            index = entry_index,
            id = draft.id,
            "selected game mod entry"
        );

        Ok(SelectedGameMod { entry_index, draft })
    }

    /// Validates the draft and replaces the entry in memory, not writing to the file yet.
    ///
    /// # Panics
    ///
    /// Panics if no file was opened before applying, if `entry_index` is not in the list with
    /// that revision, or if the draft's id does not match that entry.
    pub fn apply_game_mod(
        &mut self,
        list_revision: u32,
        entry_index: usize,
        draft: &GameModDraft,
    ) -> ApplyGameModOutcome {
        let editor = self
            .editor
            .as_mut()
            .expect("a game mod should only be applied after the file was opened");

        if list_revision != self.list_revision {
            tracing::warn!(
                list_revision,
                current_list_revision = self.list_revision,
                "refused to apply because the list changed since it was opened"
            );

            return ApplyGameModOutcome::Refused(messages::list_changed_failure());
        }
        if let Err(problems) = editor.apply_game_mod(entry_index, draft) {
            tracing::debug!(
                entry_index,
                id = draft.id,
                problems = problems.len(),
                "the draft is invalid"
            );

            let errors = messages::game_mod_draft_errors(&problems);

            return ApplyGameModOutcome::Invalid(Box::new(errors));
        }
        ApplyGameModOutcome::Applied(Box::new(AppliedGameMod {
            summary: editor.summary(entry_index),
            draft: editor.draft(entry_index),
            notices: editor.notices(),
            unsaved_changes: editor.has_unsaved_changes(),
        }))
    }

    /// # Panics
    ///
    /// Panics if no file was opened before attempting to save the changes to disk.
    pub fn save<F: StoreGameMods>(&mut self, file: &F) -> Result<SavedGameMods, Failure> {
        let editor = self
            .editor
            .as_mut()
            .expect("the game mods should only be saved after the file was opened");

        editor.save(file)?;

        Ok(SavedGameMods {
            message: messages::saved_message(),
            unsaved_changes: editor.has_unsaved_changes(),
        })
    }

    fn replace_editor<F: LoadGameMods>(&mut self, file: &F) -> Result<OpenedGameMods, Failure> {
        let editor = GameModsEditor::open(file)?;

        self.list_revision += 1;

        let opened = OpenedGameMods {
            list_revision: self.list_revision,
            summaries: editor.summaries(),
            notices: editor.notices(),
            unsaved_changes: editor.has_unsaved_changes(),
        };

        self.editor = Some(editor);

        Ok(opened)
    }
}
