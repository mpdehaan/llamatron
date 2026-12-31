// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The figures for a bass.

use llamatron_strings::rhythms::{
    MSG_RHYTHM_3_3_2, MSG_RHYTHM_ACCENTED_EIGHTHS, MSG_RHYTHM_ASCENDING_QUARTERS,
    MSG_RHYTHM_DESCENDING_QUARTERS, MSG_RHYTHM_DOTTED_QUARTERS, MSG_RHYTHM_EIGHTHS_UP_AND_DOWN,
    MSG_RHYTHM_EIGHTHS_WITH_OCTAVE, MSG_RHYTHM_EVEN_OCTAVES, MSG_RHYTHM_HALF_NOTES,
    MSG_RHYTHM_QUARTER_NOTES, MSG_RHYTHM_RISING_TO_OCTAVE, MSG_RHYTHM_ROOT_FIFTH_SIXTH,
    MSG_RHYTHM_UP_TO_FIFTH, MSG_RHYTHM_UP_TO_OCTAVE, MSG_RHYTHM_WHOLE_NOTES,
    MSG_RHYTHM_WITH_PICKUPS, MSG_TRAIT_ANTICIPATED_BASS, MSG_TRAIT_BALLAD, MSG_TRAIT_FUNK,
    MSG_TRAIT_LOCKED_TO_KICK,
};

use crate::file::constants::file_format::AccompanimentStyle;
use crate::objects::choices::figure::{LeadIn, Subdivision};
use crate::objects::generators::figures::voices::{
    accented, evenly, plain, soft, strike, StrikeTouch, BAR, DOTTED_QUARTER, EIGHTH, FIFTH_ALONE,
    FOUR, FOUR_AND, HALF, LOW_FIFTH_ALONE, LOW_ROOT_ALONE, OCTAVE_ALONE, ONE, ONE_AND, QUARTER,
    REST, ROOT_ALONE, SEVENTH_ALONE, SIXTEENTH, SIXTH_ALONE, THIRD_ALONE, THREE, THREE_AND,
    TRIPLET, TWO, TWO_AND, WHOLE,
};
use crate::objects::generators::figures::{constants, line, texts, StyleFigure};

const QUARTERS_IN_A_BAR: usize = 4;
const EIGHTHS_IN_A_BAR: usize = 8;
const SIXTEENTHS_IN_A_BAR: usize = 16;
const TWO_TRIPLETS: i64 = 2 * TRIPLET;

