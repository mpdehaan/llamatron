// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::generator_names;

pub const MSG_LABEL: &str = "Chords";
pub const MSG_KIND_WORD: &str = generator_names::CHORDS;
pub const MSG_CAPTION_WORD: &str = generator_names::CHORDS;
pub const MSG_CHANGED_WORD: &str = "Chords";
pub const MSG_MODE_LABEL: &str = "Mode";
pub const MSG_VOICING_MODE: &str = "Voicing";
pub const MSG_PROGRESSION_MODE: &str = "Progression";
pub const MSG_FOLLOW_MODE: &str = "Follow Progression";
pub const MSG_AUTO_CHORD_MODE: &str = "AutoChord";
pub const MSG_CHORD_LABEL: &str = "Chord";
pub const MSG_NOTE_ON_TOP_LABEL: &str = "Note on top";
pub static MSG_CHORD_NAMES: &[(&str, &str)] = &[("from_scale", "From scale"), ("major", "Major"), ("minor", "Minor"), ("augmented", "Augmented"), ("diminished", "Diminished"), ("power", "Power")];
pub const MSG_VOICE_LEADING_LABEL: &str = "Voice leading";
pub const MSG_PROGRESSION_HEADING: &str = "Progression";
pub const MSG_FOLLOW_HEADING: &str = "Follow";
pub const MSG_VOICING_HEADING: &str = "Voicing";
pub const MSG_AUTO_CHORD_HEADING: &str = "AutoChord";
pub const HELP_PAGE: &str = "\nMode: Voicing voices a part's chords alone; Progression moves the part through chords, each lasting Every, a bar unless set,\nthe part taken as written over chord I, ENTER on Chords opening the chord editor; Follow Progression moves it along the chords\nthe track named in Chords from plays in the same scene; AutoChord turns each single note into a chord, From scale the triad\nthe scale builds on it, or Major, Minor, Augmented, Diminished or Power, the note on top if asked, a chord left as it is.\nVoice leading voices each chord nearest the one before, within the\noctaves, the root kept in the bass if asked; it is on in Voicing mode and off in the others unless set.\n";
pub const MSG_TAB_LABEL: &str = "Chords";
