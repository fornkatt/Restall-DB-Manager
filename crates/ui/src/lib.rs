// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use application::Failure;
use application::renodx::game_mods::{
    ComponentNeedDraft, GameModDraft, GameModSummary, OpenedGameMods, SelectedGameMod,
};
use generated::{ComponentNeedFields, GameModFields, GameModRow, MainWindow};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::fmt;
use std::rc::Rc;
use worker::{ResultSink, WorkRequests, WorkResult};

#[allow(
    trivial_numeric_casts,
    missing_debug_implementations,
    clippy::semicolon_outside_block,
    clippy::clone_on_ref_ptr,
    reason = "Slint-generated code"
)]
mod generated {
    slint::include_modules!();
}

pub struct UserInterface {
    main_window: MainWindow,
}

pub struct UserInterfaceSink {
    main_window: slint::Weak<MainWindow>,
}

impl UserInterface {
    pub fn new() -> Result<UserInterface, slint::PlatformError> {
        let main_window = MainWindow::new()?;

        Ok(UserInterface { main_window })
    }

    pub fn result_sink(&self) -> UserInterfaceSink {
        UserInterfaceSink {
            main_window: self.main_window.as_weak(),
        }
    }

    pub fn run(self, requests: WorkRequests) -> Result<(), slint::PlatformError> {
        let requests = Rc::new(requests);

        request_game_mods(&self.main_window, &requests);

        let main_window = self.main_window.as_weak();
        let reload_requests = Rc::clone(&requests);

        self.main_window.on_reload_requested(move || {
            if let Some(main_window) = main_window.upgrade() {
                request_game_mods(&main_window, &reload_requests);
            }
        });

        let main_window = self.main_window.as_weak();

        self.main_window
            .on_game_mod_selection_requested(move |entry_index| {
                if let Some(main_window) = main_window.upgrade() {
                    request_game_mod_selection(&main_window, &requests, entry_index);
                }
            });

        let main_window = self.main_window.as_weak();

        self.main_window.on_failure_dismissed(move || {
            if let Some(main_window) = main_window.upgrade() {
                clear_failure(&main_window);
            }
        });

        self.main_window.run()
    }
}

impl fmt::Debug for UserInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserInterface").finish_non_exhaustive()
    }
}

impl ResultSink for UserInterfaceSink {
    fn deliver(&self, result: WorkResult) {
        let delivery = self
            .main_window
            .upgrade_in_event_loop(move |main_window| show_result(&main_window, &result));

        if let Err(error) = delivery {
            tracing::debug!(
                error = %error,
                "a work result arrived after the user interface ended"
            );
        }
    }
}

impl fmt::Debug for UserInterfaceSink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserInterfaceSink").finish_non_exhaustive()
    }
}

fn request_game_mods(main_window: &MainWindow, requests: &WorkRequests) {
    if let Err(failure) = requests.open_game_mods() {
        show_failure(main_window, &failure);
    }
}

fn request_game_mod_selection(main_window: &MainWindow, requests: &WorkRequests, entry_index: i32) {
    let entry_index =
        usize::try_from(entry_index).expect("a row's entry index should never be negative");

    if let Err(failure) = requests.select_game_mod(entry_index) {
        show_failure(main_window, &failure);
    }
}

fn show_result(main_window: &MainWindow, result: &WorkResult) {
    match result {
        WorkResult::OpenGameMods(Ok(opened)) => show_opened_game_mods(main_window, opened),
        WorkResult::SelectGameMod(Ok(selected)) => show_selected_game_mod(main_window, selected),
        WorkResult::OpenGameMods(Err(failure)) | WorkResult::SelectGameMod(Err(failure)) => {
            show_failure(main_window, failure);
        }
    }
}

fn show_opened_game_mods(main_window: &MainWindow, opened: &OpenedGameMods) {
    let mut rows = Vec::new();

    for summary in &opened.summaries {
        rows.push(game_mod_row(summary));
    }

    main_window.set_game_mods(ModelRc::new(VecModel::from(rows)));
    main_window.set_game_mod_selected(false);
    main_window.set_selected_game_mod(GameModFields::default());
    main_window.set_notices(text_lines(&opened.notices));

    clear_failure(main_window);
}

fn show_selected_game_mod(main_window: &MainWindow, selected: &SelectedGameMod) {
    main_window.set_selected_game_mod(game_mod_fields(&selected.draft));
    main_window.set_selected_game_mod_entry_index(slint_int(selected.entry_index));
    main_window.set_game_mod_selected(true);
}

fn show_failure(main_window: &MainWindow, failure: &Failure) {
    main_window.set_failure_summary(SharedString::from(failure.summary.as_str()));
    main_window.set_failure_details(text_lines(&failure.details));
}

fn clear_failure(main_window: &MainWindow) {
    main_window.set_failure_summary(SharedString::new());
    main_window.set_failure_details(ModelRc::default());
}

fn game_mod_row(summary: &GameModSummary) -> GameModRow {
    GameModRow {
        entry_index: slint_int(summary.entry_index),
        name: SharedString::from(summary.name.as_str()),
    }
}

fn game_mod_fields(draft: &GameModDraft) -> GameModFields {
    GameModFields {
        id: SharedString::from(draft.id.as_str()),
        name: SharedString::from(draft.name.as_str()),
        maintainer: SharedString::from(draft.maintainer.as_str()),
        status: SharedString::from(draft.status.as_str()),
        required_graphics_api: SharedString::from(draft.required_graphics_api.as_str()),
        notes: SharedString::from(draft.notes.as_str()),
        snapshot_64: SharedString::from(draft.snapshot_64.as_str()),
        snapshot_32: SharedString::from(draft.snapshot_32.as_str()),
        nexus_mods: SharedString::from(draft.nexus_mods.as_str()),
        game_banana: SharedString::from(draft.game_banana.as_str()),
        discord: SharedString::from(draft.discord.as_str()),
        discussion: SharedString::from(draft.discussion.as_str()),
        depends: component_need_fields(&draft.depends),
        recommends: component_need_fields(&draft.recommends),
    }
}

fn component_need_fields(needs: &[ComponentNeedDraft]) -> ModelRc<ComponentNeedFields> {
    let mut fields = Vec::new();

    for need in needs {
        fields.push(ComponentNeedFields {
            component_name: SharedString::from(need.component.as_str()),
            notes: SharedString::from(need.notes.as_str()),
        });
    }
    ModelRc::new(VecModel::from(fields))
}

fn slint_int(entry_index: usize) -> i32 {
    i32::try_from(entry_index).expect("a game mods file should never hold that many entries")
}

fn text_lines(lines: &[String]) -> ModelRc<SharedString> {
    let mut shared_lines = Vec::new();

    for line in lines {
        shared_lines.push(SharedString::from(line.as_str()));
    }
    ModelRc::new(VecModel::from(shared_lines))
}
