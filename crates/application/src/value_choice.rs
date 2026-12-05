// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

/// One ready-made value the user can choose, with the text to show for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueChoice<T> {
    pub value: T,
    pub label: &'static str,
}
