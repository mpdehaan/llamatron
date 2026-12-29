// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the rhythm guitar: what it strums or picks, which notes of the chord it strikes, and how its
//! strings are strummed; and every bar of strokes.

use llamatron_model::file::constants::file_format::StrokeWords;
use llamatron_strings::labels;
use llamatron_strings::traits::{
    MSG_CLASH_THREE_PLACES, MSG_HEARD_GUITAR_ARPEGGIOS, MSG_HEARD_GUITAR_BACKBEAT_CHOPS,
    MSG_HEARD_GUITAR_BLUES_RHYTHM, MSG_HEARD_GUITAR_OFFBEAT_CHOPS, MSG_HEARD_GUITAR_PALM_MUTES,
    MSG_HEARD_GUITAR_POWER_CHORDS, MSG_HEARD_GUITAR_SIXTEENTH_NOTE_SCRATCH,
    MSG_HEARD_GUITAR_STRUMMED_CHORDS, MSG_HEARD_GUITAR_SUSTAINED_CHORDS, MSG_HEARD_GUITAR_TIGHT,
    MSG_HEARD_GUITAR_WIDE, MSG_RHYTHM_3_3_2, MSG_RHYTHM_ALTERNATING_EIGHTHS,
    MSG_RHYTHM_ANTICIPATED, MSG_RHYTHM_ARPEGGIO_IN_EIGHTHS, MSG_RHYTHM_ARPEGGIO_IN_QUARTERS,
    MSG_RHYTHM_BACKBEAT_WITH_PICKUP, MSG_RHYTHM_FULL_SCRATCH, MSG_RHYTHM_HALF_NOTES,
    MSG_RHYTHM_OFFBEAT_SCRATCH, MSG_RHYTHM_OFFBEAT_UPSTROKES, MSG_RHYTHM_SPARSE_SCRATCH,
    MSG_RHYTHM_SPARSE_UPSTROKES, MSG_TRAIT_ARPEGGIOS, MSG_TRAIT_BACKBEAT_CHOPS,
    MSG_TRAIT_BLUES_RHYTHM, MSG_TRAIT_FULL_CHORDS, MSG_TRAIT_OFFBEAT_CHOPS, MSG_TRAIT_PALM_MUTES,
    MSG_TRAIT_POWER_CHORDS, MSG_TRAIT_SIXTEENTH_NOTE_SCRATCH, MSG_TRAIT_STRUMMED_CHORDS,
    MSG_TRAIT_SUSTAINED_CHORDS, MSG_TRAIT_TIGHT, MSG_TRAIT_WIDE,
};

use crate::band::{hit, HitTone, Way, STATE_COUNT};
use crate::touch::Touch;
use crate::traits::lines::{ONE, TRIAD_HELD_BAR, WHOLE};
use crate::traits::rhythm::{Rhythm, RhythmContent, Strum};
use crate::traits::{feel, Clash, OfferedTrait, Trait, TraitRow, TraitShape};

/// The strokes a bar is written with: down, up, a mute, a short stab, nothing, the bass string and the first three
/// strings.
const D: &str = StrokeWords::DOWN;
const U: &str = StrokeWords::UP;
const M: &str = StrokeWords::MUTE;
const T: &str = StrokeWords::STAB;
const O: &str = StrokeWords::NOTHING;
const B: &str = StrokeWords::BASS;
const S1: &str = StrokeWords::STRING_1;
const S2: &str = StrokeWords::STRING_2;
const S3: &str = StrokeWords::STRING_3;

