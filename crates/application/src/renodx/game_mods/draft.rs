// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

#[cfg(test)]
mod tests;

use super::labels::{
    component_from_label, component_label, graphics_api_from_label, graphics_api_label,
    mod_status_from_label, mod_status_label,
};
use crate::renodx::game_mods::EntryFieldProblem;
use domain::component::{Component, ComponentNeed, ComponentNeeds};
use domain::graphics_api::GraphicsApi;
use domain::id::ModId;
use domain::link::{DiscordUrl, DiscussionUrl, GameBananaUrl, NexusModsUrl};
use domain::renodx::{Addon32Url, Addon64Url, GameMod, GameModParts, ModLinks};
use domain::text::{GameName, Maintainer, Notes, TextProblem};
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

/// One ready sentence per field that was refused. `entry` is for rules about the whole game mod.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameModDraftErrors {
    pub name: Option<String>,
    pub maintainer: Option<String>,
    pub notes: Option<String>,
    pub snapshot_64: Option<String>,
    pub snapshot_32: Option<String>,
    pub nexus_mods: Option<String>,
    pub game_banana: Option<String>,
    pub discord: Option<String>,
    pub discussion: Option<String>,
    pub depends: Option<String>,
    pub recommends: Option<String>,
    pub entry: Option<String>,
}

struct ComponentNotesProblem {
    component: Component,
    problem: TextProblem,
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

    /// Reports every field with a problem. The rules about the whole game mod are checked last.
    pub(super) fn to_game_mod(&self) -> Result<GameMod, Vec<EntryFieldProblem>> {
        let mut problems = Vec::new();
        let id = ok_or_record_err(
            ModId::parse(&self.id).map_err(EntryFieldProblem::Id),
            &mut problems,
        );
        let name = ok_or_record_err(
            GameName::parse(&self.name).map_err(EntryFieldProblem::Name),
            &mut problems,
        );
        let maintainer = ok_or_record_err(
            Maintainer::parse(&self.maintainer).map_err(EntryFieldProblem::Maintainer),
            &mut problems,
        );
        let notes = ok_or_record_err(
            optional_value_from_text(&self.notes, Notes::parse).map_err(EntryFieldProblem::Notes),
            &mut problems,
        );
        let links = self.links(&mut problems);
        let depends = ok_or_record_err(depends_from_drafts(&self.depends), &mut problems);
        let recommends = ok_or_record_err(recommends_from_drafts(&self.recommends), &mut problems);
        let (
            Some(id),
            Some(name),
            Some(maintainer),
            Some(notes),
            Some(links),
            Some(depends),
            Some(recommends),
        ) = (id, name, maintainer, notes, links, depends, recommends)
        else {
            return Err(problems);
        };
        let parts = GameModParts {
            id,
            name,
            maintainer,
            status: mod_status_from_label(&self.status)
                .expect("a draft's status should be a status label"),
            required_graphics_api: graphics_api_from_label_or_empty(&self.required_graphics_api),
            notes,
            links,
            depends,
            recommends,
        };

        match GameMod::new(parts) {
            Ok(game_mod) => Ok(game_mod),
            Err(problem) => Err(vec![EntryFieldProblem::Entry(problem)]),
        }
    }

    fn links(&self, problems: &mut Vec<EntryFieldProblem>) -> Option<ModLinks> {
        let snapshot_64 = ok_or_record_err(
            optional_value_from_text(&self.snapshot_64, Addon64Url::parse)
                .map_err(EntryFieldProblem::Snapshot64),
            problems,
        );
        let snapshot_32 = ok_or_record_err(
            optional_value_from_text(&self.snapshot_32, Addon32Url::parse)
                .map_err(EntryFieldProblem::Snapshot32),
            problems,
        );
        let nexus_mods = ok_or_record_err(
            optional_value_from_text(&self.nexus_mods, NexusModsUrl::parse)
                .map_err(EntryFieldProblem::NexusMods),
            problems,
        );
        let game_banana = ok_or_record_err(
            optional_value_from_text(&self.game_banana, GameBananaUrl::parse)
                .map_err(EntryFieldProblem::GameBanana),
            problems,
        );
        let discord = ok_or_record_err(
            optional_value_from_text(&self.discord, DiscordUrl::parse)
                .map_err(EntryFieldProblem::Discord),
            problems,
        );
        let discussion = ok_or_record_err(
            optional_value_from_text(&self.discussion, DiscussionUrl::parse)
                .map_err(EntryFieldProblem::Discussion),
            problems,
        );

        Some(ModLinks {
            snapshot_64: snapshot_64?,
            snapshot_32: snapshot_32?,
            nexus_mods: nexus_mods?,
            game_banana: game_banana?,
            discord: discord?,
            discussion: discussion?,
        })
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

fn ok_or_record_err<T>(
    parsed: Result<T, EntryFieldProblem>,
    problems: &mut Vec<EntryFieldProblem>,
) -> Option<T> {
    match parsed {
        Ok(value) => Some(value),
        Err(problem) => {
            problems.push(problem);

            None
        }
    }
}

fn graphics_api_from_label_or_empty(text: &str) -> Option<GraphicsApi> {
    match text {
        "" => None,
        label => Some(
            graphics_api_from_label(label)
                .expect("a draft's graphics API should be empty or a graphics API label"),
        ),
    }
}

fn optional_value_from_text<T, P>(
    text: &str,
    parse: impl Fn(&str) -> Result<T, P>,
) -> Result<Option<T>, P> {
    match text {
        "" => Ok(None),
        text => parse(text).map(Some),
    }
}

fn depends_from_drafts(drafts: &[ComponentNeedDraft]) -> Result<ComponentNeeds, EntryFieldProblem> {
    let needs =
        needs_from_drafts(drafts).map_err(|notes_problem| EntryFieldProblem::DependsNotes {
            component: notes_problem.component,
            problem: notes_problem.problem,
        })?;
    ComponentNeeds::new(needs).map_err(EntryFieldProblem::Depends)
}

fn recommends_from_drafts(
    drafts: &[ComponentNeedDraft],
) -> Result<ComponentNeeds, EntryFieldProblem> {
    let needs =
        needs_from_drafts(drafts).map_err(|notes_problem| EntryFieldProblem::RecommendsNotes {
            component: notes_problem.component,
            problem: notes_problem.problem,
        })?;
    ComponentNeeds::new(needs).map_err(EntryFieldProblem::Recommends)
}

fn needs_from_drafts(
    drafts: &[ComponentNeedDraft],
) -> Result<Vec<ComponentNeed>, ComponentNotesProblem> {
    let mut needs = Vec::with_capacity(drafts.len());

    for draft in drafts {
        let component = component_from_label(&draft.component)
            .expect("a draft's component should be a component label");
        let notes = optional_value_from_text(&draft.notes, Notes::parse)
            .map_err(|problem| ComponentNotesProblem { component, problem })?;

        needs.push(ComponentNeed { component, notes });
    }

    Ok(needs)
}
