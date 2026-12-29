// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of sound and effects.

use crate::traits::{Subject, Trait, TraitRow, TraitShape};

/// Distorted guitar sounds (warm, hard).
pub static DRIVEN_GUITARS: Trait = Trait {
    number: 187,
    key: "sound.driven_guitars",
    shape: TraitShape::OneOf(TraitRow::Sound),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// An undistorted guitar.
pub static CLEAN_GUITAR: Trait = Trait {
    number: 188,
    key: "sound.clean_guitar",
    shape: TraitShape::OneOf(TraitRow::Sound),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The organ's sound wobbles, slowly or fast.
pub static ORGAN_THROUGH_A_TURNING_SPEAKER: Trait = Trait {
    number: 189,
    key: "sound.organ_through_a_turning_speaker",
    shape: TraitShape::OneOf(TraitRow::Effects),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// No room and no echo on anything.
pub static DRY_AND_SHORT: Trait = Trait {
    number: 190,
    key: "sound.dry_and_short",
    shape: TraitShape::OneOf(TraitRow::Room),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Every instrument in the same big, long-sounding room (dark, bright).
pub static ONE_LARGE_ROOM: Trait = Trait {
    number: 191,
    key: "sound.one_large_room",
    shape: TraitShape::OneOf(TraitRow::Room),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The lead's notes repeat after it, in time.
pub static ECHO_ON_THE_LEAD: Trait = Trait {
    number: 192,
    key: "sound.echo_on_the_lead",
    shape: TraitShape::OneOf(TraitRow::Effects),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A part goes from dull to bright across 8, 16 or 32 bars.
pub static SOUND_THAT_OPENS_OVER_MANY_BARS: Trait = Trait {
    number: 193,
    key: "sound.sound_that_opens_over_many_bars",
    shape: TraitShape::OneOf(TraitRow::Moves),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Every part dips in loudness with each kick.
pub static PUMP: Trait = Trait {
    number: 194,
    key: "sound.pump",
    shape: TraitShape::HowMuch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A noise or tone that climbs for bars before a change.
pub static RISER: Trait = Trait {
    number: 195,
    key: "sound.riser",
    shape: TraitShape::OneOf(TraitRow::EntersWith),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The bass is one of the program's own synths.
pub static SYNTH_BASS: Trait = Trait {
    number: 196,
    key: "sound.synth_bass",
    shape: TraitShape::OneOf(TraitRow::Sound),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Square and pulse waves and a noise drum; four lines at most.
pub static CHIP_SOUND: Trait = Trait {
    number: 197,
    key: "sound.chip_sound",
    shape: TraitShape::OneOf(TraitRow::Sounds),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Machine drum sounds in place of a played kit.
pub static DRUM_MACHINE_KIT: Trait = Trait {
    number: 198,
    key: "sound.drum_machine_kit",
    shape: TraitShape::OneOf(TraitRow::Sounds),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A string chord from a synth in the fullest sections only.
pub static SYNTH_STRINGS_AT_THE_PEAK: Trait = Trait {
    number: 199,
    key: "sound.synth_strings_at_the_peak",
    shape: TraitShape::Switch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A synth bed, the harmonized tune doubled by a synth, a chorus effect on the lead.
pub static SYNTHESIZER_YEARS: Trait = Trait {
    number: 200,
    key: "sound.synthesizer_years",
    shape: TraitShape::OneOf(TraitRow::Sounds),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The guitars tuned down, so that the lowest note is lower.
pub static LOW_TUNED_GUITARS: Trait = Trait {
    number: 201,
    key: "sound.low_tuned_guitars",
    shape: TraitShape::OneOf(TraitRow::Tuning),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Every note fades slowly in a large space.
pub static LONG_TAILS: Trait = Trait {
    number: 202,
    key: "sound.long_tails",
    shape: TraitShape::OneOf(TraitRow::Room),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The bass drum's sound is bright, so that fast strokes are heard apart.
pub static BASS_DRUM_WITH_A_CLICK: Trait = Trait {
    number: 226,
    key: "sound.bass_drum_with_a_click",
    shape: TraitShape::Switch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A part's repeats fall on the grid and count as notes of the pattern.
pub static ECHO_AS_PART_OF_THE_RHYTHM: Trait = Trait {
    number: 235,
    key: "sound.echo_as_part_of_the_rhythm",
    shape: TraitShape::Switch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The lead's tone goes from dull to bright on every note.
pub static FILTER_THAT_OPENS_ON_EACH_NOTE: Trait = Trait {
    number: 236,
    key: "sound.filter_that_opens_on_each_note",
    shape: TraitShape::OneOf(TraitRow::Moves),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The drums have a rough, low-grade edge.
pub static GRIT_ON_THE_DRUMS: Trait = Trait {
    number: 241,
    key: "sound.grit_on_the_drums",
    shape: TraitShape::Switch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A soft steady hiss or rumble under the music.
pub static BED_OF_QUIET_NOISE: Trait = Trait {
    number: 244,
    key: "sound.bed_of_quiet_noise",
    shape: TraitShape::Switch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Dulled highs and a slow, small waver of pitch.
pub static WORN_TAPE_TONE: Trait = Trait {
    number: 245,
    key: "sound.worn_tape_tone",
    shape: TraitShape::HowMuch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The lead's tone thin in one section and full in another.
pub static PULSE_WHOSE_WIDTH_CHANGES_BY_SECTION: Trait = Trait {
    number: 250,
    key: "sound.pulse_whose_width_changes_by_section",
    shape: TraitShape::Switch(Subject::Lead),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Many saw waves a little apart in pitch on every note.
pub static WIDE_DETUNED_SAW_SOUND: Trait = Trait {
    number: 251,
    key: "sound.wide_detuned_saw_sound",
    shape: TraitShape::OneOf(TraitRow::Sound),
    offered: None,
    goes_with: &[],
    clashes: &[],
};