/// The whole chord struck on the beats.
pub static STRUMMED_CHORDS: Trait = Trait {
    number: 69,
    key: "guitar.strummed_chords",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_STRUMMED_CHORDS,
        heard: Some(MSG_HEARD_GUITAR_STRUMMED_CHORDS),
        rhythms: [&QUARTER_DOWNS, &QUARTER_DOWNS, &FOLK_STRUM, &EIGHTH_DOWNS],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Root and fifth only, no third, low on the neck.
pub static POWER_CHORDS: Trait = Trait {
    number: 70,
    key: "guitar.power_chords",
    shape: TraitShape::OneOf(TraitRow::Voicing),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_POWER_CHORDS,
        heard: Some(MSG_HEARD_GUITAR_POWER_CHORDS),
        rhythms: [&POWER_RINGING; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Short, damped strokes on every half beat.
pub static PALM_MUTES: Trait = Trait {
    number: 71,
    key: "guitar.palm_mutes",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_PALM_MUTES,
        heard: Some(MSG_HEARD_GUITAR_PALM_MUTES),
        rhythms: [&PALM_MUTED; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Chords struck and left to ring a beat or longer.
pub static SUSTAINED_CHORDS: Trait = Trait {
    number: 72,
    key: "guitar.sustained_chords",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SUSTAINED_CHORDS,
        heard: Some(MSG_HEARD_GUITAR_SUSTAINED_CHORDS),
        rhythms: [&ONE_STRUM, &HELD_PUSH, &HALF_STRUMS, &PUSHED_DOWNS],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A short clipped chord with each backbeat.
pub static BACKBEAT_CHOPS: Trait = Trait {
    number: 75,
    key: "guitar.backbeat_chops",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_BACKBEAT_CHOPS,
        heard: Some(MSG_HEARD_GUITAR_BACKBEAT_CHOPS),
        rhythms: [&CHOPS_TWO_FOUR, &CHOPS_TWO_FOUR, &CHOPS_WITH_PICKUP, &CHOPS_WITH_PICKUP],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Short clean chords between the beats.
pub static OFFBEAT_CHOPS: Trait = Trait {
    number: 76,
    key: "guitar.offbeat_chops",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_OFFBEAT_CHOPS,
        heard: Some(MSG_HEARD_GUITAR_OFFBEAT_CHOPS),
        rhythms: [&OFFBEAT_UPS_HALF, &OFFBEAT_UPS_HALF, &OFFBEAT_UPS, &OFFBEAT_STABS_ON_EVERY_AND],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Constant damped sixteenths, the chord sounding on a few of them.
pub static SIXTEENTH_NOTE_SCRATCH: Trait = Trait {
    number: 77,
    key: "guitar.sixteenth_note_scratch",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SIXTEENTH_NOTE_SCRATCH,
        heard: Some(MSG_HEARD_GUITAR_SIXTEENTH_NOTE_SCRATCH),
        rhythms: [&SCRATCH_SPARSE, &SCRATCH_SPARSE, &MUTED_UPBEATS, &SCRATCH],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[
        Clash { with: &feel::SWING, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::SHUFFLE, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::TWELVE_EIGHT, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// The chord's notes one at a time, each ringing over the next.
pub static ARPEGGIOS: Trait = Trait {
    number: 78,
    key: "guitar.arpeggios",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_ARPEGGIOS,
        heard: Some(MSG_HEARD_GUITAR_ARPEGGIOS),
        rhythms: [&PICKED_HALVES, &ARPEGGIO_UP_DOWN, &ARPEGGIO_UP_DOWN, &ARPEGGIO_UP_DOWN],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Root and fifth, then root and sixth, on every half beat.
pub static BLUES_RHYTHM: Trait = Trait {
    number: 79,
    key: "guitar.blues_rhythm",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_BLUES_RHYTHM,
        heard: Some(MSG_HEARD_GUITAR_BLUES_RHYTHM),
        rhythms: [&BOOGIE_CHUG; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A short chord on every beat.
pub static FOUR_TO_THE_BAR: Trait = Trait {
    number: 80,
    key: "guitar.four_to_the_bar",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Thin three-note chords high on the neck.
pub static SMALL_CHORDS_ON_THE_TOP_STRINGS: Trait = Trait {
    number: 81,
    key: "guitar.small_chords_on_the_top_strings",
    shape: TraitShape::OneOf(TraitRow::Voicing),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A damped line of single notes in place of chords.
pub static MUTED_SINGLE_NOTE_LINE: Trait = Trait {
    number: 82,
    key: "guitar.muted_single_note_line",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One guitar damps on the beat and strikes its chord on the up-beat, heavily.
pub static MUTE_ON_THE_BEAT_CHORD_AFTER_IT: Trait = Trait {
    number: 208,
    key: "guitar.mute_on_the_beat_chord_after_it",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Broken chords with one open string sounding through the changes.
pub static CHIMING_GUITAR: Trait = Trait {
    number: 216,
    key: "guitar.chiming_guitar",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One acoustic guitar picks; a second strums when the song lifts.
pub static PICKING_THEN_STRUMMING: Trait = Trait {
    number: 218,
    key: "guitar.picking_then_strumming",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The root, the third and the fifth struck together.
pub static FULL_CHORDS: Trait = Trait {
    number: 271,
    key: "guitar.full_chords",
    shape: TraitShape::OneOf(TraitRow::Voicing),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_FULL_CHORDS,
        heard: None,
        rhythms: [&TRIAD_RINGING; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A guitar's strings sounding almost at once.
pub static TIGHT: Trait = Trait {
    number: 272,
    key: "guitar.tight",
    shape: TraitShape::OneOf(TraitRow::Strum),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_TIGHT,
        heard: Some(MSG_HEARD_GUITAR_TIGHT),
        rhythms: [&SPREAD_4_LOOSE_0; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A guitar's strings heard one after another, the strum rolled.
pub static WIDE: Trait = Trait {
    number: 273,
    key: "guitar.wide",
    shape: TraitShape::OneOf(TraitRow::Strum),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_WIDE,
        heard: Some(MSG_HEARD_GUITAR_WIDE),
        rhythms: [&SPREAD_14_LOOSE_6; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// One strum on the first beat, left to ring through the bar.
pub(crate) static ONE_STRUM: Rhythm = Rhythm {
    key: "guitar.one_strum",
    of: &SUSTAINED_CHORDS,
    name: Some(labels::MSG_WHOLE_NOTES_BAR),
    played: RhythmContent::Strokes([D, O, O, O, O, O, O, O]),
};

/// A strum on one and on three, each ringing for half the bar.
pub(crate) static HALF_STRUMS: Rhythm = Rhythm {
    key: "guitar.half_strums",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_HALF_NOTES),
    played: RhythmContent::Strokes([D, O, O, O, D, O, O, O]),
};

/// A chord struck on one and again on the "and" of two, held: the retired rock template's "held power chords".
pub(crate) static HELD_PUSH: Rhythm = Rhythm {
    key: "guitar.held_push",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_ANTICIPATED),
    played: RhythmContent::Strokes([D, O, O, D, O, O, O, O]),
};

/// A chord struck on one, on the "and" of two and on four.
pub(crate) static PUSHED_DOWNS: Rhythm = Rhythm {
    key: "guitar.pushed_downs",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_3_3_2),
    played: RhythmContent::Strokes([D, O, O, D, O, O, D, O]),
};

/// A downstroke on every beat.
pub(crate) static QUARTER_DOWNS: Rhythm = Rhythm {
    key: "guitar.quarter_downs",
    of: &STRUMMED_CHORDS,
    name: Some(labels::MSG_FOUR_TO_THE_BAR_BAR),
    played: RhythmContent::Strokes([D, O, D, O, D, O, D, O]),
};

/// A downstroke on every eighth: the retired templates' "downstrokes".
pub(crate) static EIGHTH_DOWNS: Rhythm = Rhythm {
    key: "guitar.eighth_downs",
    of: &STRUMMED_CHORDS,
    name: Some(labels::MSG_ALL_DOWN_BAR),
    played: RhythmContent::Strokes([D, D, D, D, D, D, D, D]),
};

/// The strummed bar of the retired templates: down, a gap, down and up, a gap, up, down and up.
pub(crate) static FOLK_STRUM: Rhythm = Rhythm {
    key: "guitar.folk_strum",
    of: &STRUMMED_CHORDS,
    name: Some(labels::MSG_FOLK_STRUM_BAR),
    played: RhythmContent::Strokes([D, O, D, U, O, U, D, U]),
};

/// Down on every beat and up on every "and": the strum at its fullest.
pub(crate) static DOWN_UP_EIGHTHS: Rhythm = Rhythm {
    key: "guitar.down_up_eighths",
    of: &STRUMMED_CHORDS,
    name: Some(MSG_RHYTHM_ALTERNATING_EIGHTHS),
    played: RhythmContent::Strokes([D, U, D, U, D, U, D, U]),
};

/// Every eighth palm-muted but the first, which is struck open.
pub(crate) static PALM_MUTED: Rhythm = Rhythm {
    key: "guitar.palm_muted",
    of: &PALM_MUTES,
    name: None,
    played: RhythmContent::Strokes([D, M, M, M, M, M, M, M]),
};

/// A downstroke on each beat and a mute on each "and": the shuffle's chug, played straight.
pub(crate) static BOOGIE_CHUG: Rhythm = Rhythm {
    key: "guitar.boogie_chug",
    of: &BLUES_RHYTHM,
    name: None,
    played: RhythmContent::Strokes([D, M, D, M, D, M, D, M]),
};

/// A short chop on two and four: the retired templates' "chops on two and four", cut short.
pub(crate) static CHOPS_TWO_FOUR: Rhythm = Rhythm {
    key: "guitar.chops_two_four",
    of: &BACKBEAT_CHOPS,
    name: Some(labels::MSG_BACKBEAT_BAR),
    played: RhythmContent::Strokes([O, O, T, O, O, O, T, O]),
};

/// Chops on two and four, the second answered by one more on its "and".
pub(crate) static CHOPS_WITH_PICKUP: Rhythm = Rhythm {
    key: "guitar.chops_with_pickup",
    of: &BACKBEAT_CHOPS,
    name: Some(MSG_RHYTHM_BACKBEAT_WITH_PICKUP),
    played: RhythmContent::Strokes([O, O, T, O, O, O, T, T]),
};

/// An upstroke on every "and": the retired rock template's "clipped offbeats".
pub(crate) static OFFBEAT_UPS: Rhythm = Rhythm {
    key: "guitar.offbeat_ups",
    of: &OFFBEAT_CHOPS,
    name: Some(MSG_RHYTHM_OFFBEAT_UPSTROKES),
    played: RhythmContent::Strokes([O, U, O, U, O, U, O, U]),
};

/// An upstroke on the "and" of two and of four alone.
pub(crate) static OFFBEAT_UPS_HALF: Rhythm = Rhythm {
    key: "guitar.offbeat_ups_half",
    of: &OFFBEAT_CHOPS,
    name: Some(MSG_RHYTHM_SPARSE_UPSTROKES),
    played: RhythmContent::Strokes([O, O, O, U, O, O, O, U]),
};

/// A short stab on every "and".
pub(crate) static OFFBEAT_STABS_ON_EVERY_AND: Rhythm = Rhythm {
    key: "guitar.offbeat_stabs_on_every_and",
    of: &OFFBEAT_CHOPS,
    name: Some(labels::MSG_OFFBEAT_STABS_BAR),
    played: RhythmContent::Strokes([O, T, O, T, O, T, O, T]),
};

/// The bass string then one higher string on each beat, picked.
pub(crate) static PICKED_HALVES: Rhythm = Rhythm {
    key: "guitar.picked_halves",
    of: &ARPEGGIOS,
    name: Some(MSG_RHYTHM_ARPEGGIO_IN_QUARTERS),
    played: RhythmContent::Strokes([B, O, S3, O, S2, O, S1, O]),
};

/// The strings picked one an eighth, up the chord and back: the retired templates' "chiming arpeggio".
pub(crate) static ARPEGGIO_UP_DOWN: Rhythm = Rhythm {
    key: "guitar.arpeggio_up_down",
    of: &ARPEGGIOS,
    name: Some(MSG_RHYTHM_ARPEGGIO_IN_EIGHTHS),
    played: RhythmContent::Strokes([B, S3, S2, S1, S2, S3, S2, S1]),
};

/// Most strokes muted scratches and a few let sound: the retired soul template's "scratch sixteenths", folded
/// onto eighths.
pub(crate) static SCRATCH: Rhythm = Rhythm {
    key: "guitar.scratch",
    of: &SIXTEENTH_NOTE_SCRATCH,
    name: Some(MSG_RHYTHM_FULL_SCRATCH),
    played: RhythmContent::Strokes([D, M, M, U, M, U, D, M]),
};

/// Scratches on the "and"s alone, the chord sounding on one.
pub(crate) static SCRATCH_SPARSE: Rhythm = Rhythm {
    key: "guitar.scratch_sparse",
    of: &SIXTEENTH_NOTE_SCRATCH,
    name: Some(MSG_RHYTHM_SPARSE_SCRATCH),
    played: RhythmContent::Strokes([D, M, O, M, O, M, O, M]),
};

/// A muted stroke on each beat and the chord sounded up on each "and".
pub(crate) static MUTED_UPBEATS: Rhythm = Rhythm {
    key: "guitar.muted_upbeats",
    of: &SIXTEENTH_NOTE_SCRATCH,
    name: Some(MSG_RHYTHM_OFFBEAT_SCRATCH),
    played: RhythmContent::Strokes([M, U, M, U, M, U, M, U]),
};

/// The root and the fifth, left to ring through the bar.
pub(crate) static POWER_RINGING: Rhythm = Rhythm {
    key: "guitar.power_ringing",
    of: &POWER_CHORDS,
    name: None,
    played: RhythmContent::Voicing(Way { hits: &[hit(ONE, WHOLE, HitTone::Power, Touch::Accent)] }),
};

/// The whole chord, held through the bar.
pub(crate) static TRIAD_RINGING: Rhythm = Rhythm {
    key: "guitar.triad_ringing",
    of: &FULL_CHORDS,
    name: None,
    played: RhythmContent::Voicing(TRIAD_HELD_BAR),
};

/// A strum 2 milliseconds across its strings, each up to 6 milliseconds off.
pub(crate) static SPREAD_2_LOOSE_6: Rhythm = Rhythm {
    key: "guitar.spread_2_loose_6",
    of: &TIGHT,
    name: None,
    played: RhythmContent::Strum(Strum { spread: 2, loose_timing: 6 }),
};

/// A strum 4 milliseconds across its strings, none of them off.
pub(crate) static SPREAD_4_LOOSE_0: Rhythm = Rhythm {
    key: "guitar.spread_4_loose_0",
    of: &TIGHT,
    name: None,
    played: RhythmContent::Strum(Strum { spread: 4, loose_timing: 0 }),
};

/// A strum 6 milliseconds across its strings, none of them off.
pub(crate) static SPREAD_6_LOOSE_0: Rhythm = Rhythm {
    key: "guitar.spread_6_loose_0",
    of: &TIGHT,
    name: None,
    played: RhythmContent::Strum(Strum { spread: 6, loose_timing: 0 }),
};

/// A strum 12 milliseconds across its strings, each up to 6 milliseconds off.
pub(crate) static SPREAD_12_LOOSE_6: Rhythm = Rhythm {
    key: "guitar.spread_12_loose_6",
    of: &WIDE,
    name: None,
    played: RhythmContent::Strum(Strum { spread: 12, loose_timing: 6 }),
};

/// A strum 12 milliseconds across its strings, each up to 8 milliseconds off.
pub(crate) static SPREAD_12_LOOSE_8: Rhythm = Rhythm {
    key: "guitar.spread_12_loose_8",
    of: &WIDE,
    name: None,
    played: RhythmContent::Strum(Strum { spread: 12, loose_timing: 8 }),
};

/// A strum 14 milliseconds across its strings, each up to 6 milliseconds off.
pub(crate) static SPREAD_14_LOOSE_6: Rhythm = Rhythm {
    key: "guitar.spread_14_loose_6",
    of: &WIDE,
    name: None,
    played: RhythmContent::Strum(Strum { spread: 14, loose_timing: 6 }),
};
