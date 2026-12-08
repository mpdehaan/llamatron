// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::generator_names;

pub const MSG_LABEL: &str = "Chords";
pub const MSG_CAPTION_WORD: &str = generator_names::CHORDS;
pub const MSG_CHANGED_WORD: &str = "Chords";
pub const MSG_AUTO_CHORD_MODE: &str = "AutoChord";
pub static MSG_CHORD_NAMES: &[(&str, &str)] = &[("from_scale", "From scale"), ("major", "Major"), ("minor", "Minor"), ("augmented", "Augmented"), ("diminished", "Diminished"), ("power", "Power")];
pub const MSG_TAB_LABEL: &str = "Chords";
pub const MSG_PROGRESSION_HEADING: &str = "Progression";
pub const MSG_EVERY_LABEL: &str = "Every";
pub const MSG_N_1_BAR_CHOICE: &str = "1 bar";
pub const MSG_FOLLOW_HEADING: &str = "Follow";
pub const MSG_CHORDS_FROM_LABEL: &str = "Chords from";
pub const MSG_AUTOCHORD_HEADING: &str = "AutoChord";
pub const MSG_CHORD_LABEL: &str = "Chord";
pub const MSG_NOTE_ON_TOP_LABEL: &str = "Note on top";
pub const MSG_VOICING_HEADING: &str = "Voicing";
pub const MSG_VOICE_LEADING_LABEL: &str = "Voice leading";
pub const MSG_LOWEST_OCTAVE_LABEL: &str = "Lowest octave";
pub const MSG_HIGHEST_OCTAVE_LABEL: &str = "Highest octave";
pub const MSG_KEEP_THE_ROOT_IN_THE_BASS_LABEL: &str = "Keep the root in the bass";
pub const MSG_MODE_LABEL: &str = "Mode";
pub const MSG_FROM_SCALE_NAME: &str = "From scale";
pub const MSG_MAJOR_NAME: &str = "Major";
pub const MSG_MINOR_NAME: &str = "Minor";
pub const MSG_AUGMENTED_NAME: &str = "Augmented";
pub const MSG_DIMINISHED_NAME: &str = "Diminished";
pub const MSG_POWER_NAME: &str = "Power";
pub const MSG_VOICING_NAME: &str = "Voicing";
pub const MSG_PROGRESSION_NAME: &str = "Progression";
pub const MSG_AUTOCHORD_NAME: &str = "AutoChord";
pub const MSG_FOLLOW_PROGRESSION_NAME: &str = "Follow Progression";
