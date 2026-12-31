// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The figures for a keyboard.

use llamatron_strings::rhythms::{
    MSG_RHYTHM_3_3_2, MSG_RHYTHM_ACCENTED_EIGHTHS, MSG_RHYTHM_ANTICIPATED, MSG_RHYTHM_BEAT_1,
    MSG_RHYTHM_HALF_NOTES, MSG_RHYTHM_HIGH_EIGHTHS, MSG_RHYTHM_HIGH_WHOLE_NOTES,
    MSG_RHYTHM_QUARTER_NOTES, MSG_RHYTHM_SINGLE_NOTES, MSG_RHYTHM_WHOLE_NOTES,
    MSG_RHYTHM_WITH_CHORD_ANSWER, MSG_TRAIT_OFFBEAT_STABS,
};

use crate::file::constants::file_format::AccompanimentStyle;
use crate::objects::choices::figure::Subdivision;
use crate::objects::generators::figures::voices::{
    accented, evenly, plain, soft, strike, FigureStrike, FigureTone, StrikeTouch, DOTTED_QUARTER,
    EIGHTH, FIFTH_ALONE, FOUR, FOURTH_CHORD, FOUR_AND, HALF, HIGH_FIFTH_ALONE, HIGH_SEVENTH_ALONE,
    HIGH_SIXTH_ALONE, HIGH_TRIAD, LOWER_PAIR, LOWER_PAIR_OVER_LOW_FIFTH, LOWER_PAIR_OVER_LOW_ROOT,
    LOW_FIFTH_ALONE, LOW_OCTAVE_FIFTHS, LOW_OCTAVE_ROOTS, LOW_ROOT_ALONE, NEIGHBOR_OVER_LOW_ROOT,
    OCTAVE_ALONE, ONE, ONE_AND, QUARTER, ROOT_ALONE, ROOT_AND_FIFTH, ROOT_AND_SIXTH, SEVENTH_ALONE,
    SHELL, SIXTEENTH, SIXTH_ALONE, TENTH_ALONE, THIRD_ALONE, THIRD_AND_SEVENTH, THREE, THREE_AND,
    TRIAD, TRIAD_AND_OCTAVE, TRIAD_OVER_LOW_ROOT, TRIPLET, TWO, TWO_AND, WHOLE,
};
use crate::objects::generators::figures::{chords, constants, line, texts, StyleFigure};

const QUARTERS_IN_A_BAR: usize = 4;
const EIGHTHS_IN_A_BAR: usize = 8;
const TRIPLETS_IN_A_BAR: usize = 12;
const NOTES_OF_A_WIDE_ARPEGGIO: usize = 6;
const BEAT_2_TRIPLET: usize = 3;
const BEAT_4_TRIPLET: usize = 9;

