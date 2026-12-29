// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The analysis tool's subcommands in one table: each its name, its arguments as its help shows them, what it does, and
//! the function that runs it with the arguments after its name.

use llamatron_checks::command_line::{CommandLine, Function, Subcommand};

use crate::sound_levels::show_set_levels;
use crate::synth_presets::compare_synth_presets;
use crate::text::{
    MSG_COMPARE_SYNTH_PRESETS, MSG_COMPARE_SYNTH_PRESETS_ARGUMENTS, MSG_SHOW_SET_LEVELS,
    MSG_SHOW_SET_LEVELS_ARGUMENTS,
};

const PROGRAM: &str = "llamatron-analysis";
/// The command that builds this program again.
const BUILT_BY: &str = "make -f Makefile.dev build-analysis";

const COMPARE_SYNTH_PRESETS: &str = "compare-synth-presets";
const SHOW_SET_LEVELS: &str = "show-set-levels";

/// The tool's command line.
pub(crate) static TOOL: CommandLine<Function> = CommandLine::new(PROGRAM, BUILT_BY, SUBCOMMANDS);

/// Every subcommand, in the order the usage lists them.
static SUBCOMMANDS: &[Subcommand<Function>] = &[
    Subcommand::new(
        COMPARE_SYNTH_PRESETS,
        MSG_COMPARE_SYNTH_PRESETS_ARGUMENTS,
        MSG_COMPARE_SYNTH_PRESETS,
        compare_synth_presets,
    ),
    Subcommand::new(
        SHOW_SET_LEVELS,
        MSG_SHOW_SET_LEVELS_ARGUMENTS,
        MSG_SHOW_SET_LEVELS,
        show_set_levels,
    ),
];
