// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The wizard preview's own names: where it writes, what it names each set and song, the seeds it makes by default,
//! and what it says.

/// The folder the previews go in, which git ignores (SW7).
pub(crate) const PREVIEW_FOLDER: &str = "output/previews/song_wizard_design";
pub(crate) const SET_FILE: &str = "{name}.yml";
/// What stands for a space in a set file's name.
pub(crate) const FILE_NAME_JOIN: char = '_';
pub(crate) const SONG_NAME: &str = "{name} {number}";
pub(crate) const FIRST_SEEDS: [i64; 4] = [1, 2, 3, 4];
pub(crate) const WROTE: &str = "wrote {path}";
/// The word that asks for the hook trial in place of the subgenres' previews.
pub(crate) const HOOK_TRIAL_WORD: &str = "hooks";
pub(crate) const HOOK_TRIAL_FILE: &str = "hook_trial.yml";
pub(crate) const HOOK_TRIAL_SONG: &str = "hook trial";
/// The key saying which scene's hook was made how, kept outside the set so that the hooks are heard unlabeled.
pub(crate) const HOOK_TRIAL_KEY_FOLDER: &str = "/tmp/claude/llamatron/demos";
pub(crate) const HOOK_TRIAL_KEY: &str = "/tmp/claude/llamatron/demos/hook_trial_key.txt";
/// The subgenre whose band, chords and sound the trial uses when none is named: one whose tune is sung.
pub(crate) const TRIAL_SUBGENRE: &str = llamatron_names::genre_names::SUNSHINE;
pub(crate) const HOOK_TRIAL_SEED: i64 = 1;
pub(crate) const SHUFFLE_SEED: i128 = 7;
/// How many of the trial's hooks are chosen by the score, as the wizard chooses today.
pub(crate) const SCORED_TRIALS: i64 = 4;
pub(crate) const BUILT_KEY_LINE: &str = "built, no score: {name}";
pub(crate) const SCORED_KEY_LINE: &str = "scored and drawn from the best, seed {number}";
