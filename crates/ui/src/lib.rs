// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use application::renodx::game_mods::{
    AppliedGameMod, ApplyGameModOutcome, ComponentNeedDraft, GameModDraft, GameModDraftErrors,
    GameModSummary, OpenedGameMods, SavedGameMods, SelectedGameMod, component_choices,
    mod_status_choices, required_graphics_api_choices,
};
use application::{Failure, ValueChoice};
use generated::{ComponentNeedFields, GameModFieldErrors, GameModFields, GameModRow, MainWindow};
use slint::{CloseRequestResponse, ComponentHandle, Model, ModelRc, SharedString, VecModel};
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

        main_window.set_status_choices(choice_labels(&mod_status_choices()));
        main_window
            .set_required_graphics_api_choices(choice_labels(&required_graphics_api_choices()));
        main_window.set_component_choices(choice_labels(&component_choices()));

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
        let discard_and_reload_requests = Rc::clone(&requests);

        self.main_window.on_discard_and_reload_requested(move || {
            if let Some(main_window) = main_window.upgrade() {
                request_discard_and_reload(&main_window, &discard_and_reload_requests);
            }
        });

        let main_window = self.main_window.as_weak();
        let save_requests = Rc::clone(&requests);

        self.main_window.on_save_requested(move || {
            if let Some(main_window) = main_window.upgrade() {
                request_save(&main_window, &save_requests);
            }
        });

        let main_window = self.main_window.as_weak();
        let selection_requests = Rc::clone(&requests);

        self.main_window
            .on_game_mod_selection_requested(move |entry_index| {
                if let Some(main_window) = main_window.upgrade() {
                    request_game_mod_selection(&main_window, &selection_requests, entry_index);
                }
            });

        let main_window = self.main_window.as_weak();

        self.main_window.on_apply_requested(move |edited_game_mod| {
            if let Some(main_window) = main_window.upgrade() {
                request_apply(&main_window, &requests, &edited_game_mod);
            }
        });

        let main_window = self.main_window.as_weak();

        self.main_window.on_form_discard_requested(move || {
            if let Some(main_window) = main_window.upgrade() {
                discard_form_edits(&main_window);
            }
        });

        let main_window = self.main_window.as_weak();

        self.main_window.on_failure_dismissed(move || {
            if let Some(main_window) = main_window.upgrade() {
                clear_failure(&main_window);
            }
        });

        let main_window = self.main_window.as_weak();

        self.main_window
            .window()
            .on_close_requested(move || match main_window.upgrade() {
                Some(main_window) => answer_close_request(&main_window),
                None => CloseRequestResponse::HideWindow,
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

fn request_discard_and_reload(main_window: &MainWindow, requests: &WorkRequests) {
    if let Err(failure) = requests.discard_changes_and_open_game_mods() {
        show_failure(main_window, &failure);
    }
}

fn request_save(main_window: &MainWindow, requests: &WorkRequests) {
    if let Err(failure) = requests.save_game_mods() {
        show_failure(main_window, &failure);
    }
}

fn request_game_mod_selection(main_window: &MainWindow, requests: &WorkRequests, entry_index: i32) {
    let entry_index =
        usize::try_from(entry_index).expect("a row's entry index should never be negative");

    if let Err(failure) = requests.select_game_mod(list_revision(main_window), entry_index) {
        show_failure(main_window, &failure);
    }
}

fn request_apply(
    main_window: &MainWindow,
    requests: &WorkRequests,
    edited_game_mod: &GameModFields,
) {
    let entry_index = usize::try_from(main_window.get_selected_game_mod_entry_index())
        .expect("the selected entry index should never be negative");
    let draft = game_mod_draft(edited_game_mod);

    if let Err(failure) = requests.apply_game_mod(list_revision(main_window), entry_index, draft) {
        show_failure(main_window, &failure);
    }
}

fn discard_form_edits(main_window: &MainWindow) {
    show_game_mod_form(main_window, main_window.get_selected_game_mod());
}

fn answer_close_request(main_window: &MainWindow) -> CloseRequestResponse {
    let has_unsaved_changes = main_window.get_has_unsaved_changes();
    let form_edited = main_window.get_form_edited();

    if has_unsaved_changes || form_edited {
        tracing::debug!(has_unsaved_changes, form_edited, "close refused");

        main_window.set_close_refused(true);

        CloseRequestResponse::KeepWindowShown
    } else {
        CloseRequestResponse::HideWindow
    }
}

fn show_result(main_window: &MainWindow, result: &WorkResult) {
    main_window.set_success_message(SharedString::new());
    main_window.set_close_refused(false);

    match result {
        WorkResult::OpenGameMods(Ok(opened))
        | WorkResult::DiscardChangesAndOpenGameMods(Ok(opened)) => {
            show_opened_game_mods(main_window, opened);
        }
        WorkResult::SelectGameMod(Ok(selected)) => show_selected_game_mod(main_window, selected),
        WorkResult::ApplyGameMod(ApplyGameModOutcome::Applied(applied)) => {
            show_applied_game_mod(main_window, applied);
        }
        WorkResult::ApplyGameMod(ApplyGameModOutcome::Invalid(errors)) => {
            show_game_mod_errors(main_window, errors);
        }
        WorkResult::SaveGameMods(Ok(saved)) => show_saved_game_mods(main_window, saved),
        WorkResult::OpenGameMods(Err(failure))
        | WorkResult::DiscardChangesAndOpenGameMods(Err(failure))
        | WorkResult::SelectGameMod(Err(failure))
        | WorkResult::ApplyGameMod(ApplyGameModOutcome::Refused(failure))
        | WorkResult::SaveGameMods(Err(failure)) => show_failure(main_window, failure),
    }
}

fn show_opened_game_mods(main_window: &MainWindow, opened: &OpenedGameMods) {
    let mut rows = Vec::new();

    for summary in &opened.summaries {
        rows.push(game_mod_row(summary));
    }

    main_window.set_game_mods(ModelRc::new(VecModel::from(rows)));
    main_window.set_list_revision(slint_list_revision(opened.list_revision));
    main_window.set_game_mod_selected(false);
    main_window.set_has_unsaved_changes(opened.unsaved_changes);
    main_window.set_notices(text_lines(&opened.notices));

    show_game_mod_form(main_window, GameModFields::default());

    clear_failure(main_window);
}

fn show_selected_game_mod(main_window: &MainWindow, selected: &SelectedGameMod) {
    show_game_mod_entry(main_window, selected.entry_index, &selected.draft);

    main_window.set_game_mod_selected(true);
}

fn show_applied_game_mod(main_window: &MainWindow, applied: &AppliedGameMod) {
    show_game_mod_row(main_window, &applied.summary);
    show_game_mod_entry(main_window, applied.summary.entry_index, &applied.draft);

    main_window.set_has_unsaved_changes(applied.unsaved_changes);
    main_window.set_notices(text_lines(&applied.notices));
}

fn show_game_mod_errors(main_window: &MainWindow, errors: &GameModDraftErrors) {
    main_window.set_game_mod_errors(game_mod_field_errors(errors));
}

fn show_saved_game_mods(main_window: &MainWindow, saved: &SavedGameMods) {
    main_window.set_success_message(SharedString::from(saved.message.as_str()));
    main_window.set_has_unsaved_changes(saved.unsaved_changes);

    clear_failure(main_window);
}

fn show_game_mod_entry(main_window: &MainWindow, entry_index: usize, draft: &GameModDraft) {
    show_game_mod_form(main_window, game_mod_fields(draft));

    main_window.set_selected_game_mod_entry_index(slint_int(entry_index));
}

fn show_game_mod_form(main_window: &MainWindow, fields: GameModFields) {
    main_window.set_edited_game_mod(working_copy(&fields));
    main_window.set_selected_game_mod(fields);
    main_window.set_game_mod_errors(GameModFieldErrors::default());
    main_window.set_form_edited(false);
}

fn show_game_mod_row(main_window: &MainWindow, summary: &GameModSummary) {
    let rows = main_window.get_game_mods();
    let changed_row = game_mod_row(summary);
    let row_index = rows
        .iter()
        .position(|row| row.entry_index == changed_row.entry_index)
        .expect("an applied game mod should have a row in the list");

    rows.set_row_data(row_index, changed_row);
}

fn working_copy(fields: &GameModFields) -> GameModFields {
    GameModFields {
        depends: copied_needs(&fields.depends),
        recommends: copied_needs(&fields.recommends),
        ..fields.clone()
    }
}

fn copied_needs(needs: &ModelRc<ComponentNeedFields>) -> ModelRc<ComponentNeedFields> {
    let copied: Vec<ComponentNeedFields> = needs.iter().collect();

    ModelRc::new(VecModel::from(copied))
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
        status_index: choice_index(&mod_status_choices(), draft.status),
        required_graphics_api_index: choice_index(
            &required_graphics_api_choices(),
            draft.required_graphics_api,
        ),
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
            component_index: choice_index(&component_choices(), need.component),
            notes: SharedString::from(need.notes.as_str()),
        });
    }
    ModelRc::new(VecModel::from(fields))
}

