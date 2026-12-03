// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModStatus {
    Working,
    WorkInProgress,
}

impl ModStatus {
    pub const ALL: [ModStatus; 2] = [ModStatus::Working, ModStatus::WorkInProgress];
}
