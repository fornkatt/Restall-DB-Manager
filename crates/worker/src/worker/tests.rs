// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use application::FileStamp;
use application::renodx::game_mods::{
    ApplyGameModOutcome, LoadGameModsError, LoadedGameMods, StoreGameModsError,
};
use domain::component::ComponentNeeds;
use domain::id::ModId;
use domain::link::NexusModsUrl;
use domain::renodx::{GameMod, GameModParts, GameMods, ModLinks, ModStatus};
use domain::text::{GameName, Maintainer};
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

mod open_game_mods {
    use super::*;

    #[test]
    fn readable_file_delivers_what_the_editor_opened() {
        let entries = vec![
            game_mod("control", "Control"),
            game_mod("control-ultimate-edition", "Control"),
        ];
        let opened = GameModsSession::new().open(&FakeGameModsFile::containing(entries.clone()));
        let (sink, delivered) = channel_sink();
        let worker = Worker::start(FakeGameModsFile::containing(entries), sink).unwrap();

        worker.requests.open_game_mods().unwrap();

        assert!(opened.is_ok(), "{opened:?}");
        assert_eq!(
            delivered.recv_timeout(LONG_ENOUGH),
            Ok(WorkResult::OpenGameMods(opened))
        );
    }

    #[test]
    fn missing_file_delivers_the_failure_of_the_editor() {
        let failure = GameModsSession::new()
            .open(&FakeGameModsFile::missing())
            .unwrap_err();
        let (sink, delivered) = channel_sink();
        let worker = Worker::start(FakeGameModsFile::missing(), sink).unwrap();

        worker.requests.open_game_mods().unwrap();

        assert_eq!(
            delivered.recv_timeout(LONG_ENOUGH),
            Ok(WorkResult::OpenGameMods(Err(failure)))
        );
    }

    #[test]
    fn request_after_a_worker_panic_is_refused() {
        let (sink, delivered) = channel_sink();
        let Worker { requests, thread } =
            Worker::start(FakeGameModsFile::panicking(), sink).unwrap();

        requests.open_game_mods().unwrap();

        let nothing_delivered = delivered.recv_timeout(LONG_ENOUGH);
        let panicked = thread.finish();
        let refused = requests.open_game_mods();

        assert_eq!(nothing_delivered, Err(RecvTimeoutError::Disconnected));
        assert!(panicked.is_err(), "{panicked:?}");
        assert!(refused.is_err(), "{refused:?}");
    }
}

mod select_game_mod {
    use super::*;

    #[test]
    fn delivers_what_the_session_selected() {
        let entries = vec![
            game_mod("alan-wake", "Alan Wake"),
            game_mod("control", "Control"),
        ];
        let mut session = GameModsSession::new();
        let (sink, delivered) = channel_sink();
        let worker = Worker::start(FakeGameModsFile::containing(entries.clone()), sink).unwrap();

        session
            .open(&FakeGameModsFile::containing(entries))
            .unwrap();

        worker.requests.open_game_mods().unwrap();
        worker.requests.select_game_mod(1, 1).unwrap();

        let opened = delivered.recv_timeout(LONG_ENOUGH);
        let selected = session.select_game_mod(1, 1).map(Box::new);

        assert!(opened.is_ok(), "{opened:?}");
        assert!(selected.is_ok(), "{selected:?}");
        assert_eq!(
            delivered.recv_timeout(LONG_ENOUGH),
            Ok(WorkResult::SelectGameMod(selected))
        );
    }
}

mod apply_game_mod {
    use super::*;

    #[test]
    fn delivers_what_the_session_applied() {
        let entries = vec![
            game_mod("alan-wake", "Alan Wake"),
            game_mod("control", "Control"),
        ];
        let mut session = GameModsSession::new();
        let (sink, delivered) = channel_sink();
        let worker = Worker::start(FakeGameModsFile::containing(entries.clone()), sink).unwrap();

        session
            .open(&FakeGameModsFile::containing(entries))
            .unwrap();

        let mut draft = session.select_game_mod(1, 1).unwrap().draft;

        draft.name = "Control RESONANT".to_string();
        worker.requests.open_game_mods().unwrap();
        worker.requests.apply_game_mod(1, 1, draft.clone()).unwrap();

        let opened = delivered.recv_timeout(LONG_ENOUGH);
        let applied = session.apply_game_mod(1, 1, &draft);

        assert!(opened.is_ok(), "{opened:?}");
        assert!(
            matches!(applied, ApplyGameModOutcome::Applied(_)),
            "{applied:?}"
        );
        assert_eq!(
            delivered.recv_timeout(LONG_ENOUGH),
            Ok(WorkResult::ApplyGameMod(applied))
        );
    }
}

