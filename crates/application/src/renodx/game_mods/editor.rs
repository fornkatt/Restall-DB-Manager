// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

#[cfg(test)]
mod tests;

use super::{
    EntryFieldProblem, GameModSummary, LoadGameMods, LoadedGameMods, StoreGameMods, messages,
};
use crate::renodx::game_mods::draft::GameModDraft;
use crate::{Failure, FileStamp};
use domain::id::ModId;
use domain::renodx::{GameMod, GameMods, GameModsProblem};
use domain::text::GameName;
use std::collections::BTreeMap;
use std::error::Error;

/// A game mods file held in memory after a successful open.
#[derive(Debug)]
pub(super) struct GameModsEditor {
    game_mods: GameMods,
    stamp: FileStamp,
    unsaved_changes: bool,
}

impl GameModsEditor {
    pub(super) fn open<F: LoadGameMods>(file: &F) -> Result<GameModsEditor, Failure> {
        let LoadedGameMods { entries, stamp } = match file.load() {
            Ok(loaded) => loaded,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    source = ?error.source(),
                    "opening the game mods file failed"
                );
                return Err(messages::load_failure(&error));
            }
        };
        let (game_mods, duplicate_ids) = game_mods_from_entries(entries);

        if !duplicate_ids.is_empty() {
            tracing::warn!(
                duplicate_id_count = duplicate_ids.len(),
                "refused a game mods file with duplicate ids"
            );
            return Err(messages::duplicate_ids_failure(&duplicate_ids));
        }
        tracing::info!(entries = game_mods.len(), "opened the game mods file");

        Ok(GameModsEditor {
            game_mods,
            stamp,
            unsaved_changes: false,
        })
    }

    pub(super) fn save<F: StoreGameMods>(&mut self, file: &F) -> Result<(), Failure> {
        match file.store(&self.game_mods, &self.stamp) {
            Ok(stamp) => {
                self.stamp = stamp;
                self.unsaved_changes = false;

                tracing::info!(entries = self.game_mods.len(), "saved the game mods file");

                Ok(())
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    source = ?error.source(),
                    "saving the game mods file failed"
                );
                Err(messages::store_failure(&error))
            }
        }
    }

    /// Replaces the entry only when the draft differs from it.
    pub(super) fn apply_game_mod(
        &mut self,
        entry_index: usize,
        draft: &GameModDraft,
    ) -> Result<(), Vec<EntryFieldProblem>> {
        let current = self.entry(entry_index);

        // Temporary id check
        assert_eq!(
            draft.id,
            current.id().as_str(),
            "the draft's id should match the selected entry"
        );

        let game_mod = draft.to_game_mod()?;

        if &game_mod == current {
            tracing::debug!(id = %current.id(), "the draft matches the entry");
        } else {
            let id = current.id().clone();

            self.game_mods
                .replace(&id, game_mod)
                .expect("an entry that keeps its id should always be replaceable");
            self.unsaved_changes = true;

            tracing::debug!(id = %id, "replaced entry");
        }

        Ok(())
    }

    pub(super) fn has_unsaved_changes(&self) -> bool {
        self.unsaved_changes
    }

    pub(super) fn summaries(&self) -> Vec<GameModSummary> {
        let mut summaries = Vec::with_capacity(self.game_mods.len());

        for (entry_index, game_mod) in self.game_mods.iter().enumerate() {
            summaries.push(GameModSummary::from_game_mod(entry_index, game_mod));
        }
        summaries
    }

    pub(super) fn summary(&self, entry_index: usize) -> GameModSummary {
        GameModSummary::from_game_mod(entry_index, self.entry(entry_index))
    }

    pub(super) fn draft(&self, entry_index: usize) -> GameModDraft {
        GameModDraft::from_game_mod(self.entry(entry_index))
    }

    pub(super) fn notices(&self) -> Vec<String> {
        let mut notices = Vec::new();

        for duplicate_name in self.game_mods.duplicate_names() {
            notices.push(messages::duplicate_name_notice(&duplicate_name));
        }
        for drift in self.game_mods.addon_drift() {
            notices.push(messages::addon_drift_notice(&drift));
        }
        notices
    }

    fn entry(&self, entry_index: usize) -> &GameMod {
        self.game_mods
            .iter()
            .nth(entry_index)
            .expect("an entry index should come from the list it is used on")
    }
}

pub(super) struct DuplicateId {
    pub(super) id: ModId,
    pub(super) entries: Vec<DuplicateEntry>,
}

pub(super) struct DuplicateEntry {
    pub(super) position: usize,
    pub(super) name: GameName,
}

fn game_mods_from_entries(entries: Vec<GameMod>) -> (GameMods, Vec<DuplicateId>) {
    let mut game_mods = GameMods::new();
    let mut first_positions: BTreeMap<ModId, usize> = BTreeMap::new();
    let mut rejected: BTreeMap<ModId, Vec<DuplicateEntry>> = BTreeMap::new();

    for (index, game_mod) in entries.into_iter().enumerate() {
        let position = index + 1;
        let id = game_mod.id().clone();
        let name = game_mod.name().clone();

        match game_mods.add(game_mod) {
            Ok(()) => {
                first_positions.insert(id, position);
            }
            Err(GameModsProblem::DuplicateId) => {
                rejected
                    .entry(id)
                    .or_default()
                    .push(DuplicateEntry { position, name });
            }
            Err(GameModsProblem::UnknownId) => {
                unreachable!("GameMods::add never reports an unknown id")
            }
        }
    }

    let mut duplicate_ids = Vec::new();

    for (id, later_entries) in rejected {
        duplicate_ids.push(duplicate_id(
            &game_mods,
            &first_positions,
            id,
            later_entries,
        ));
    }
    (game_mods, duplicate_ids)
}

fn duplicate_id(
    game_mods: &GameMods,
    first_positions: &BTreeMap<ModId, usize>,
    id: ModId,
    later_entries: Vec<DuplicateEntry>,
) -> DuplicateId {
    let first = game_mods
        .get(&id)
        .expect("a rejected id belongs to an entry that was added before it");
    let mut entries = vec![DuplicateEntry {
        position: first_positions[&id],
        name: first.name().clone(),
    }];

    entries.extend(later_entries);

    DuplicateId { id, entries }
}