fn game_mod_draft(fields: &GameModFields) -> GameModDraft {
    GameModDraft {
        id: fields.id.to_string(),
        name: fields.name.to_string(),
        maintainer: fields.maintainer.to_string(),
        status: chosen_value(&mod_status_choices(), fields.status_index),
        required_graphics_api: chosen_value(
            &required_graphics_api_choices(),
            fields.required_graphics_api_index,
        ),
        notes: fields.notes.to_string(),
        snapshot_64: fields.snapshot_64.to_string(),
        snapshot_32: fields.snapshot_32.to_string(),
        nexus_mods: fields.nexus_mods.to_string(),
        game_banana: fields.game_banana.to_string(),
        discord: fields.discord.to_string(),
        discussion: fields.discussion.to_string(),
        depends: component_need_drafts(&fields.depends),
        recommends: component_need_drafts(&fields.recommends),
    }
}

fn component_need_drafts(fields: &ModelRc<ComponentNeedFields>) -> Vec<ComponentNeedDraft> {
    let mut drafts = Vec::new();

    for need in fields.iter() {
        drafts.push(ComponentNeedDraft {
            component: chosen_value(&component_choices(), need.component_index),
            notes: need.notes.to_string(),
        });
    }
    drafts
}

fn choice_labels<T>(choices: &[ValueChoice<T>]) -> ModelRc<SharedString> {
    let mut labels = Vec::new();

    for choice in choices {
        labels.push(SharedString::from(choice.label));
    }
    ModelRc::new(VecModel::from(labels))
}