mod save_game_mods {
    use super::*;

    #[test]
    fn delivers_what_the_session_saved() {
        let mut session = GameModsSession::new();
        let (sink, delivered) = channel_sink();
        let worker = Worker::start(FakeGameModsFile::containing(Vec::new()), sink).unwrap();

        session
            .open(&FakeGameModsFile::containing(Vec::new()))
            .unwrap();

        worker.requests.open_game_mods().unwrap();
        worker.requests.save_game_mods().unwrap();

        let opened = delivered.recv_timeout(LONG_ENOUGH);
        let saved = session.save(&FakeGameModsFile::containing(Vec::new()));

        assert!(opened.is_ok(), "{opened:?}");
        assert!(saved.is_ok(), "{saved:?}");
        assert_eq!(
            delivered.recv_timeout(LONG_ENOUGH),
            Ok(WorkResult::SaveGameMods(saved))
        );
    }
}

mod finish {
    use super::*;

    #[test]
    fn queued_request_is_answered_first() {
        let (sink, delivered) = channel_sink();
        let Worker { requests, thread } =
            Worker::start(FakeGameModsFile::containing(Vec::new()), sink).unwrap();

        requests.open_game_mods().unwrap();

        let finished = finished_in_time(thread);
        let answer = delivered.try_recv();

        assert_eq!(finished, Ok(true));
        assert!(answer.is_ok(), "{answer:?}");
    }

    #[test]
    fn returns_while_a_request_handle_is_still_alive() {
        let (sink, _delivered) = channel_sink();
        let Worker { requests, thread } =
            Worker::start(FakeGameModsFile::containing(Vec::new()), sink).unwrap();
        let finished = finished_in_time(thread);

        assert_eq!(finished, Ok(true));
        drop(requests);
    }
}

const LONG_ENOUGH: Duration = Duration::from_secs(10);

enum FakeLoad {
    Entries(Vec<GameMod>),
    Missing,
    Panic,
}

struct FakeGameModsFile {
    load: FakeLoad,
}

struct ChannelSink {
    results: Sender<WorkResult>,
}

impl FakeGameModsFile {
    fn containing(entries: Vec<GameMod>) -> FakeGameModsFile {
        FakeGameModsFile {
            load: FakeLoad::Entries(entries),
        }
    }
    fn missing() -> FakeGameModsFile {
        FakeGameModsFile {
            load: FakeLoad::Missing,
        }
    }
    fn panicking() -> FakeGameModsFile {
        FakeGameModsFile {
            load: FakeLoad::Panic,
        }
    }
}

impl LoadGameMods for FakeGameModsFile {
    fn load(&self) -> Result<LoadedGameMods, LoadGameModsError> {
        match &self.load {
            FakeLoad::Entries(entries) => Ok(LoadedGameMods {
                entries: entries.clone(),
                stamp: FileStamp::from_content(Vec::new()),
            }),
            FakeLoad::Missing => Err(LoadGameModsError::FileNotFound {
                path: PathBuf::from("game-mods.json"),
            }),
            FakeLoad::Panic => panic!("a bug on the worker thread"),
        }
    }
}

impl StoreGameMods for FakeGameModsFile {
    fn store(
        &self,
        _game_mods: &GameMods,
        _expected: &FileStamp,
    ) -> Result<FileStamp, StoreGameModsError> {
        Ok(FileStamp::from_content(Vec::new()))
    }
}

impl ResultSink for ChannelSink {
    fn deliver(&self, result: WorkResult) {
        self.results
            .send(result)
            .expect("the test should still be listening");
    }
}

fn finished_in_time(thread: WorkerThread) -> Result<bool, RecvTimeoutError> {
    let (outcomes, finished) = mpsc::channel();

    thread::spawn(move || {
        outcomes
            .send(thread.finish().is_ok())
            .expect("the test should still be listening");
    });

    finished.recv_timeout(LONG_ENOUGH)
}

fn channel_sink() -> (ChannelSink, Receiver<WorkResult>) {
    let (results, delivered) = mpsc::channel();

    (ChannelSink { results }, delivered)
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
