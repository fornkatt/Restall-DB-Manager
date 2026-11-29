// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::FileStamp;
use crate::renodx::game_mods::{LoadGameModsError, LoadedGameMods};
use domain::component::ComponentNeeds;
use domain::id::ModId;
use domain::link::NexusModsUrl;
use domain::renodx::{GameMod, GameModParts, ModLinks, ModStatus};
use domain::text::{GameName, Maintainer};
use std::cell::RefCell;
use std::path::PathBuf;

mod open {
    use super::*;

    #[test]
    fn readable_file_returns_what_the_editor_opened() {
        let file = FakeGameModsFile::containing(vec![
            game_mod("control", "Control"),
            game_mod("control-ultimate-edition", "Control"),
        ]);
        let editor = GameModsEditor::open(&file).unwrap();
        let mut session = GameModsSession::new();

        assert_eq!(
            session.open(&file),
            Ok(OpenedGameMods {
                summaries: editor.summaries(),
                notices: editor.notices(),
            })
        );
    }

    #[test]
    fn failed_reopen_keeps_the_entries_opened_before() {
        let file = FakeGameModsFile::containing(vec![
            game_mod("alan-wake", "Alan Wake"),
            game_mod("control", "Control"),
        ]);
        let mut session = GameModsSession::new();

        session.open(&file).unwrap();
        file.go_missing();

        let reopened = session.open(&file);
        let selected = session.select_game_mod(1).unwrap();

        assert!(reopened.is_err(), "{reopened:?}");
        assert_eq!(selected.draft.name, "Control");
    }
}

mod select_game_mod {
    use super::*;

    #[test]
    fn each_summary_entry_index_returns_the_entry_with_that_name() {
        let file = FakeGameModsFile::containing(vec![
            game_mod("control", "Control"),
            game_mod("alan-wake", "Alan Wake"),
            game_mod("baldurs-gate-3", "Baldur's Gate 3"),
        ]);
        let mut session = GameModsSession::new();
        let opened = session.open(&file).unwrap();

        for summary in opened.summaries {
            let selected = session.select_game_mod(summary.entry_index).unwrap();

            assert_eq!(
                (selected.entry_index, selected.draft.name),
                (summary.entry_index, summary.name)
            );
        }
    }

    #[test]
    fn entry_index_after_the_last_entry_is_refused() {
        let file = FakeGameModsFile::containing(vec![game_mod("control", "Control")]);
        let mut session = GameModsSession::new();

        session.open(&file).unwrap();

        let refused = session.select_game_mod(1);

        assert!(refused.is_err(), "{refused:?}");
    }
}

struct FakeGameModsFile {
    entries: RefCell<Option<Vec<GameMod>>>,
}

impl FakeGameModsFile {
    fn containing(entries: Vec<GameMod>) -> FakeGameModsFile {
        FakeGameModsFile {
            entries: RefCell::new(Some(entries)),
        }
    }

    fn go_missing(&self) {
        *self.entries.borrow_mut() = None;
    }
}

impl LoadGameMods for FakeGameModsFile {
    fn load(&self) -> Result<LoadedGameMods, LoadGameModsError> {
        match &*self.entries.borrow() {
            Some(entries) => Ok(LoadedGameMods {
                entries: entries.clone(),
                stamp: FileStamp::from_content(Vec::new()),
            }),
            None => Err(LoadGameModsError::FileNotFound {
                path: PathBuf::from("game-mods.json"),
            }),
        }
    }
}

fn game_mod(id: &str, name: &str) -> GameMod {
    GameMod::new(GameModParts {
        id: ModId::parse(id).unwrap(),
        name: GameName::parse(name).unwrap(),
        maintainer: Maintainer::parse("John Rust").unwrap(),
        status: ModStatus::Working,
        required_graphics_api: None,
        notes: None,
        links: ModLinks {
            snapshot_64: None,
            snapshot_32: None,
            nexus_mods: Some(
                NexusModsUrl::parse("https://www.nexusmods.com/control/mods/1").unwrap(),
            ),
            game_banana: None,
            discord: None,
            discussion: None,
        },
        depends: ComponentNeeds::default(),
        recommends: ComponentNeeds::default(),
    })
    .unwrap()
}
