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
/// The word that asks for the chorus trial in place of the subgenres' previews.
pub(crate) const CHORUS_TRIAL_WORD: &str = "choruses";
pub(crate) const CHORUS_TRIAL_FILE: &str = "chorus_trial.yml";
pub(crate) const CHORUS_TRIAL_SONG: &str = "chorus trial";
/// The key saying which scene's chorus was made how, kept outside the set so that the choruses are heard unlabeled.
pub(crate) const CHORUS_TRIAL_KEY_FOLDER: &str = "/tmp/claude/llamatron/demos";
pub(crate) const CHORUS_TRIAL_KEY: &str = "/tmp/claude/llamatron/demos/chorus_trial_key.txt";
/// The subgenre whose band, chords and sound the trial uses when none is named.
pub(crate) const TRIAL_SUBGENRE: &str = llamatron_names::genre_names::SUNSHINE;
/// The seeds each way of writing a chorus is heard on; the first also chooses the trial's chords.
pub(crate) const TRIAL_SEEDS: [i64; 3] = [1, 2, 3];
pub(crate) const SHUFFLE_SEED: i128 = 7;
/// The guide's held chords in the trial: an octave down, in the scale steps a track's Transpose counts, and softer,
/// as the percentage a track's Velocity takes, so that they sit under the tune.
pub(crate) const GUIDE_OCTAVE_DOWN: i64 = -7;
pub(crate) const GUIDE_LOUDNESS: i64 = 55;
pub(crate) const METHOD_KEY_LINE: &str = "{name}, seed {number}";
pub(crate) const CONTROL_KEY_LINE: &str = "the wizard's own writer, seed {number}";
