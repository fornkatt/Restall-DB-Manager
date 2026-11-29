// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use domain::renodx::GameMod;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameModSummary {
    pub entry_index: usize,
    pub name: String,
}

impl GameModSummary {
    pub(super) fn from_game_mod(entry_index: usize, game_mod: &GameMod) -> GameModSummary {
        GameModSummary {
            entry_index,
            name: game_mod.name().as_str().to_string(),
        }
    }
}
