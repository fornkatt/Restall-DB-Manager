// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logging;

use infrastructure::renodx::GameModsJsonFile;
use std::error::Error;
use std::path::PathBuf;
use std::{env, path};
use ui::UserInterface;
use worker::Worker;

const CURRENT_FOLDER: &str = ".";

fn main() -> Result<(), Box<dyn Error>> {
    logging::start();

    let outcome = run();

    match &outcome {
        Ok(()) => tracing::info!("ended"),
        Err(error) => tracing::error!(error = %error, "ended with an error"),
    }
    outcome
}

fn run() -> Result<(), Box<dyn Error>> {
    let repository_folder = repository_folder_from_arguments();
    let absolute_folder =
        path::absolute(&repository_folder).unwrap_or_else(|_| repository_folder.clone());

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        repository_folder = %absolute_folder.display(),
        "started"
    );

    let game_mods_file = GameModsJsonFile::in_repository(&repository_folder);
    let user_interface = UserInterface::new()?;
    let Worker { requests, thread } = Worker::start(game_mods_file, user_interface.result_sink())?;
    let ui_outcome = user_interface.run(requests);

    thread.finish().expect("the worker thread should not panic");

    ui_outcome?;

    Ok(())
}

fn repository_folder_from_arguments() -> PathBuf {
    match env::args_os().nth(1) {
        Some(argument) => PathBuf::from(argument),
        None => PathBuf::from(CURRENT_FOLDER),
    }
}
