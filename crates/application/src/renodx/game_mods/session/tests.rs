// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::FileStamp;
use crate::renodx::game_mods::{LoadGameModsError, LoadedGameMods, StoreGameModsError};
use domain::component::ComponentNeeds;
use domain::id::ModId;
use domain::link::NexusModsUrl;
use domain::renodx::{GameMod, GameModParts, GameMods, ModLinks, ModStatus};
use domain::text::{GameName, Maintainer};
use std::cell::{Cell, RefCell};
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
                list_revision: 1,
                summaries: editor.summaries(),
                notices: editor.notices(),
                unsaved_changes: false,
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
        let opened = session.open(&file).unwrap();

        file.go_missing();

        let reopened = session.open(&file);
        let selected = session.select_game_mod(opened.list_revision, 1).unwrap();

        assert!(reopened.is_err(), "{reopened:?}");
        assert_eq!(selected.draft.name, "Control");
    }

    #[test]
    fn reopen_with_unsaved_changes_is_refused_and_the_changes_are_kept() {
        let file = FakeGameModsFile::containing(vec![game_mod("control", "Control")]);
        let mut session = GameModsSession::new();
        let opened = session.open(&file).unwrap();

        apply_name(&mut session, opened.list_revision, 0, "Control RESONANT");

        let reopened = session.open(&file);
        let selected = session.select_game_mod(opened.list_revision, 0).unwrap();

        assert!(reopened.is_err(), "{reopened:?}");
        assert_eq!(selected.draft.name, "Control RESONANT");
    }
}

mod discard_changes_and_open {
    use super::*;

    #[test]
    fn unsaved_changes_are_replaced_by_the_file() {
        let file = FakeGameModsFile::containing(vec![game_mod("control", "Control")]);
        let mut session = GameModsSession::new();
        let opened = session.open(&file).unwrap();

        apply_name(&mut session, opened.list_revision, 0, "Control RESONANT");

        let reopened = session.discard_changes_and_open(&file).unwrap();

        assert_eq!(
            (
                reopened.summaries[0].name.as_str(),
                reopened.unsaved_changes
            ),
            ("Control", false)
        );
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
            let selected = session
                .select_game_mod(opened.list_revision, summary.entry_index)
                .unwrap();

            assert_eq!(
                (selected.entry_index, selected.draft.name),
                (summary.entry_index, summary.name)
            );
        }
    }

    #[test]
    fn entry_index_from_an_older_list_is_refused() {
        let file = FakeGameModsFile::containing(vec![game_mod("control", "Control")]);
        let mut session = GameModsSession::new();
        let first = session.open(&file).unwrap();

        session.open(&file).unwrap();

        let refused = session.select_game_mod(first.list_revision, 0);

        assert!(refused.is_err(), "{refused:?}");
    }
}

mod apply_game_mod {
    use super::*;

    #[test]
    fn valid_draft_replaces_the_entry_and_reports_unsaved_changes() {
        let file = FakeGameModsFile::containing(vec![
            game_mod("alan-wake", "Alan Wake"),
            game_mod("control", "Control"),
        ]);
        let mut session = GameModsSession::new();
        let opened = session.open(&file).unwrap();
        let outcome = apply_name(&mut session, opened.list_revision, 1, "Control RESONANT");
        let selected = session.select_game_mod(opened.list_revision, 1).unwrap();

        let ApplyGameModOutcome::Applied(applied) = outcome else {
            panic!("{outcome:?}");
        };

        assert_eq!(
            (
                applied.summary,
                applied.draft.name.as_str(),
                applied.unsaved_changes,
                selected.draft.name.as_str(),
            ),
            (
                GameModSummary {
                    entry_index: 1,
                    name: "Control RESONANT".to_string(),
                },
                "Control RESONANT",
                true,
                "Control RESONANT",
            )
        );
    }

