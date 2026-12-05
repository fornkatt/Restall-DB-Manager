// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

fn main() {
    slint_build::compile("ui/slint-project.json").expect("the Slint UI should compile");
}
