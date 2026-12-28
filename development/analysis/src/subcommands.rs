// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The analysis tool's subcommands in one table: each its name, its arguments as its help shows them, what it does, and
//! the function that runs it with the arguments after its name.

use llamatron_checks::command_line::{CommandLine, Function, Subcommand};

use crate::song_measures::{
    generate_song_wav, record_songs, show_song_changes, show_song_levels, show_wizard_measure_list,
    show_wizard_song_measures, show_wizard_song_notes, show_wizard_subgenre_averages,
};
use crate::sound_levels::show_set_levels;
use crate::synth_presets::compare_synth_presets;
use crate::text::{
    MSG_COMPARE_SYNTH_PRESETS, MSG_COMPARE_SYNTH_PRESETS_ARGUMENTS, MSG_GENERATE_SONG_WAV,
    MSG_GENERATE_SONG_WAV_ARGUMENTS, MSG_RECORD_SONGS, MSG_SHOW_SET_LEVELS,
    MSG_SHOW_SET_LEVELS_ARGUMENTS, MSG_SHOW_SONG_CHANGES, MSG_SHOW_SONG_LEVELS,
    MSG_SHOW_SONG_LEVELS_ARGUMENTS, MSG_SHOW_WIZARD_MEASURE_LIST, MSG_SHOW_WIZARD_SONG_MEASURES,
    MSG_SHOW_WIZARD_SONG_NOTES, MSG_SHOW_WIZARD_SONG_NOTES_ARGUMENTS,
    MSG_SHOW_WIZARD_SUBGENRE_AVERAGES, MSG_SHOW_WIZARD_SUBGENRE_AVERAGES_ARGUMENTS,
    MSG_STYLES_ARGUMENTS, MSG_STYLE_ARGUMENT,
};

const PROGRAM: &str = "llamatron-analysis";
/// The command that builds this program again.
const BUILT_BY: &str = "make -f Makefile.dev build-analysis";

const COMPARE_SYNTH_PRESETS: &str = "compare-synth-presets";
const GENERATE_SONG_WAV: &str = "generate-song-wav";
const RECORD_SONGS: &str = "record-songs";
const SHOW_SET_LEVELS: &str = "show-set-levels";
const SHOW_SONG_CHANGES: &str = "show-song-changes";
const SHOW_SONG_LEVELS: &str = "show-song-levels";
const SHOW_WIZARD_MEASURE_LIST: &str = "show-wizard-measure-list";
const SHOW_WIZARD_SONG_MEASURES: &str = "show-wizard-song-measures";
const SHOW_WIZARD_SONG_NOTES: &str = "show-wizard-song-notes";
const SHOW_WIZARD_SUBGENRE_AVERAGES: &str = "show-wizard-subgenre-averages";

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
        RECORD_SONGS,
        MSG_STYLE_ARGUMENT,
        MSG_RECORD_SONGS,
        record_songs,
    ),
    Subcommand::new(
        SHOW_WIZARD_MEASURE_LIST,
        "",
        MSG_SHOW_WIZARD_MEASURE_LIST,
        show_wizard_measure_list,
    ),
    Subcommand::new(
        GENERATE_SONG_WAV,
        MSG_GENERATE_SONG_WAV_ARGUMENTS,
        MSG_GENERATE_SONG_WAV,
        generate_song_wav,
    ),
    Subcommand::new(
        SHOW_SONG_LEVELS,
        MSG_SHOW_SONG_LEVELS_ARGUMENTS,
        MSG_SHOW_SONG_LEVELS,
        show_song_levels,
    ),
    Subcommand::new(
        SHOW_SET_LEVELS,
        MSG_SHOW_SET_LEVELS_ARGUMENTS,
        MSG_SHOW_SET_LEVELS,
        show_set_levels,
    ),
    Subcommand::new(
        SHOW_SONG_CHANGES,
        MSG_STYLE_ARGUMENT,
        MSG_SHOW_SONG_CHANGES,
        show_song_changes,
    ),
    Subcommand::new(
        SHOW_WIZARD_SONG_MEASURES,
        MSG_STYLES_ARGUMENTS,
        MSG_SHOW_WIZARD_SONG_MEASURES,
        show_wizard_song_measures,
    ),
    Subcommand::new(
        SHOW_WIZARD_SONG_NOTES,
        MSG_SHOW_WIZARD_SONG_NOTES_ARGUMENTS,
        MSG_SHOW_WIZARD_SONG_NOTES,
        show_wizard_song_notes,
    ),
    Subcommand::new(
        SHOW_WIZARD_SUBGENRE_AVERAGES,
        MSG_SHOW_WIZARD_SUBGENRE_AVERAGES_ARGUMENTS,
        MSG_SHOW_WIZARD_SUBGENRE_AVERAGES,
        show_wizard_subgenre_averages,
    ),
];