pub(super) const FIGURES: &[StyleFigure] = &[
    line(
        AccompanimentStyle::OctaveBass,
        (constants::OCTAVE_BASS, texts::MSG_OCTAVE_BASS),
        &[
            strike(ONE, EIGHTH, ROOT_ALONE),
            strike(ONE_AND, SIXTEENTH, OCTAVE_ALONE),
            strike(TWO, EIGHTH, ROOT_ALONE),
            strike(TWO_AND, SIXTEENTH, OCTAVE_ALONE),
            strike(THREE, EIGHTH, ROOT_ALONE),
            strike(THREE_AND, SIXTEENTH, OCTAVE_ALONE),
            strike(FOUR, EIGHTH, ROOT_ALONE),
            strike(FOUR_AND, SIXTEENTH, OCTAVE_ALONE),
        ],
    )
    .with_tones_of_key(),
    line(
        AccompanimentStyle::PumpingEighths,
        (constants::PUMPING_EIGHTHS, texts::MSG_PUMPING_EIGHTHS),
        &evenly(EIGHTH, StrikeTouch::Full, [ROOT_ALONE; EIGHTHS_IN_A_BAR]),
    )
    .with_tones_of_key()
    .leading_in(LeadIn::HalfStep, EIGHTH),
    line(
        AccompanimentStyle::TwoFeel,
        (constants::TWO_FEEL, texts::MSG_TWO_FEEL),
        &[strike(ONE, HALF, ROOT_ALONE), strike(THREE, HALF, LOW_FIFTH_ALONE)],
    )
    .with_tones_of_key()
    .leading_in(LeadIn::HalfStep, QUARTER),
    line(
        AccompanimentStyle::WalkingBass,
        (constants::WALKING_BASS, texts::MSG_WALKING_BASS),
        &evenly(QUARTER, StrikeTouch::Full, [ROOT_ALONE, THIRD_ALONE, FIFTH_ALONE, SIXTH_ALONE]),
    )
    .with_tones_of_key()
    .leading_in(LeadIn::HalfStep, QUARTER),
    line(
        AccompanimentStyle::BassWholeNotes,
        (constants::BASS_WHOLE_NOTES, MSG_RHYTHM_WHOLE_NOTES),
        &[strike(ONE, WHOLE, ROOT_ALONE)],
    ),
    line(
        AccompanimentStyle::BassHalfNotes,
        (constants::BASS_HALF_NOTES, MSG_RHYTHM_HALF_NOTES),
        &[strike(ONE, HALF, ROOT_ALONE), plain(THREE, HALF, FIFTH_ALONE)],
    ),
    line(
        AccompanimentStyle::BassDottedQuarters,
        (constants::BASS_DOTTED_QUARTERS, MSG_RHYTHM_DOTTED_QUARTERS),
        &[strike(ONE, DOTTED_QUARTER, ROOT_ALONE), plain(THREE, DOTTED_QUARTER, FIFTH_ALONE)],
    ),
    line(
        AccompanimentStyle::BassWithPickups,
        (constants::BASS_WITH_PICKUPS, MSG_RHYTHM_WITH_PICKUPS),
        &[
            strike(ONE, DOTTED_QUARTER, ROOT_ALONE),
            soft(TWO_AND, EIGHTH, ROOT_ALONE),
            plain(THREE, DOTTED_QUARTER, FIFTH_ALONE),
            soft(FOUR_AND, EIGHTH, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassRisingToOctave,
        (constants::BASS_RISING_TO_OCTAVE, MSG_RHYTHM_RISING_TO_OCTAVE),
        &[
            strike(ONE, DOTTED_QUARTER, ROOT_ALONE),
            soft(TWO_AND, EIGHTH, ROOT_ALONE),
            plain(THREE, QUARTER, FIFTH_ALONE),
            soft(FOUR, EIGHTH, FIFTH_ALONE),
            strike(FOUR_AND, EIGHTH, OCTAVE_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassRootFifthSixth,
        (constants::BASS_ROOT_FIFTH_SIXTH, MSG_RHYTHM_ROOT_FIFTH_SIXTH),
        &[
            strike(ONE, DOTTED_QUARTER, ROOT_ALONE),
            soft(TWO_AND, EIGHTH, ROOT_ALONE),
            plain(THREE, QUARTER, FIFTH_ALONE),
            plain(FOUR, EIGHTH, SIXTH_ALONE),
            soft(FOUR_AND, EIGHTH, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassQuarterNotes,
        (constants::BASS_QUARTER_NOTES, MSG_RHYTHM_QUARTER_NOTES),
        &accented(QUARTER, 2, [ROOT_ALONE; QUARTERS_IN_A_BAR]),
    ),
    line(
        AccompanimentStyle::BassAscendingQuarters,
        (constants::BASS_ASCENDING_QUARTERS, MSG_RHYTHM_ASCENDING_QUARTERS),
        &accented(QUARTER, 2, [ROOT_ALONE, THIRD_ALONE, FIFTH_ALONE, SIXTH_ALONE]),
    ),
    line(
        AccompanimentStyle::BassDescendingQuarters,
        (constants::BASS_DESCENDING_QUARTERS, MSG_RHYTHM_DESCENDING_QUARTERS),
        &accented(
            QUARTER,
            QUARTERS_IN_A_BAR,
            [OCTAVE_ALONE, SEVENTH_ALONE, SIXTH_ALONE, FIFTH_ALONE],
        ),
    ),
    line(
        AccompanimentStyle::BassAccentedEighths,
        (constants::BASS_ACCENTED_EIGHTHS, MSG_RHYTHM_ACCENTED_EIGHTHS),
        &accented(EIGHTH, 4, [ROOT_ALONE; EIGHTHS_IN_A_BAR]),
    ),
    line(
        AccompanimentStyle::BassEighthsWithOctave,
        (constants::BASS_EIGHTHS_WITH_OCTAVE, MSG_RHYTHM_EIGHTHS_WITH_OCTAVE),
        &[
            strike(ONE, EIGHTH, ROOT_ALONE),
            plain(ONE_AND, EIGHTH, ROOT_ALONE),
            plain(TWO, EIGHTH, ROOT_ALONE),
            plain(TWO_AND, EIGHTH, ROOT_ALONE),
            strike(THREE, EIGHTH, ROOT_ALONE),
            plain(THREE_AND, EIGHTH, ROOT_ALONE),
            strike(FOUR, EIGHTH, OCTAVE_ALONE),
            plain(FOUR_AND, EIGHTH, ROOT_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassEvenOctaves,
        (constants::BASS_EVEN_OCTAVES, MSG_RHYTHM_EVEN_OCTAVES),
        &accented(
            EIGHTH,
            4,
            [
                ROOT_ALONE,
                OCTAVE_ALONE,
                ROOT_ALONE,
                OCTAVE_ALONE,
                ROOT_ALONE,
                OCTAVE_ALONE,
                ROOT_ALONE,
                OCTAVE_ALONE,
            ],
        ),
    ),
    line(
        AccompanimentStyle::BassEighthsUpAndDown,
        (constants::BASS_EIGHTHS_UP_AND_DOWN, MSG_RHYTHM_EIGHTHS_UP_AND_DOWN),
        &accented(
            EIGHTH,
            4,
            [
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                SIXTH_ALONE,
                OCTAVE_ALONE,
                SIXTH_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
            ],
        ),
    ),
    line(
        AccompanimentStyle::BassUpToFifth,
        (constants::BASS_UP_TO_FIFTH, MSG_RHYTHM_UP_TO_FIFTH),
        &[
            strike(ONE, QUARTER, ROOT_ALONE),
            soft(TWO, EIGHTH, ROOT_ALONE),
            plain(TWO_AND, EIGHTH, THIRD_ALONE),
            strike(THREE, QUARTER, FIFTH_ALONE),
            plain(FOUR, EIGHTH, SIXTH_ALONE),
            soft(FOUR_AND, EIGHTH, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassUpToOctave,
        (constants::BASS_UP_TO_OCTAVE, MSG_RHYTHM_UP_TO_OCTAVE),
        &[
            strike(ONE, QUARTER, ROOT_ALONE),
            plain(TWO, EIGHTH, FIFTH_ALONE),
            plain(TWO_AND, EIGHTH, SIXTH_ALONE),
            strike(THREE, QUARTER, OCTAVE_ALONE),
            plain(FOUR, EIGHTH, SIXTH_ALONE),
            soft(FOUR_AND, EIGHTH, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassLockedToKick,
        (constants::BASS_LOCKED_TO_KICK, MSG_TRAIT_LOCKED_TO_KICK),
        &[
            strike(ONE, DOTTED_QUARTER, ROOT_ALONE),
            plain(TWO_AND, EIGHTH, ROOT_ALONE),
            plain(THREE, HALF, ROOT_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassFunk,
        (constants::BASS_FUNK, MSG_TRAIT_FUNK),
        &[
            strike(ONE, EIGHTH, ROOT_ALONE),
            plain(TWO_AND, EIGHTH, ROOT_ALONE),
            plain(THREE, EIGHTH, OCTAVE_ALONE),
            soft(FOUR_AND, EIGHTH, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassBallad,
        (constants::BASS_BALLAD, MSG_TRAIT_BALLAD),
        &[
            strike(ONE, HALF, ROOT_ALONE),
            plain(THREE, QUARTER, ROOT_ALONE),
            soft(FOUR, EIGHTH, THIRD_ALONE),
            plain(FOUR_AND, EIGHTH, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::AnticipatedBass,
        (constants::ANTICIPATED_BASS, MSG_TRAIT_ANTICIPATED_BASS),
        &[strike(TWO_AND, DOTTED_QUARTER, FIFTH_ALONE), plain(FOUR, QUARTER, OCTAVE_ALONE)],
    ),
    line(
        AccompanimentStyle::BassSixteenths,
        (constants::BASS_SIXTEENTHS, texts::MSG_SIXTEENTHS),
        &accented(SIXTEENTH, 4, [ROOT_ALONE; SIXTEENTHS_IN_A_BAR]),
    )
    .on_grid(Subdivision::Sixteenths),
    line(
        AccompanimentStyle::BassSixteenthsWithOctaves,
        (constants::BASS_SIXTEENTHS_WITH_OCTAVES, texts::MSG_SIXTEENTHS_WITH_OCTAVES),
        &accented(
            SIXTEENTH,
            4,
            [
                ROOT_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                OCTAVE_ALONE,
                OCTAVE_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                ROOT_ALONE,
                OCTAVE_ALONE,
                OCTAVE_ALONE,
            ],
        ),
    )
    .on_grid(Subdivision::Sixteenths),
    line(
        AccompanimentStyle::BassGallop,
        (constants::BASS_GALLOP, texts::MSG_GALLOP),
        &[
            strike(ONE, EIGHTH, ROOT_ALONE),
            plain(ONE_AND, SIXTEENTH, ROOT_ALONE),
            plain(ONE_AND + SIXTEENTH, SIXTEENTH, ROOT_ALONE),
            strike(TWO, EIGHTH, ROOT_ALONE),
            plain(TWO_AND, SIXTEENTH, ROOT_ALONE),
            plain(TWO_AND + SIXTEENTH, SIXTEENTH, ROOT_ALONE),
            strike(THREE, EIGHTH, ROOT_ALONE),
            plain(THREE_AND, SIXTEENTH, ROOT_ALONE),
            plain(THREE_AND + SIXTEENTH, SIXTEENTH, ROOT_ALONE),
            strike(FOUR, EIGHTH, ROOT_ALONE),
            plain(FOUR_AND, SIXTEENTH, ROOT_ALONE),
            plain(FOUR_AND + SIXTEENTH, SIXTEENTH, ROOT_ALONE),
        ],
    )
    .on_grid(Subdivision::Sixteenths),
    line(
        AccompanimentStyle::BassOffbeatEighths,
        (constants::BASS_OFFBEAT_EIGHTHS, texts::MSG_OFFBEAT_EIGHTHS),
        &[
            strike(ONE_AND, SIXTEENTH, ROOT_ALONE),
            strike(TWO_AND, SIXTEENTH, ROOT_ALONE),
            strike(THREE_AND, SIXTEENTH, ROOT_ALONE),
            strike(FOUR_AND, SIXTEENTH, ROOT_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::BassAfterKick,
        (constants::BASS_AFTER_KICK, texts::MSG_AFTER_KICK),
        &evenly(
            SIXTEENTH,
            StrikeTouch::Full,
            [
                REST, ROOT_ALONE, ROOT_ALONE, ROOT_ALONE, REST, ROOT_ALONE, ROOT_ALONE, ROOT_ALONE,
                REST, ROOT_ALONE, ROOT_ALONE, ROOT_ALONE, REST, ROOT_ALONE, ROOT_ALONE, ROOT_ALONE,
            ],
        ),
    )
    .on_grid(Subdivision::Sixteenths),
    line(
        AccompanimentStyle::BassLowWholeNotes,
        (constants::BASS_LOW_WHOLE_NOTES, texts::MSG_LOW_WHOLE_NOTES),
        &[strike(ONE, WHOLE, LOW_ROOT_ALONE)],
    ),
    line(
        AccompanimentStyle::Bass332,
        (constants::BASS_3_3_2, MSG_RHYTHM_3_3_2),
        &[
            strike(ONE, DOTTED_QUARTER, ROOT_ALONE),
            strike(TWO_AND, DOTTED_QUARTER, FIFTH_ALONE),
            strike(FOUR, QUARTER, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::TwoBarWalk,
        (constants::TWO_BAR_WALK, texts::MSG_TWO_BAR_WALK),
        &accented(
            QUARTER,
            2,
            [
                ROOT_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                SIXTH_ALONE,
                SEVENTH_ALONE,
                SIXTH_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
            ],
        ),
    )
    .over_bars(2)
    .starting_with_chord(),
    line(
        AccompanimentStyle::TwoBarWalkInEighths,
        (constants::TWO_BAR_WALK_IN_EIGHTHS, texts::MSG_TWO_BAR_WALK_IN_EIGHTHS),
        &accented(
            EIGHTH,
            2,
            [
                ROOT_ALONE,
                ROOT_ALONE,
                THIRD_ALONE,
                THIRD_ALONE,
                FIFTH_ALONE,
                FIFTH_ALONE,
                SIXTH_ALONE,
                SIXTH_ALONE,
                SEVENTH_ALONE,
                SEVENTH_ALONE,
                SIXTH_ALONE,
                SIXTH_ALONE,
                FIFTH_ALONE,
                FIFTH_ALONE,
                THIRD_ALONE,
                THIRD_ALONE,
            ],
        ),
    )
    .over_bars(2)
    .starting_with_chord(),
    line(
        AccompanimentStyle::TripletWalk,
        (constants::TRIPLET_WALK, texts::MSG_TRIPLET_WALK),
        &[
            strike(ONE, TWO_TRIPLETS, ROOT_ALONE),
            soft(ONE + TWO_TRIPLETS, TRIPLET, ROOT_ALONE),
            plain(TWO, TWO_TRIPLETS, THIRD_ALONE),
            soft(TWO + TWO_TRIPLETS, TRIPLET, THIRD_ALONE),
            strike(THREE, TWO_TRIPLETS, FIFTH_ALONE),
            soft(THREE + TWO_TRIPLETS, TRIPLET, FIFTH_ALONE),
            plain(FOUR, TWO_TRIPLETS, SIXTH_ALONE),
            soft(FOUR + TWO_TRIPLETS, TRIPLET, SIXTH_ALONE),
        ],
    )
    .on_grid(Subdivision::Triplets),
    line(
        AccompanimentStyle::RootsWithRuns,
        (constants::ROOTS_WITH_RUNS, texts::MSG_ROOTS_WITH_RUNS),
        &[strike(ONE, WHOLE, ROOT_ALONE)],
    )
    .leading_in(LeadIn::Run, EIGHTH),
    line(
        AccompanimentStyle::RunInBar4,
        (constants::RUN_IN_BAR_4, texts::MSG_RUN_IN_BAR_4),
        &[
            strike(ONE, HALF, ROOT_ALONE),
            plain(THREE, HALF, FIFTH_ALONE),
            strike(BAR + ONE, HALF, ROOT_ALONE),
            plain(BAR + THREE, HALF, FIFTH_ALONE),
            strike(2 * BAR + ONE, HALF, ROOT_ALONE),
            plain(2 * BAR + THREE, HALF, FIFTH_ALONE),
            strike(3 * BAR + ONE, QUARTER, ROOT_ALONE),
            plain(3 * BAR + TWO, QUARTER, THIRD_ALONE),
            strike(3 * BAR + THREE, QUARTER, FIFTH_ALONE),
            plain(3 * BAR + FOUR, QUARTER, SIXTH_ALONE),
        ],
    )
    .over_bars(4),
    line(
        AccompanimentStyle::OctaveRiff,
        (constants::OCTAVE_RIFF, texts::MSG_OCTAVE_RIFF),
        &[
            strike(ONE, DOTTED_QUARTER, ROOT_ALONE),
            plain(TWO_AND, EIGHTH, OCTAVE_ALONE),
            strike(THREE, QUARTER, SEVENTH_ALONE),
            plain(FOUR, QUARTER, FIFTH_ALONE),
        ],
    ),
    line(
        AccompanimentStyle::TwoBarFunk,
        (constants::TWO_BAR_FUNK, texts::MSG_TWO_BAR_FUNK),
        &[
            strike(ONE, QUARTER, ROOT_ALONE),
            plain(THREE_AND + SIXTEENTH, SIXTEENTH, OCTAVE_ALONE),
            plain(FOUR, EIGHTH, SEVENTH_ALONE),
            plain(FOUR_AND, EIGHTH, FIFTH_ALONE),
            strike(BAR + ONE, QUARTER, ROOT_ALONE),
            soft(BAR + TWO_AND, SIXTEENTH, ROOT_ALONE),
            soft(BAR + THREE + SIXTEENTH, SIXTEENTH, ROOT_ALONE),
            plain(BAR + THREE_AND, EIGHTH, OCTAVE_ALONE),
            plain(BAR + FOUR_AND, EIGHTH, FIFTH_ALONE),
        ],
    )
    .on_grid(Subdivision::Sixteenths)
    .over_bars(2),
];
