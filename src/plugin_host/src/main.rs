// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The program `llamatron-plugin-host`, which runs one VST3 plugin in a process of its own for llamatron's backend, so
//! that a plugin that crashes silences only its own track (3926 A). It hosts plugins on macOS only.

#[cfg(target_os = "macos")]
mod hosting;

use std::process::ExitCode;

#[cfg(target_os = "macos")]
fn main() -> ExitCode {
    hosting::run()
}

#[cfg(not(target_os = "macos"))]
fn main() -> ExitCode {
    ExitCode::FAILURE
}