fn choice_index<T: Copy + PartialEq>(choices: &[ValueChoice<T>], value: T) -> i32 {
    let index = choices
        .iter()
        .position(|choice| choice.value == value)
        .expect("a draft's value should be one of its choices");

    i32::try_from(index).expect("a list of choices should never be that long")
}

fn chosen_value<T: Copy>(choices: &[ValueChoice<T>], index: i32) -> T {
    let index = usize::try_from(index).expect("a chosen index should never be negative");

    choices[index].value
}

fn game_mod_field_errors(errors: &GameModDraftErrors) -> GameModFieldErrors {
    GameModFieldErrors {
        name: error_text(errors.name.as_deref()),
        maintainer: error_text(errors.maintainer.as_deref()),
        notes: error_text(errors.notes.as_deref()),
        snapshot_64: error_text(errors.snapshot_64.as_deref()),
        snapshot_32: error_text(errors.snapshot_32.as_deref()),
        nexus_mods: error_text(errors.nexus_mods.as_deref()),
        game_banana: error_text(errors.game_banana.as_deref()),
        discord: error_text(errors.discord.as_deref()),
        discussion: error_text(errors.discussion.as_deref()),
        depends: error_text(errors.depends.as_deref()),
        recommends: error_text(errors.recommends.as_deref()),
        entry: error_text(errors.entry.as_deref()),
    }
}

fn error_text(error: Option<&str>) -> SharedString {
    match error {
        Some(error) => SharedString::from(error),
        None => SharedString::new(),
    }
}

fn list_revision(main_window: &MainWindow) -> u32 {
    u32::try_from(main_window.get_list_revision())
        .expect("the list revision should never be negative")
}

fn slint_list_revision(list_revision: u32) -> i32 {
    i32::try_from(list_revision).expect("the list should never be opened that many times")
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