pub(super) const FIGURES: &[StyleFigure] = &[
    chords(
        AccompanimentStyle::AlbertiBass,
        (constants::ALBERTI_BASS, texts::MSG_ALBERTI_BASS),
        &evenly(
            EIGHTH,
            StrikeTouch::Full,
            [
                ROOT_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                ROOT_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
            ],
        ),
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::ArpeggioDown,
        (constants::ARPEGGIO_DOWN, texts::MSG_ARPEGGIO_DOWN),
        &evenly(
            EIGHTH,
            StrikeTouch::Full,
            [
                OCTAVE_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
                ROOT_ALONE,
                OCTAVE_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
                ROOT_ALONE,
            ],
        ),
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::ArpeggioUp,
        (constants::ARPEGGIO_UP, texts::MSG_ARPEGGIO_UP),
        &evenly(
            EIGHTH,
            StrikeTouch::Full,
            [
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                OCTAVE_ALONE,
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                OCTAVE_ALONE,
            ],
        ),
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::ArpeggioUpAndDown,
        (constants::ARPEGGIO_UP_AND_DOWN, texts::MSG_ARPEGGIO_UP_AND_DOWN),
        &evenly(
            EIGHTH,
            StrikeTouch::Full,
            [
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                OCTAVE_ALONE,
                TENTH_ALONE,
                OCTAVE_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
            ],
        ),
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::QuarterNoteChords,
        (constants::QUARTER_NOTE_CHORDS, texts::MSG_QUARTER_NOTE_CHORDS),
        &evenly(
            QUARTER,
            StrikeTouch::Full,
            [TRIAD_OVER_LOW_ROOT, TRIAD, TRIAD_OVER_LOW_ROOT, TRIAD],
        ),
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::ShortBeatChords,
        (constants::SHORT_BEAT_CHORDS, texts::MSG_SHORT_BEAT_CHORDS),
        &[
            strike(ONE, EIGHTH, TRIAD_AND_OCTAVE),
            strike(TWO, EIGHTH, TRIAD_AND_OCTAVE),
            strike(THREE, EIGHTH, TRIAD_AND_OCTAVE),
            strike(FOUR, EIGHTH, TRIAD_AND_OCTAVE),
        ],
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::BoomChick,
        (constants::BOOM_CHICK, texts::MSG_BOOM_CHICK),
        &[
            strike(ONE, QUARTER, LOW_ROOT_ALONE),
            strike(TWO, EIGHTH, TRIAD),
            strike(THREE, QUARTER, LOW_FIFTH_ALONE),
            strike(FOUR, EIGHTH, TRIAD),
        ],
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::HammeredEighths,
        (constants::HAMMERED_EIGHTHS, texts::MSG_HAMMERED_EIGHTHS),
        &evenly(EIGHTH, StrikeTouch::Full, [TRIAD_AND_OCTAVE; EIGHTHS_IN_A_BAR]),
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::OomPah,
        (constants::OOM_PAH, texts::MSG_OOM_PAH),
        &[
            strike(ONE, EIGHTH, LOW_ROOT_ALONE),
            strike(ONE_AND, SIXTEENTH, TRIAD),
            strike(TWO_AND, SIXTEENTH, TRIAD),
            strike(THREE, EIGHTH, LOW_FIFTH_ALONE),
            strike(THREE_AND, SIXTEENTH, TRIAD),
            strike(FOUR_AND, SIXTEENTH, TRIAD),
        ],
    )
    .with_tones_of_key(),
    line(AccompanimentStyle::Ostinato, (constants::OSTINATO, texts::MSG_OSTINATO), &[])
        .repeating_first_bars(),
    chords(
        AccompanimentStyle::RockingBrokenChord,
        (constants::ROCKING_BROKEN_CHORD, texts::MSG_ROCKING_BROKEN_CHORD),
        &evenly(
            EIGHTH,
            StrikeTouch::Full,
            [
                LOWER_PAIR_OVER_LOW_ROOT,
                FIFTH_ALONE,
                LOWER_PAIR_OVER_LOW_FIFTH,
                FIFTH_ALONE,
                LOWER_PAIR,
                FIFTH_ALONE,
                LOWER_PAIR,
                FIFTH_ALONE,
            ],
        ),
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::ShellVoicing,
        (constants::SHELL_VOICING, texts::MSG_SHELL_VOICING),
        &[strike(ONE, WHOLE, SHELL)],
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::Stride,
        (constants::STRIDE, texts::MSG_STRIDE),
        &evenly(QUARTER, StrikeTouch::Full, [LOW_OCTAVE_ROOTS, TRIAD, LOW_OCTAVE_FIFTHS, TRIAD]),
    )
    .with_tones_of_key(),
    chords(
        AccompanimentStyle::ChordWholeNotes,
        (constants::CHORD_WHOLE_NOTES, MSG_RHYTHM_WHOLE_NOTES),
        &[strike(ONE, WHOLE, TRIAD)],
    ),
    chords(
        AccompanimentStyle::ChordHalfNotes,
        (constants::CHORD_HALF_NOTES, MSG_RHYTHM_HALF_NOTES),
        &[strike(ONE, HALF, TRIAD), plain(THREE, HALF, TRIAD)],
    ),
    chords(
        AccompanimentStyle::ChordHighWholeNotes,
        (constants::CHORD_HIGH_WHOLE_NOTES, MSG_RHYTHM_HIGH_WHOLE_NOTES),
        &[strike(ONE, WHOLE, HIGH_TRIAD)],
    ),
    chords(
        AccompanimentStyle::ChordQuarterNotes,
        (constants::CHORD_QUARTER_NOTES, MSG_RHYTHM_QUARTER_NOTES),
        &accented(QUARTER, 2, [TRIAD; QUARTERS_IN_A_BAR]),
    ),
    chords(
        AccompanimentStyle::ChordAccentedEighths,
        (constants::CHORD_ACCENTED_EIGHTHS, MSG_RHYTHM_ACCENTED_EIGHTHS),
        &[
            strike(ONE, EIGHTH, TRIAD),
            soft(ONE_AND, EIGHTH, TRIAD),
            plain(TWO, EIGHTH, TRIAD),
            soft(TWO_AND, EIGHTH, TRIAD),
            strike(THREE, EIGHTH, TRIAD),
            soft(THREE_AND, EIGHTH, TRIAD),
            plain(FOUR, EIGHTH, TRIAD),
            soft(FOUR_AND, EIGHTH, TRIAD),
        ],
    ),
    chords(
        AccompanimentStyle::ChordHighEighths,
        (constants::CHORD_HIGH_EIGHTHS, MSG_RHYTHM_HIGH_EIGHTHS),
        &accented(EIGHTH, 2, [HIGH_TRIAD; EIGHTHS_IN_A_BAR]),
    ),
    chords(
        AccompanimentStyle::Chord332,
        (constants::CHORD_3_3_2, MSG_RHYTHM_3_3_2),
        &[
            strike(ONE, DOTTED_QUARTER, TRIAD),
            plain(TWO_AND, QUARTER, TRIAD),
            plain(FOUR, QUARTER, TRIAD),
        ],
    ),
    chords(
        AccompanimentStyle::ChordAnticipated,
        (constants::CHORD_ANTICIPATED, MSG_RHYTHM_ANTICIPATED),
        &[strike(ONE, HALF, TRIAD), plain(THREE_AND, DOTTED_QUARTER, TRIAD)],
    ),
    chords(
        AccompanimentStyle::ChordBeat1,
        (constants::CHORD_BEAT_1, MSG_RHYTHM_BEAT_1),
        &[strike(ONE, EIGHTH, TRIAD)],
    ),
    chords(
        AccompanimentStyle::ChordOffbeatStabs,
        (constants::CHORD_OFFBEAT_STABS, MSG_TRAIT_OFFBEAT_STABS),
        &[
            plain(ONE_AND, EIGHTH, TRIAD),
            plain(TWO_AND, EIGHTH, TRIAD),
            plain(THREE_AND, EIGHTH, TRIAD),
            strike(FOUR_AND, EIGHTH, TRIAD),
        ],
    ),
    line(
        AccompanimentStyle::RiffSingleNotes,
        (constants::RIFF_SINGLE_NOTES, MSG_RHYTHM_SINGLE_NOTES),
        &[
            strike(ONE, EIGHTH, ROOT_ALONE),
            plain(ONE_AND, EIGHTH, OCTAVE_ALONE),
            plain(THREE_AND, EIGHTH, ROOT_ALONE),
            soft(FOUR, EIGHTH, THIRD_ALONE),
            plain(FOUR_AND, EIGHTH, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::RiffWithChordAnswer,
        (constants::RIFF_WITH_CHORD_ANSWER, MSG_RHYTHM_WITH_CHORD_ANSWER),
        &[
            strike(ONE, EIGHTH, ROOT_ALONE),
            plain(ONE_AND, EIGHTH, OCTAVE_ALONE),
            soft(TWO_AND, EIGHTH, ROOT_ALONE),
            plain(THREE_AND, EIGHTH, ROOT_ALONE),
            strike(FOUR_AND, EIGHTH, TRIAD),
        ],
    ),
    chords(
        AccompanimentStyle::TripletChords,
        (constants::TRIPLET_CHORDS, texts::MSG_TRIPLET_CHORDS),
        &triplets_on_the_backbeat(),
    )
    .on_grid(Subdivision::Triplets),
    chords(
        AccompanimentStyle::SixteenthStabs,
        (constants::SIXTEENTH_STABS, texts::MSG_SIXTEENTH_STABS),
        &[
            strike(ONE, SIXTEENTH, TRIAD),
            plain(ONE_AND + SIXTEENTH, SIXTEENTH, TRIAD),
            plain(TWO_AND, SIXTEENTH, TRIAD),
            strike(THREE, SIXTEENTH, TRIAD),
            plain(THREE_AND + SIXTEENTH, SIXTEENTH, TRIAD),
            plain(FOUR_AND, SIXTEENTH, TRIAD),
        ],
    )
    .on_grid(Subdivision::Sixteenths),
    chords(
        AccompanimentStyle::ChordAndEcho,
        (constants::CHORD_AND_ECHO, texts::MSG_CHORD_AND_ECHO),
        &[strike(ONE, HALF, TRIAD), soft(THREE_AND, DOTTED_QUARTER, TRIAD)],
    ),
    line(
        AccompanimentStyle::FifthsAndSixths,
        (constants::FIFTHS_AND_SIXTHS, texts::MSG_FIFTHS_AND_SIXTHS),
        &accented(
            EIGHTH,
            2,
            [
                ROOT_AND_FIFTH,
                ROOT_AND_FIFTH,
                ROOT_AND_SIXTH,
                ROOT_AND_SIXTH,
                ROOT_AND_FIFTH,
                ROOT_AND_FIFTH,
                ROOT_AND_SIXTH,
                ROOT_AND_SIXTH,
            ],
        ),
    ),
    line(
        AccompanimentStyle::OctaveWalk,
        (constants::OCTAVE_WALK, texts::MSG_OCTAVE_WALK),
        &accented(
            EIGHTH,
            2,
            [
                ROOT_ALONE,
                OCTAVE_ALONE,
                THIRD_ALONE,
                TENTH_ALONE,
                FIFTH_ALONE,
                HIGH_FIFTH_ALONE,
                SIXTH_ALONE,
                HIGH_SIXTH_ALONE,
                SEVENTH_ALONE,
                HIGH_SEVENTH_ALONE,
                SIXTH_ALONE,
                HIGH_SIXTH_ALONE,
                FIFTH_ALONE,
                HIGH_FIFTH_ALONE,
                THIRD_ALONE,
                TENTH_ALONE,
            ],
        ),
    )
    .over_bars(2)
    .starting_with_chord(),
    chords(
        AccompanimentStyle::Charleston,
        (constants::CHARLESTON, texts::MSG_CHARLESTON),
        &[strike(ONE, DOTTED_QUARTER, TRIAD), plain(TWO_AND, EIGHTH, TRIAD)],
    ),
    chords(
        AccompanimentStyle::WideArpeggio,
        (constants::WIDE_ARPEGGIO, texts::MSG_WIDE_ARPEGGIO),
        &accented(
            TRIPLET,
            NOTES_OF_A_WIDE_ARPEGGIO,
            [
                ROOT_ALONE,
                FIFTH_ALONE,
                OCTAVE_ALONE,
                TENTH_ALONE,
                OCTAVE_ALONE,
                FIFTH_ALONE,
                ROOT_ALONE,
                FIFTH_ALONE,
                OCTAVE_ALONE,
                TENTH_ALONE,
                OCTAVE_ALONE,
                FIFTH_ALONE,
            ],
        ),
    )
    .on_grid(Subdivision::Triplets),
    chords(
        AccompanimentStyle::SplitHands,
        (constants::SPLIT_HANDS, texts::MSG_SPLIT_HANDS),
        &[
            strike(ONE, DOTTED_QUARTER, TRIAD_OVER_LOW_ROOT),
            plain(TWO_AND, EIGHTH, TRIAD),
            strike(THREE, QUARTER, LOW_ROOT_ALONE),
            plain(FOUR, QUARTER, TRIAD),
        ],
    ),
    chords(
        AccompanimentStyle::LowBeatsHighOffbeats,
        (constants::LOW_BEATS_HIGH_OFFBEATS, texts::MSG_LOW_BEATS_HIGH_OFFBEATS),
        &[
            soft(ONE, SIXTEENTH, LOWER_PAIR),
            strike(ONE_AND, SIXTEENTH, HIGH_TRIAD),
            soft(TWO, SIXTEENTH, LOWER_PAIR),
            strike(TWO_AND, SIXTEENTH, HIGH_TRIAD),
            soft(THREE, SIXTEENTH, LOWER_PAIR),
            strike(THREE_AND, SIXTEENTH, HIGH_TRIAD),
            soft(FOUR, SIXTEENTH, LOWER_PAIR),
            strike(FOUR_AND, SIXTEENTH, HIGH_TRIAD),
        ],
    ),
    chords(
        AccompanimentStyle::FourthToThird,
        (constants::FOURTH_TO_THIRD, texts::MSG_FOURTH_TO_THIRD),
        &[strike(ONE, HALF, FOURTH_CHORD), plain(THREE, HALF, TRIAD)],
    ),
    chords(
        AccompanimentStyle::NeighborChord,
        (constants::NEIGHBOR_CHORD, texts::MSG_NEIGHBOR_CHORD),
        &[
            strike(ONE, DOTTED_QUARTER, TRIAD_OVER_LOW_ROOT),
            plain(TWO_AND, DOTTED_QUARTER, NEIGHBOR_OVER_LOW_ROOT),
            plain(FOUR, QUARTER, TRIAD_OVER_LOW_ROOT),
        ],
    ),
    chords(
        AccompanimentStyle::FunkStabs,
        (constants::FUNK_STABS, texts::MSG_FUNK_STABS),
        &[
            strike(ONE, SIXTEENTH, THIRD_AND_SEVENTH),
            plain(TWO_AND + SIXTEENTH, SIXTEENTH, THIRD_AND_SEVENTH),
            plain(THREE_AND, SIXTEENTH, THIRD_AND_SEVENTH),
        ],
    )
    .on_grid(Subdivision::Sixteenths),
    chords(
        AccompanimentStyle::RollingSixteenths,
        (constants::ROLLING_SIXTEENTHS, texts::MSG_ROLLING_SIXTEENTHS),
        &accented(
            SIXTEENTH,
            4,
            [
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
            ],
        ),
    )
    .on_grid(Subdivision::Sixteenths),
];

const fn triplets_on_the_backbeat() -> [FigureStrike; TRIPLETS_IN_A_BAR] {
    let triads: [&'static [FigureTone]; TRIPLETS_IN_A_BAR] = [TRIAD; TRIPLETS_IN_A_BAR];
    let mut strikes = evenly(TRIPLET, StrikeTouch::Plain, triads);
    strikes[BEAT_2_TRIPLET] = strikes[BEAT_2_TRIPLET].touched(StrikeTouch::Full);
    strikes[BEAT_4_TRIPLET] = strikes[BEAT_4_TRIPLET].touched(StrikeTouch::Full);
    strikes
}
