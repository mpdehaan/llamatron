// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the keyboards, and every line of a bar they play.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_strings::traits::{
    MSG_HEARD_KEYBOARD_DRIVING_EIGHTHS, MSG_HEARD_KEYBOARD_OFFBEAT_STABS,
    MSG_HEARD_KEYBOARD_ONE_BAR_RIFF, MSG_HEARD_KEYBOARD_SOFT_QUARTER_NOTES,
    MSG_HEARD_KEYBOARD_SUSTAINED_CHORDS, MSG_RHYTHM_3_3_2, MSG_RHYTHM_ACCENTED_EIGHTHS,
    MSG_RHYTHM_ANTICIPATED, MSG_RHYTHM_BEAT_1, MSG_RHYTHM_HALF_NOTES, MSG_RHYTHM_HIGH_EIGHTHS,
    MSG_RHYTHM_HIGH_WHOLE_NOTES, MSG_RHYTHM_QUARTER_NOTES, MSG_RHYTHM_SINGLE_NOTES,
    MSG_RHYTHM_WHOLE_NOTES, MSG_RHYTHM_WITH_CHORD_ANSWER, MSG_TRAIT_BROKEN_CHORDS,
    MSG_TRAIT_DRIVING_EIGHTHS, MSG_TRAIT_OFFBEAT_STABS, MSG_TRAIT_ONE_BAR_RIFF,
    MSG_TRAIT_SOFT_QUARTER_NOTES, MSG_TRAIT_STACCATO_QUARTER_NOTES, MSG_TRAIT_SUSTAINED_CHORDS,
    MSG_TRAIT_SYNCOPATED_CHORDS,
};

use crate::band::{hit, HitTone, Way, STATE_COUNT};
use crate::touch::Touch;
use crate::traits::lines::{
    CHORD_ON_ONE_BAR, DOTTED_QUARTER, EIGHTH, FOUR, FOUR_AND, HALF, HIGH_TRIAD_HELD_BAR, ONE,
    ONE_AND, QUARTER, THREE, THREE_AND, TRIAD_HALVES_BAR, TRIAD_HELD_BAR, TRIAD_QUARTERS_BAR, TWO,
    TWO_AND,
};
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{OfferedTrait, Subject, Trait, TraitRow, TraitShape};

