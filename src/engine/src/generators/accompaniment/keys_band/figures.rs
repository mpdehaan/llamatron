// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What each keys/band style plays over a chord, as data: a table of strikes over a bar of four beats, each strike the
//! eighth it starts on, how long it lasts and which of the chord's tones it sounds, or the clip's first bar repeated.
//! The rhythms and degrees are the music theory notes' catalog of accompaniment styles.

use llamatron_model::file::constants::file_format::AccompanimentStyle;

/// A figure's lengths, in sixteenths.
pub(super) const SIXTEENTH: i64 = 1;
pub(super) const EIGHTH: i64 = 2;
pub(super) const QUARTER: i64 = 4;
pub(super) const HALF: i64 = 8;
pub(super) const WHOLE: i64 = 16;

/// The eighths of a bar of four beats, counted as players count them.
pub(super) const ONE: i64 = 0;
pub(super) const ONE_AND: i64 = 1;
pub(super) const TWO: i64 = 2;
pub(super) const TWO_AND: i64 = 3;
pub(super) const THREE: i64 = 4;
pub(super) const THREE_AND: i64 = 5;
pub(super) const FOUR: i64 = 6;
pub(super) const FOUR_AND: i64 = 7;

/// Which of a chord's tones a figure plays.
#[derive(Clone, Copy, Debug)]
pub(super) enum ChordTone {
    Root,
    Third,
    Fifth,
    Sixth,
    Seventh,
}

/// A tone of the chord and how many octaves above or below the chord's own root it sounds.
#[derive(Clone, Copy, Debug)]
pub(super) struct FigureTone {
    pub(crate) tone: ChordTone,
    pub(crate) octaves: i64,
}

const ROOT: FigureTone = FigureTone { tone: ChordTone::Root, octaves: 0 };
const THIRD: FigureTone = FigureTone { tone: ChordTone::Third, octaves: 0 };
const FIFTH: FigureTone = FigureTone { tone: ChordTone::Fifth, octaves: 0 };
const SIXTH: FigureTone = FigureTone { tone: ChordTone::Sixth, octaves: 0 };
const SEVENTH: FigureTone = FigureTone { tone: ChordTone::Seventh, octaves: 0 };
const OCTAVE: FigureTone = FigureTone { tone: ChordTone::Root, octaves: 1 };
const TENTH: FigureTone = FigureTone { tone: ChordTone::Third, octaves: 1 };
const LOW_ROOT: FigureTone = FigureTone { tone: ChordTone::Root, octaves: -1 };
const LOW_FIFTH: FigureTone = FigureTone { tone: ChordTone::Fifth, octaves: -1 };
const LOWEST_ROOT: FigureTone = FigureTone { tone: ChordTone::Root, octaves: -2 };
const LOWEST_FIFTH: FigureTone = FigureTone { tone: ChordTone::Fifth, octaves: -2 };

/// The groups of voices the figures strike together.
const TRIAD: &[FigureTone] = &[ROOT, THIRD, FIFTH];
const TRIAD_AND_OCTAVE: &[FigureTone] = &[ROOT, THIRD, FIFTH, OCTAVE];
const TRIAD_OVER_LOW_ROOT: &[FigureTone] = &[LOW_ROOT, ROOT, THIRD, FIFTH];
const LOWER_PAIR: &[FigureTone] = &[ROOT, THIRD];
const LOWER_PAIR_OVER_LOW_ROOT: &[FigureTone] = &[LOW_ROOT, ROOT, THIRD];
const LOWER_PAIR_OVER_LOW_FIFTH: &[FigureTone] = &[LOW_FIFTH, ROOT, THIRD];
const LOW_OCTAVE_ROOTS: &[FigureTone] = &[LOWEST_ROOT, LOW_ROOT];
const LOW_OCTAVE_FIFTHS: &[FigureTone] = &[LOWEST_FIFTH, LOW_FIFTH];
const SHELL: &[FigureTone] = &[ROOT, THIRD, SEVENTH];

