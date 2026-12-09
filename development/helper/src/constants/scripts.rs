// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scripts the helper's subcommands run while they still do the work, each as the command that starts it from
//! the top folder, the subcommand's own arguments put after it.

use llamatron_exporters::constants::export_kinds;
use llamatron_model::objects::generators::constants::generators;

use crate::constants::commands;

pub(crate) const PYTHON: &str = ".venv/bin/python";
pub(crate) const SHELL: &str = "sh";
pub(crate) const COMPARE: &str = "development/scripts/compare_llamatron.py";

pub(crate) const BUMP: [&str; 2] = [PYTHON, "development/scripts/bump_version.py"];
pub(crate) const CHECK_BEFORE_COMMIT: [&str; 2] =
    [SHELL, "development/scripts/check_before_commit.sh"];
pub(crate) const CLEAN: [&str; 2] = [SHELL, "development/scripts/clean.sh"];
pub(crate) const COMMIT: [&str; 2] = [SHELL, "development/scripts/commit.sh"];
pub(crate) const GENERATE_DIAGRAMS: [&str; 2] = [PYTHON, "development/scripts/make_diagrams.py"];
pub(crate) const GENERATE_DOCS: [&str; 2] = [SHELL, "development/scripts/build_docs.sh"];
pub(crate) const HOOK: [&str; 2] = [PYTHON, "development/scripts/check_shell_command.py"];
pub(crate) const INSTALL_TOOLS: [&str; 2] = [SHELL, "development/scripts/install_check_tools.sh"];
pub(crate) const PRUNE_BUILDS: [&str; 2] = [PYTHON, "development/scripts/prune_builds.py"];
pub(crate) const PUBLISH_DOCS: [&str; 2] = [SHELL, "development/scripts/publish_docs.sh"];
pub(crate) const SHOW_DOCS: [&str; 2] = [PYTHON, "development/scripts/serve_docs.py"];
pub(crate) const SHOW_LOC: [&str; 2] = [SHELL, "development/scripts/lines_of_code.sh"];

pub(crate) const COMPARE_EDITS: [&str; 3] = [PYTHON, COMPARE, commands::EDITS];
pub(crate) const COMPARE_IMPORT: [&str; 3] = [PYTHON, COMPARE, commands::IMPORT];
pub(crate) const COMPARE_LAYOUT: [&str; 3] = [PYTHON, COMPARE, commands::LAYOUT];
pub(crate) const COMPARE_LIVE: [&str; 3] = [PYTHON, COMPARE, commands::LIVE];
pub(crate) const COMPARE_LOAD: [&str; 3] = [PYTHON, COMPARE, commands::LOAD];
pub(crate) const COMPARE_MIDI: [&str; 3] = [PYTHON, COMPARE, export_kinds::MIDI];
pub(crate) const COMPARE_MIGRATE: [&str; 3] = [PYTHON, COMPARE, commands::MIGRATE];
pub(crate) const COMPARE_PATTERN_EDITS: [&str; 3] = [PYTHON, COMPARE, commands::PATTERN_EDITS];
pub(crate) const COMPARE_PLAYER: [&str; 3] = [PYTHON, COMPARE, generators::PLAYER];
pub(crate) const COMPARE_RENDER: [&str; 3] = [PYTHON, COMPARE, commands::RENDER];
pub(crate) const COMPARE_SAVE: [&str; 3] = [PYTHON, COMPARE, commands::SAVE];
pub(crate) const COMPARE_SCREENS: [&str; 3] = [PYTHON, COMPARE, commands::SCREENS];
pub(crate) const COMPARE_TIMELINE: [&str; 3] = [PYTHON, COMPARE, commands::TIMELINE];
pub(crate) const COMPARE_WAV: [&str; 3] = [PYTHON, COMPARE, export_kinds::WAV];

/// Every comparison, in the order compare-all runs them, the push's order.
pub(crate) const EVERY_COMPARISON: [[&str; 3]; 14] = [
    COMPARE_LOAD,
    COMPARE_LAYOUT,
    COMPARE_MIGRATE,
    COMPARE_SAVE,
    COMPARE_EDITS,
    COMPARE_PATTERN_EDITS,
    COMPARE_RENDER,
    COMPARE_TIMELINE,
    COMPARE_PLAYER,
    COMPARE_MIDI,
    COMPARE_LIVE,
    COMPARE_IMPORT,
    COMPARE_WAV,
    COMPARE_SCREENS,
];
