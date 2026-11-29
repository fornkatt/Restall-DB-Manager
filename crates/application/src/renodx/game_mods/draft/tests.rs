// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use domain::component::{Component, ComponentNeed};
use domain::id::ModId;
use domain::link::{DiscordUrl, DiscussionUrl, GameBananaUrl, NexusModsUrl};
use domain::renodx::{Addon32Url, Addon64Url, GameModParts, ModLinks, ModStatus};
use domain::text::{GameName, Maintainer, Notes};

mod from_game_mod {
    use super::*;

    #[test]
    fn every_field_is_carried_over() {
        let game_mod = GameMod::new(GameModParts {
            id: ModId::parse("half-life-2").unwrap(),
            name: GameName::parse("Half-Life 2").unwrap(),
            maintainer: Maintainer::parse("John Rust").unwrap(),
            status: ModStatus::WorkInProgress,
            required_graphics_api: Some(GraphicsApi::D3d9),
            notes: Some(Notes::parse("Needs the proxy.").unwrap()),
            links: ModLinks {
                snapshot_64: Some(Addon64Url::parse(SNAPSHOT_64).unwrap()),
                snapshot_32: Some(Addon32Url::parse(SNAPSHOT_32).unwrap()),
                nexus_mods: Some(NexusModsUrl::parse(NEXUS_MODS).unwrap()),
                game_banana: Some(GameBananaUrl::parse(GAME_BANANA).unwrap()),
                discord: Some(DiscordUrl::parse(DISCORD).unwrap()),
                discussion: Some(DiscussionUrl::parse(DISCUSSION).unwrap()),
            },
            depends: ComponentNeeds::new(vec![ComponentNeed {
                component: Component::DxvkSource1ReShadeProxy,
                notes: Some(Notes::parse("Copy it next to the game.").unwrap()),
            }])
            .unwrap(),
            recommends: ComponentNeeds::new(vec![ComponentNeed {
                component: Component::ReFramework,
                notes: None,
            }])
            .unwrap(),
        })
        .unwrap();

        assert_eq!(
            GameModDraft::from_game_mod(&game_mod),
            GameModDraft {
                id: "half-life-2".to_string(),
                name: "Half-Life 2".to_string(),
                maintainer: "John Rust".to_string(),
                status: mod_status_label(ModStatus::WorkInProgress).to_string(),
                required_graphics_api: graphics_api_label(GraphicsApi::D3d9).to_string(),
                notes: "Needs the proxy.".to_string(),
                snapshot_64: SNAPSHOT_64.to_string(),
                snapshot_32: SNAPSHOT_32.to_string(),
                nexus_mods: NEXUS_MODS.to_string(),
                game_banana: GAME_BANANA.to_string(),
                discord: DISCORD.to_string(),
                discussion: DISCUSSION.to_string(),
                depends: vec![ComponentNeedDraft {
                    component: component_label(Component::DxvkSource1ReShadeProxy).to_string(),
                    notes: "Copy it next to the game.".to_string(),
                }],
                recommends: vec![ComponentNeedDraft {
                    component: component_label(Component::ReFramework).to_string(),
                    notes: String::new(),
                }],
            }
        );
    }

    #[test]
    fn absent_values_are_empty() {
        let game_mod = GameMod::new(GameModParts {
            id: ModId::parse("control").unwrap(),
            name: GameName::parse("Control").unwrap(),
            maintainer: Maintainer::parse("John Rust").unwrap(),
            status: ModStatus::Working,
            required_graphics_api: None,
            notes: None,
            links: ModLinks {
                snapshot_64: None,
                snapshot_32: None,
                nexus_mods: Some(NexusModsUrl::parse(NEXUS_MODS).unwrap()),
                game_banana: None,
                discord: None,
                discussion: None,
            },
            depends: ComponentNeeds::default(),
            recommends: ComponentNeeds::default(),
        })
        .unwrap();
        let draft = GameModDraft::from_game_mod(&game_mod);

        assert_eq!(
            (
                draft.required_graphics_api,
                draft.notes,
                draft.snapshot_64,
                draft.discussion,
                draft.depends,
            ),
            (
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            )
        );
    }
}

const SNAPSHOT_64: &str = "https://clshortfuse.github.io/renodx/renodx-hl2.addon64";
const SNAPSHOT_32: &str = "https://clshortfuse.github.io/renodx/renodx-hl2.addon32";
const NEXUS_MODS: &str = "https://www.nexusmods.com/halflife2/mods/1";
const GAME_BANANA: &str = "https://gamebanana.com/mods/1";
const DISCORD: &str = "https://discord.com/channels/1/2";
const DISCUSSION: &str = "https://github.com/clshortfuse/renodx/discussions/1";