/// The single voices the broken-chord figures play.
const ROOT_ALONE: &[FigureTone] = &[ROOT];
const THIRD_ALONE: &[FigureTone] = &[THIRD];
const FIFTH_ALONE: &[FigureTone] = &[FIFTH];
const SIXTH_ALONE: &[FigureTone] = &[SIXTH];
const OCTAVE_ALONE: &[FigureTone] = &[OCTAVE];
const TENTH_ALONE: &[FigureTone] = &[TENTH];
const LOW_ROOT_ALONE: &[FigureTone] = &[LOW_ROOT];
const LOW_FIFTH_ALONE: &[FigureTone] = &[LOW_FIFTH];

/// One strike of a figure: the eighth of the bar it starts on, how many sixteenths it lasts, and the voices struck.
#[derive(Debug)]
pub(super) struct FigureHit {
    pub(crate) at: i64,
    pub(crate) lasts: i64,
    pub(crate) voices: &'static [FigureTone],
}

/// A style's strikes over a bar of four beats, and how many sixteenths the approach to the next chord's root lasts
/// at the end of each chord, for a style that approaches it.
#[derive(Debug)]
pub(super) struct BarFigure {
    pub(crate) strikes: &'static [FigureHit],
    pub(crate) approach: Option<i64>,
}

