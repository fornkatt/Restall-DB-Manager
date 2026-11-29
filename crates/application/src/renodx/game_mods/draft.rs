// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

#[cfg(test)]
mod tests;

use super::labels::{component_label, graphics_api_label, mod_status_label};
use domain::component::ComponentNeeds;
use domain::graphics_api::GraphicsApi;
use domain::renodx::GameMod;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameModDraft {
    pub id: String,
    pub name: String,
    pub maintainer: String,
    pub status: String,
    pub required_graphics_api: String,
    pub notes: String,
    pub snapshot_64: String,
    pub snapshot_32: String,
    pub nexus_mods: String,
    pub game_banana: String,
    pub discord: String,
    pub discussion: String,
    pub depends: Vec<ComponentNeedDraft>,
    pub recommends: Vec<ComponentNeedDraft>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentNeedDraft {
    pub component: String,
    pub notes: String,
}

impl GameModDraft {
    pub(super) fn from_game_mod(game_mod: &GameMod) -> GameModDraft {
        let links = game_mod.links();

        GameModDraft {
            id: game_mod.id().as_str().to_string(),
            name: game_mod.name().as_str().to_string(),
            maintainer: game_mod.maintainer().as_str().to_string(),
            status: mod_status_label(game_mod.status()).to_string(),
            required_graphics_api: graphics_api_label_or_empty(game_mod.required_graphics_api()),
            notes: text_or_empty(game_mod.notes()),
            snapshot_64: text_or_empty(links.snapshot_64.as_ref()),
            snapshot_32: text_or_empty(links.snapshot_32.as_ref()),
            nexus_mods: text_or_empty(links.nexus_mods.as_ref()),
            game_banana: text_or_empty(links.game_banana.as_ref()),
            discord: text_or_empty(links.discord.as_ref()),
            discussion: text_or_empty(links.discussion.as_ref()),
            depends: component_need_drafts(game_mod.depends()),
            recommends: component_need_drafts(game_mod.recommends()),
        }
    }
}

fn component_need_drafts(needs: &ComponentNeeds) -> Vec<ComponentNeedDraft> {
    let mut drafts = Vec::new();

    for need in needs {
        drafts.push(ComponentNeedDraft {
            component: component_label(need.component).to_string(),
            notes: text_or_empty(need.notes.as_ref()),
        });
    }
    drafts
}

fn graphics_api_label_or_empty(graphics_api: Option<GraphicsApi>) -> String {
    match graphics_api {
        Some(graphics_api) => graphics_api_label(graphics_api).to_string(),
        None => String::new(),
    }
}

fn text_or_empty<T: fmt::Display>(value: Option<&T>) -> String {
    match value {
        Some(value) => value.to_string(),
        None => String::new(),
    }
}
