// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use std::io::{self, IsTerminal};
use tracing::Level;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The workspace crates that log, spelled as their log events name them.
const OWN_CRATES: [&str; 5] = [
    "application",
    "infrastructure",
    "worker",
    "ui",
    "restall_db_manager",
];
const TIMESTAMP_FORMAT: &str = "%y-%m-%d %H:%M:%S";

/// Sends log events to the terminal from now on.
pub(crate) fn start() {
    let terminal_output = fmt::layer()
        .with_timer(ChronoLocal::new(TIMESTAMP_FORMAT.to_string()))
        .with_thread_names(true)
        .with_ansi(io::stderr().is_terminal())
        .with_writer(io::stderr);

    tracing_subscriber::registry()
        .with(own_crates_at_debug())
        .with(terminal_output)
        .init();
}

fn own_crates_at_debug() -> Targets {
    let mut targets = Targets::new().with_default(Level::WARN);

    for own_crate in OWN_CRATES {
        targets = targets.with_target(own_crate, Level::DEBUG);
    }
    targets
}