/// A soft organ chord under the band.
pub static SUSTAINED_CHORDS: Trait = Trait {
    number: 83,
    key: "keyboard.sustained_chords",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SUSTAINED_CHORDS,
        heard: Some(MSG_HEARD_KEYBOARD_SUSTAINED_CHORDS),
        rhythms: [&TRIAD_HELD, &TRIAD_HALVES, &TRIAD_HALVES, &HIGH_TRIAD_HELD],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The organ grows louder into each chord change.
pub static ORGAN_SWELLS: Trait = Trait {
    number: 84,
    key: "keyboard.organ_swells",
    shape: TraitShape::Switch(Subject::Keyboard),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One chord struck on every half beat, high up.
pub static DRIVING_EIGHTHS: Trait = Trait {
    number: 85,
    key: "keyboard.driving_eighths",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_DRIVING_EIGHTHS,
        heard: Some(MSG_HEARD_KEYBOARD_DRIVING_EIGHTHS),
        rhythms: [&HAMMERED_EIGHTHS, &HAMMERED_EIGHTHS, &HAMMERED_EIGHTHS, &HIGH_TRIAD_EIGHTHS],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A piano chord on every triplet, the backbeat louder.
pub static TWELVE_TRIPLET_CHORDS: Trait = Trait {
    number: 86,
    key: "keyboard.twelve_triplet_chords",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// An octave in the bass on 1 that walks into the next chord, full chords above.
pub static GOSPEL_PIANO: Trait = Trait {
    number: 87,
    key: "keyboard.gospel_piano",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The left hand on 1, the "and" of 2, and 4; the right in triplet chords against it.
pub static TWO_HANDS_TWO_RHYTHMS: Trait = Trait {
    number: 88,
    key: "keyboard.two_hands_two_rhythms",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A chord on each beat, quietly.
pub static SOFT_QUARTER_NOTES: Trait = Trait {
    number: 89,
    key: "keyboard.soft_quarter_notes",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SOFT_QUARTER_NOTES,
        heard: Some(MSG_HEARD_KEYBOARD_SOFT_QUARTER_NOTES),
        rhythms: [&QUARTER_NOTE_CHORDS; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Short chords between the beats, two to four in two bars.
pub static OFFBEAT_STABS: Trait = Trait {
    number: 90,
    key: "keyboard.offbeat_stabs",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_OFFBEAT_STABS,
        heard: Some(MSG_HEARD_KEYBOARD_OFFBEAT_STABS),
        rhythms: [&TRIAD_OFFBEATS; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Short chords in the gaps the tune leaves.
pub static ANSWERING_CHORDS: Trait = Trait {
    number: 91,
    key: "keyboard.answering_chords",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Chords of a bar or more with a slow start, under everything.
pub static BED_OF_LONG_CHORDS: Trait = Trait {
    number: 92,
    key: "keyboard.bed_of_long_chords",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The chord's notes pulsing in sixteenths.
pub static SIXTEENTH_CHORD_FIGURE: Trait = Trait {
    number: 93,
    key: "keyboard.sixteenth_chord_figure",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The chord's notes one after another so fast that they sound like a chord.
pub static FAST_ARPEGGIO_FOR_CHORDS: Trait = Trait {
    number: 94,
    key: "keyboard.fast_arpeggio_for_chords",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Soft bell-like chords with added notes.
pub static ELECTRIC_PIANO_ON_RICH_CHORDS: Trait = Trait {
    number: 95,
    key: "keyboard.electric_piano_on_rich_chords",
    shape: TraitShape::OneOf(TraitRow::Sound),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Each chord part played by two or three instruments an octave apart.
pub static CHORD_PARTS_DOUBLED_IN_OCTAVES: Trait = Trait {
    number: 96,
    key: "keyboard.chord_parts_doubled_in_octaves",
    shape: TraitShape::Switch(Subject::Keyboard),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Every chord and note shorter than half a beat.
pub static NOTHING_RINGS: Trait = Trait {
    number: 97,
    key: "keyboard.nothing_rings",
    shape: TraitShape::Switch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A very short, sharp figure in the gaps of the other parts.
pub static ONE_BAR_RIFF: Trait = Trait {
    number: 98,
    key: "keyboard.one_bar_riff",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_ONE_BAR_RIFF,
        heard: Some(MSG_HEARD_KEYBOARD_ONE_BAR_RIFF),
        rhythms: [&CHORD_ON_ONE, &CHORD_ON_ONE, &CLAV_RIFF, &CLAV_RIFF_ANSWERED],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The left hand rolls the boogie figure while the right plays chords.
pub static BOOGIE_PIANO: Trait = Trait {
    number: 99,
    key: "keyboard.boogie_piano",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A short organ or fuzz-guitar figure between the lines.
pub static ORGAN_RIFF_THAT_COMES_BACK: Trait = Trait {
    number: 212,
    key: "keyboard.organ_riff_that_comes_back",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A new broken chord on each bass note, with a trill at the close.
pub static CONTINUO_HARPSICHORD: Trait = Trait {
    number: 213,
    key: "keyboard.continuo_harpsichord",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A short chord on every beat.
pub static STACCATO_QUARTER_NOTES: Trait = Trait {
    number: 274,
    key: "keyboard.staccato_quarter_notes",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_STACCATO_QUARTER_NOTES,
        heard: None,
        rhythms: [&SHORT_BEAT_CHORDS; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The chord's notes one after another.
pub static BROKEN_CHORDS: Trait = Trait {
    number: 275,
    key: "keyboard.broken_chords",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_BROKEN_CHORDS,
        heard: None,
        rhythms: [&ROCKING_BROKEN_CHORD; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Chords struck between the beats as well as on them.
pub static SYNCOPATED_CHORDS: Trait = Trait {
    number: 276,
    key: "keyboard.syncopated_chords",
    shape: TraitShape::OneOf(TraitRow::KeyboardPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SYNCOPATED_CHORDS,
        heard: None,
        rhythms: [&PIANO_HALF_AND_PUSH, &PIANO_HALF_AND_PUSH, &PIANO_PUSHES, &PIANO_PUSHES],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A chord held through the bar.
pub(crate) static TRIAD_HELD: Rhythm = Rhythm {
    key: "keyboard.triad_held",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_WHOLE_NOTES),
    played: RhythmContent::Line(TRIAD_HELD_BAR, None),
};

/// A chord held for half the bar and struck again on three.
pub(crate) static TRIAD_HALVES: Rhythm = Rhythm {
    key: "keyboard.triad_halves",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_HALF_NOTES),
    played: RhythmContent::Line(TRIAD_HALVES_BAR, None),
};

/// A chord an octave up held through the bar, struck harder.
pub(crate) static HIGH_TRIAD_HELD: Rhythm = Rhythm {
    key: "keyboard.high_triad_held",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_HIGH_WHOLE_NOTES),
    played: RhythmContent::Line(HIGH_TRIAD_HELD_BAR, None),
};

/// The root, the third and the seventh, held, as the Accompaniment's Style plays it over the held chord.
pub(crate) static SHELL_VOICING: Rhythm = Rhythm {
    key: "keyboard.shell_voicing",
    of: &SUSTAINED_CHORDS,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::ShellVoicing)),
};

/// The chord on every beat: the retired templates' "organ held", which strikes it in quarters.
pub(crate) static TRIAD_QUARTERS: Rhythm = Rhythm {
    key: "keyboard.triad_quarters",
    of: &SOFT_QUARTER_NOTES,
    name: Some(MSG_RHYTHM_QUARTER_NOTES),
    played: RhythmContent::Line(TRIAD_QUARTERS_BAR, None),
};

/// A chord on every beat over a low root, as the Accompaniment's Style plays it over the held chord.
pub(crate) static QUARTER_NOTE_CHORDS: Rhythm = Rhythm {
    key: "keyboard.quarter_note_chords",
    of: &SOFT_QUARTER_NOTES,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::QuarterNoteChords)),
};

/// A short chord on every beat, as the Accompaniment's Style plays it over the held chord.
pub(crate) static SHORT_BEAT_CHORDS: Rhythm = Rhythm {
    key: "keyboard.short_beat_chords",
    of: &STACCATO_QUARTER_NOTES,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::ShortBeatChords)),
};

/// The chord on every eighth, the beats leaned on: a piano pounding.
pub(crate) static TRIAD_EIGHTHS: Rhythm = Rhythm {
    key: "keyboard.triad_eighths",
    of: &DRIVING_EIGHTHS,
    name: Some(MSG_RHYTHM_ACCENTED_EIGHTHS),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::Triad, Touch::Accent),
                hit(ONE_AND, EIGHTH, HitTone::Triad, Touch::Soft),
                hit(TWO, EIGHTH, HitTone::Triad, Touch::Plain),
                hit(TWO_AND, EIGHTH, HitTone::Triad, Touch::Soft),
                hit(THREE, EIGHTH, HitTone::Triad, Touch::Accent),
                hit(THREE_AND, EIGHTH, HitTone::Triad, Touch::Soft),
                hit(FOUR, EIGHTH, HitTone::Triad, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Triad, Touch::Soft),
            ],
        },
        None,
    ),
};

/// The chord an octave up on every eighth, every one struck hard: the pounding at its fullest.
pub(crate) static HIGH_TRIAD_EIGHTHS: Rhythm = Rhythm {
    key: "keyboard.high_triad_eighths",
    of: &DRIVING_EIGHTHS,
    name: Some(MSG_RHYTHM_HIGH_EIGHTHS),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::HighTriad, Touch::Accent),
                hit(ONE_AND, EIGHTH, HitTone::HighTriad, Touch::Plain),
                hit(TWO, EIGHTH, HitTone::HighTriad, Touch::Accent),
                hit(TWO_AND, EIGHTH, HitTone::HighTriad, Touch::Plain),
                hit(THREE, EIGHTH, HitTone::HighTriad, Touch::Accent),
                hit(THREE_AND, EIGHTH, HitTone::HighTriad, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::HighTriad, Touch::Accent),
                hit(FOUR_AND, EIGHTH, HitTone::HighTriad, Touch::Plain),
            ],
        },
        None,
    ),
};

/// A chord on every eighth, its octave doubled, as the Accompaniment's Style plays it over the held chord.
pub(crate) static HAMMERED_EIGHTHS: Rhythm = Rhythm {
    key: "keyboard.hammered_eighths",
    of: &DRIVING_EIGHTHS,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::HammeredEighths)),
};

/// The chord broken into a rocking figure, as the Accompaniment's Style plays it over the held chord.
pub(crate) static ROCKING_BROKEN_CHORD: Rhythm = Rhythm {
    key: "keyboard.rocking_broken_chord",
    of: &BROKEN_CHORDS,
    name: None,
    played: RhythmContent::Line(TRIAD_HELD_BAR, Some(AccompanimentStyle::RockingBrokenChord)),
};

/// A chord held for a beat and a half, another pushed into three, a rest, and one on four: the retired
/// template's "electric piano chords" folded onto eighths.
pub(crate) static PIANO_PUSHES: Rhythm = Rhythm {
    key: "keyboard.piano_pushes",
    of: &SYNCOPATED_CHORDS,
    name: Some(MSG_RHYTHM_3_3_2),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, DOTTED_QUARTER, HitTone::Triad, Touch::Accent),
                hit(TWO_AND, QUARTER, HitTone::Triad, Touch::Plain),
                hit(FOUR, QUARTER, HitTone::Triad, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The chord held for two beats and struck again with a push before four.
pub(crate) static PIANO_HALF_AND_PUSH: Rhythm = Rhythm {
    key: "keyboard.piano_half_and_push",
    of: &SYNCOPATED_CHORDS,
    name: Some(MSG_RHYTHM_ANTICIPATED),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, HALF, HitTone::Triad, Touch::Accent),
                hit(THREE_AND, DOTTED_QUARTER, HitTone::Triad, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The chord short on every and, the beats left to the drums: the retired sixties template's "organ stabs".
pub(crate) static TRIAD_OFFBEATS: Rhythm = Rhythm {
    key: "keyboard.triad_offbeats",
    of: &OFFBEAT_STABS,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE_AND, EIGHTH, HitTone::Triad, Touch::Plain),
                hit(TWO_AND, EIGHTH, HitTone::Triad, Touch::Plain),
                hit(THREE_AND, EIGHTH, HitTone::Triad, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Triad, Touch::Accent),
            ],
        },
        None,
    ),
};

/// One short chord on the first beat, the rest of the bar left open: a stab.
pub(crate) static CHORD_ON_ONE: Rhythm = Rhythm {
    key: "keyboard.chord_on_one",
    of: &ONE_BAR_RIFF,
    name: Some(MSG_RHYTHM_BEAT_1),
    played: RhythmContent::Line(CHORD_ON_ONE_BAR, None),
};

/// The clavinet's riff: the root, the octave at once, then a burst late in the bar, the template's "clavinet
/// riff" folded onto eighths, its flat third and seventh left out.
pub(crate) static CLAV_RIFF: Rhythm = Rhythm {
    key: "keyboard.clav_riff",
    of: &ONE_BAR_RIFF,
    name: Some(MSG_RHYTHM_SINGLE_NOTES),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(ONE_AND, EIGHTH, HitTone::Octave, Touch::Plain),
                hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(FOUR, EIGHTH, HitTone::Third, Touch::Soft),
                hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The clavinet's riff answered by a chord on the last and.
pub(crate) static CLAV_RIFF_ANSWERED: Rhythm = Rhythm {
    key: "keyboard.clav_riff_answered",
    of: &ONE_BAR_RIFF,
    name: Some(MSG_RHYTHM_WITH_CHORD_ANSWER),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
                hit(ONE_AND, EIGHTH, HitTone::Octave, Touch::Plain),
                hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Soft),
                hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
                hit(FOUR_AND, EIGHTH, HitTone::Triad, Touch::Accent),
            ],
        },
        None,
    ),
};