    #[test]
    fn invalid_draft_returns_an_error_for_each_field_and_keeps_the_entry() {
        let file = FakeGameModsFile::containing(vec![game_mod("control", "Control")]);
        let mut session = GameModsSession::new();
        let opened = session.open(&file).unwrap();
        let mut draft = session
            .select_game_mod(opened.list_revision, 0)
            .unwrap()
            .draft;

        draft.name = " ".to_string();
        draft.nexus_mods = "http://www.nexusmods.com/control/mods/1".to_string();

        let outcome = session.apply_game_mod(opened.list_revision, 0, &draft);
        let kept = session.select_game_mod(opened.list_revision, 0).unwrap();

        let ApplyGameModOutcome::Invalid(errors) = outcome else {
            panic!("{outcome:?}");
        };

        assert_eq!(
            *errors,
            GameModDraftErrors {
                name: Some("The name is empty or only whitespace.".to_string()),
                nexus_mods: Some("The Nexus Mods link is not HTTPS.".to_string()),
                ..GameModDraftErrors::default()
            }
        );
        assert_eq!(kept.draft.name, "Control");
    }

    #[test]
    fn draft_from_an_older_list_is_refused_and_the_entry_is_kept() {
        let file = FakeGameModsFile::containing(vec![game_mod("control", "Control")]);
        let mut session = GameModsSession::new();
        let first = session.open(&file).unwrap();
        let mut draft = session
            .select_game_mod(first.list_revision, 0)
            .unwrap()
            .draft;

        draft.name = "Control RESONANT".to_string();

        let second = session.open(&file).unwrap();
        let outcome = session.apply_game_mod(first.list_revision, 0, &draft);
        let kept = session.select_game_mod(second.list_revision, 0).unwrap();

        assert!(
            matches!(outcome, ApplyGameModOutcome::Refused(_)),
            "{outcome:?}"
        );
        assert_eq!(kept.draft.name, "Control");
    }
}

mod save {
    use super::*;

    #[test]
    fn applied_changes_are_stored_and_a_reopen_is_allowed_again() {
        let file = FakeGameModsFile::containing(vec![game_mod("control", "Control")]);
        let mut session = GameModsSession::new();
        let opened = session.open(&file).unwrap();

        apply_name(&mut session, opened.list_revision, 0, "Control RESONANT");

        let saved = session.save(&file);
        let reopened = session.open(&file).unwrap();

        assert!(saved.is_ok(), "{saved:?}");
        assert_eq!(reopened.summaries[0].name, "Control RESONANT");
    }

    #[test]
    fn failed_save_keeps_the_unsaved_changes() {
        let file = FakeGameModsFile::containing(vec![game_mod("control", "Control")]);
        let mut session = GameModsSession::new();
        let opened = session.open(&file).unwrap();

        apply_name(&mut session, opened.list_revision, 0, "Control RESONANT");
        file.refuse_to_store();

        let saved = session.save(&file);
        let reopened = session.open(&file);
        let selected = session.select_game_mod(opened.list_revision, 0).unwrap();

        assert!(saved.is_err(), "{saved:?}");
        assert!(reopened.is_err(), "{reopened:?}");
        assert_eq!(selected.draft.name, "Control RESONANT");
    }
}

struct FakeGameModsFile {
    entries: RefCell<Option<Vec<GameMod>>>,
    store_refused: Cell<bool>,
}

impl FakeGameModsFile {
    fn containing(entries: Vec<GameMod>) -> FakeGameModsFile {
        FakeGameModsFile {
            entries: RefCell::new(Some(entries)),
            store_refused: Cell::new(false),
        }
    }

    fn go_missing(&self) {
        *self.entries.borrow_mut() = None;
    }

    fn refuse_to_store(&self) {
        self.store_refused.set(true);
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

impl StoreGameMods for FakeGameModsFile {
    fn store(
        &self,
        game_mods: &GameMods,
        _expected: &FileStamp,
    ) -> Result<FileStamp, StoreGameModsError> {
        if self.store_refused.get() {
            return Err(StoreGameModsError::ChangedOnDisk {
                path: PathBuf::from("game-mods.json"),
            });
        }

        let mut entries = Vec::new();

        for game_mod in game_mods {
            entries.push(game_mod.clone());
        }
        *self.entries.borrow_mut() = Some(entries);

        Ok(FileStamp::from_content(Vec::new()))
    }
}

fn apply_name(
    session: &mut GameModsSession,
    list_revision: u32,
    entry_index: usize,
    name: &str,
) -> ApplyGameModOutcome {
    let mut draft = session
        .select_game_mod(list_revision, entry_index)
        .unwrap()
        .draft;

    draft.name = name.to_string();

    session.apply_game_mod(list_revision, entry_index, &draft)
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