/// What a style plays over each chord: its strikes, or the clip's first bar.
#[derive(Debug)]
pub(super) enum StyleFigure {
    Strikes(&'static BarFigure),
    FirstBar,
}

/// The eighths of a bar of four beats.
pub(super) const EIGHTHS_IN_A_BAR: usize = 8;

/// A strike on each eighth of the bar, each an eighth long.
const fn eighths_of(
    voices: [&'static [FigureTone]; EIGHTHS_IN_A_BAR],
) -> [FigureHit; EIGHTHS_IN_A_BAR] {
    let [one, one_and, two, two_and, three, three_and, four, four_and] = voices;
    [
        strike(ONE, EIGHTH, one),
        strike(ONE_AND, EIGHTH, one_and),
        strike(TWO, EIGHTH, two),
        strike(TWO_AND, EIGHTH, two_and),
        strike(THREE, EIGHTH, three),
        strike(THREE_AND, EIGHTH, three_and),
        strike(FOUR, EIGHTH, four),
        strike(FOUR_AND, EIGHTH, four_and),
    ]
}

/// A strike of voices on an eighth of the bar, lasting some sixteenths.
const fn strike(at: i64, lasts: i64, voices: &'static [FigureTone]) -> FigureHit {
    FigureHit { at, lasts, voices }
}

/// Lowest, highest, middle, highest of the close triad, in eighths (catalog: the starting eight, 149).
const ALBERTI_BASS: BarFigure = BarFigure {
    strikes: &eighths_of([
        ROOT_ALONE,
        FIFTH_ALONE,
        THIRD_ALONE,
        FIFTH_ALONE,
        ROOT_ALONE,
        FIFTH_ALONE,
        THIRD_ALONE,
        FIFTH_ALONE,
    ]),
    approach: None,
};

/// The chord's notes rising, root to octave, in eighths.
const ARPEGGIO_UP: BarFigure = BarFigure {
    strikes: &eighths_of([
        ROOT_ALONE,
        THIRD_ALONE,
        FIFTH_ALONE,
        OCTAVE_ALONE,
        ROOT_ALONE,
        THIRD_ALONE,
        FIFTH_ALONE,
        OCTAVE_ALONE,
    ]),
    approach: None,
};

/// The chord's notes falling, octave to root, in eighths.
const ARPEGGIO_DOWN: BarFigure = BarFigure {
    strikes: &eighths_of([
        OCTAVE_ALONE,
        FIFTH_ALONE,
        THIRD_ALONE,
        ROOT_ALONE,
        OCTAVE_ALONE,
        FIFTH_ALONE,
        THIRD_ALONE,
        ROOT_ALONE,
    ]),
    approach: None,
};

/// The chord's notes rising to the tenth and falling back, in eighths.
const ARPEGGIO_UP_AND_DOWN: BarFigure = BarFigure {
    strikes: &eighths_of([
        ROOT_ALONE,
        THIRD_ALONE,
        FIFTH_ALONE,
        OCTAVE_ALONE,
        TENTH_ALONE,
        OCTAVE_ALONE,
        FIFTH_ALONE,
        THIRD_ALONE,
    ]),
    approach: None,
};

/// A close triad on every quarter, legato, the root an octave down with it on 1 and 3 (catalog 12).
const QUARTER_NOTE_CHORDS: BarFigure = BarFigure {
    strikes: &[
        strike(ONE, QUARTER, TRIAD_OVER_LOW_ROOT),
        strike(TWO, QUARTER, TRIAD),
        strike(THREE, QUARTER, TRIAD_OVER_LOW_ROOT),
        strike(FOUR, QUARTER, TRIAD),
    ],
    approach: None,
};

/// The triad with its octave struck together on every beat, an eighth long.
const SHORT_BEAT_CHORDS: BarFigure = BarFigure {
    strikes: &[
        strike(ONE, EIGHTH, TRIAD_AND_OCTAVE),
        strike(TWO, EIGHTH, TRIAD_AND_OCTAVE),
        strike(THREE, EIGHTH, TRIAD_AND_OCTAVE),
        strike(FOUR, EIGHTH, TRIAD_AND_OCTAVE),
    ],
    approach: None,
};

/// The low root on 1, the triad on 2, the low fifth on 3, the triad on 4.
const BOOM_CHICK: BarFigure = BarFigure {
    strikes: &[
        strike(ONE, QUARTER, LOW_ROOT_ALONE),
        strike(TWO, EIGHTH, TRIAD),
        strike(THREE, QUARTER, LOW_FIFTH_ALONE),
        strike(FOUR, EIGHTH, TRIAD),
    ],
    approach: None,
};

/// The triad with the root doubled on top, struck again on every eighth (catalog 13).
const HAMMERED_EIGHTHS: BarFigure =
    BarFigure { strikes: &eighths_of([TRIAD_AND_OCTAVE; EIGHTHS_IN_A_BAR]), approach: None };

/// The low root on 1 and the low fifth on 3, a short triad on every offbeat (catalog 4).
const OOM_PAH: BarFigure = BarFigure {
    strikes: &[
        strike(ONE, EIGHTH, LOW_ROOT_ALONE),
        strike(ONE_AND, SIXTEENTH, TRIAD),
        strike(TWO_AND, SIXTEENTH, TRIAD),
        strike(THREE, EIGHTH, LOW_FIFTH_ALONE),
        strike(THREE_AND, SIXTEENTH, TRIAD),
        strike(FOUR_AND, SIXTEENTH, TRIAD),
    ],
    approach: None,
};

/// The triad's lower two notes together, then its top note, in eighths, over a left hand of root, fifth and octave
/// on the first two beats (catalog 119).
const ROCKING_BROKEN_CHORD: BarFigure = BarFigure {
    strikes: &[
        strike(ONE, EIGHTH, LOWER_PAIR_OVER_LOW_ROOT),
        strike(ONE_AND, EIGHTH, FIFTH_ALONE),
        strike(TWO, EIGHTH, LOWER_PAIR_OVER_LOW_FIFTH),
        strike(TWO_AND, EIGHTH, FIFTH_ALONE),
        strike(THREE, EIGHTH, LOWER_PAIR),
        strike(THREE_AND, EIGHTH, FIFTH_ALONE),
        strike(FOUR, EIGHTH, LOWER_PAIR),
        strike(FOUR_AND, EIGHTH, FIFTH_ALONE),
    ],
    approach: None,
};

/// Root, third and the key's seventh, struck once a bar and held.
const SHELL_VOICING: BarFigure =
    BarFigure { strikes: &[strike(ONE, WHOLE, SHELL)], approach: None };

/// Low roots in octaves on 1, the triad on 2, low fifths in octaves on 3, the triad on 4, straight.
const STRIDE: BarFigure = BarFigure {
    strikes: &[
        strike(ONE, QUARTER, LOW_OCTAVE_ROOTS),
        strike(TWO, QUARTER, TRIAD),
        strike(THREE, QUARTER, LOW_OCTAVE_FIFTHS),
        strike(FOUR, QUARTER, TRIAD),
    ],
    approach: None,
};

/// The root on every eighth, the last before a new chord an approach to its root (catalog 30).
const PUMPING_EIGHTHS: BarFigure =
    BarFigure { strikes: &eighths_of([ROOT_ALONE; EIGHTHS_IN_A_BAR]), approach: Some(EIGHTH) };

/// The root on each beat and its octave short on each offbeat (catalog 34).
const OCTAVE_BASS: BarFigure = BarFigure {
    strikes: &[
        strike(ONE, EIGHTH, ROOT_ALONE),
        strike(ONE_AND, SIXTEENTH, OCTAVE_ALONE),
        strike(TWO, EIGHTH, ROOT_ALONE),
        strike(TWO_AND, SIXTEENTH, OCTAVE_ALONE),
        strike(THREE, EIGHTH, ROOT_ALONE),
        strike(THREE_AND, SIXTEENTH, OCTAVE_ALONE),
        strike(FOUR, EIGHTH, ROOT_ALONE),
        strike(FOUR_AND, SIXTEENTH, OCTAVE_ALONE),
    ],
    approach: None,
};

/// The root on 1 and the fifth below on 3 in half notes, a quarter on 4 leading into the next chord's root
/// (catalog 29).
const TWO_FEEL: BarFigure = BarFigure {
    strikes: &[strike(ONE, HALF, ROOT_ALONE), strike(THREE, HALF, LOW_FIFTH_ALONE)],
    approach: Some(QUARTER),
};

/// Quarters climbing root, third, fifth and sixth, the last beat before a new chord a half step from its root.
const WALKING_BASS: BarFigure = BarFigure {
    strikes: &[
        strike(ONE, QUARTER, ROOT_ALONE),
        strike(TWO, QUARTER, THIRD_ALONE),
        strike(THREE, QUARTER, FIFTH_ALONE),
        strike(FOUR, QUARTER, SIXTH_ALONE),
    ],
    approach: Some(QUARTER),
};

/// Each style's figure.
static FIGURES: [(AccompanimentStyle, StyleFigure); 17] = [
    (AccompanimentStyle::AlbertiBass, StyleFigure::Strikes(&ALBERTI_BASS)),
    (AccompanimentStyle::ArpeggioDown, StyleFigure::Strikes(&ARPEGGIO_DOWN)),
    (AccompanimentStyle::ArpeggioUp, StyleFigure::Strikes(&ARPEGGIO_UP)),
    (AccompanimentStyle::ArpeggioUpAndDown, StyleFigure::Strikes(&ARPEGGIO_UP_AND_DOWN)),
    (AccompanimentStyle::QuarterNoteChords, StyleFigure::Strikes(&QUARTER_NOTE_CHORDS)),
    (AccompanimentStyle::ShortBeatChords, StyleFigure::Strikes(&SHORT_BEAT_CHORDS)),
    (AccompanimentStyle::BoomChick, StyleFigure::Strikes(&BOOM_CHICK)),
    (AccompanimentStyle::HammeredEighths, StyleFigure::Strikes(&HAMMERED_EIGHTHS)),
    (AccompanimentStyle::OctaveBass, StyleFigure::Strikes(&OCTAVE_BASS)),
    (AccompanimentStyle::OomPah, StyleFigure::Strikes(&OOM_PAH)),
    (AccompanimentStyle::Ostinato, StyleFigure::FirstBar),
    (AccompanimentStyle::PumpingEighths, StyleFigure::Strikes(&PUMPING_EIGHTHS)),
    (AccompanimentStyle::RockingBrokenChord, StyleFigure::Strikes(&ROCKING_BROKEN_CHORD)),
    (AccompanimentStyle::ShellVoicing, StyleFigure::Strikes(&SHELL_VOICING)),
    (AccompanimentStyle::Stride, StyleFigure::Strikes(&STRIDE)),
    (AccompanimentStyle::TwoFeel, StyleFigure::Strikes(&TWO_FEEL)),
    (AccompanimentStyle::WalkingBass, StyleFigure::Strikes(&WALKING_BASS)),
];

/// The figure a style's file word plays; every style has one, and short beat chords stands in for a word the table
/// lacks.
pub(super) fn figure_of(word: &str) -> &'static StyleFigure {
    FIGURES
        .iter()
        .find(|(each, _)| each.word() == word)
        .map_or(&SHORT_BEAT_CHORDS_FIGURE, |(_, figure)| figure)
}

/// Short beat chords as a figure, for a style the table lacks.
static SHORT_BEAT_CHORDS_FIGURE: StyleFigure = StyleFigure::Strikes(&SHORT_BEAT_CHORDS);
