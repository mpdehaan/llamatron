// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron-analysis: measures what llamatron plays, a subcommand for how loud a set plays and one for a synth's
//! presets, listed when it is run with no arguments; each answers --help.

mod sound_levels;
mod subcommands;
mod synth_presets;
mod text;

use std::process::ExitCode;

fn main() -> ExitCode {
    subcommands::TOOL.run()
}
