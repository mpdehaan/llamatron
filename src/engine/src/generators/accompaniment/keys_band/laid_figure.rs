// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A style's figure as the generator's settings change it: laid out bar by bar, on the grid of Subdivision, with the
//! voices of Chord notes.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::choices::figure::{ChordNotes, LeadIn};
use llamatron_model::objects::generators::figures::voices::{
    ChordTone, FigureStrike, FigureTone, StrikeTouch, TICKS_A_WHOLE_NOTE,
};
use llamatron_model::objects::generators::figures::{
    FigureNotes, FigurePart, FigureStart, StyleFigure, ToneSource,
};
use llamatron_model::objects::generators::keys_band::{
    figure, figure_bars, lead_in, subdivision, CHORD_NOTES,
};
use llamatron_model::objects::generators::GeneratorSettings;

/// The fewest notes of a right hand that Chord notes treats as a chord.
const FEWEST_CHORD_VOICES: usize = 3;
const TWO_NOTES: usize = 2;

/// `start` is counted from the start of the bar, and `added` are the voices that sound only over a chord that has them.
pub(super) struct LaidStrike {
    pub(super) start: Rational,
    pub(super) length: Rational,
    pub(super) voices: Vec<FigureTone>,
    pub(super) added: Vec<FigureTone>,
    pub(super) touch: StrikeTouch,
}

/// `landing` is the voice that the lead-in leads into.
pub(super) struct LaidFigure {
    pub(super) bars: Vec<Vec<LaidStrike>>,
    pub(super) is_first_bars: bool,
    pub(super) start: FigureStart,
    pub(super) lead_in: LeadIn,
    pub(super) lead_in_length: Rational,
    pub(super) landing: FigureTone,
    pub(super) tones: ToneSource,
    pub(super) part: FigurePart,
}

impl LaidFigure {
    pub(super) fn from_settings(settings: &GeneratorSettings) -> LaidFigure {
        let row = figure(settings);
        let grid = subdivision(settings).steps_a_whole_note();
        let ticks = GridTicks {
            steps: row.grid.steps_a_whole_note(),
            a_whole_note: TICKS_A_WHOLE_NOTE * grid,
        };
        let count = usize::try_from(figure_bars(settings)).unwrap_or(1);
        let strikes = match row.notes {
            FigureNotes::Strikes(strikes) => strikes,
            FigureNotes::FirstBars => &[],
        };
        let chord_notes = match row.part {
            FigurePart::Chords => settings.get(&CHORD_NOTES),
            FigurePart::Line => ChordNotes::Three,
        };
        LaidFigure {
            bars: laid_bars(row, count, &ticks, chord_notes),
            is_first_bars: row.is_first_bars(),
            start: row.start,
            lead_in: lead_in(settings),
            lead_in_length: ticks.length(row.lead_in.lasts),
            landing: landing_of(strikes),
            tones: row.tones,
            part: row.part,
        }
    }

    pub(super) fn length(&self, bar: Rational) -> Rational {
        bar * Rational::whole(self.bars.len() as i128)
    }
}

/// Turns the ticks of a figure into lengths. A step of the grid the figure is written on lasts a step of the grid that
/// is set.
struct GridTicks {
    steps: i64,
    a_whole_note: i64,
}

impl GridTicks {
    fn length(&self, ticks: i64) -> Rational {
        Rational::new(i128::from(ticks * self.steps), i128::from(self.a_whole_note))
    }
}

/// The figure repeated until it fills the bars.
fn laid_bars(
    row: &StyleFigure,
    count: usize,
    ticks: &GridTicks,
    chord_notes: ChordNotes,
) -> Vec<Vec<LaidStrike>> {
    let mut bars: Vec<Vec<LaidStrike>> = (0..count).map(|_| Vec::new()).collect();
    let FigureNotes::Strikes(strikes) = row.notes else {
        return bars;
    };
    let once = row.bars * TICKS_A_WHOLE_NOTE;
    let end = Rational::whole(count as i128);
    let mut played_from = 0;
    while ticks.length(played_from) < end {
        for strike in strikes {
            let start = ticks.length(played_from + strike.at);
            let bar = start.floor();
            let Some(laid) = usize::try_from(bar).ok().and_then(|bar| bars.get_mut(bar)) else {
                break;
            };
            laid.push(laid_strike(strike, start - Rational::whole(bar), ticks, chord_notes));
        }
        played_from += once;
    }
    bars
}

fn laid_strike(
    strike: &FigureStrike,
    start: Rational,
    ticks: &GridTicks,
    chord_notes: ChordNotes,
) -> LaidStrike {
    let (voices, added) = chosen_voices(strike.voices, chord_notes);
    LaidStrike { start, length: ticks.length(strike.lasts), voices, added, touch: strike.touch }
}

/// The voices of a strike, and those it adds. A left hand's low notes always stay.
fn chosen_voices(
    voices: &[FigureTone],
    chord_notes: ChordNotes,
) -> (Vec<FigureTone>, Vec<FigureTone>) {
    let upper: Vec<FigureTone> =
        voices.iter().copied().filter(|voice| voice.octaves >= 0).collect();
    if upper.len() < FEWEST_CHORD_VOICES {
        return (voices.to_vec(), Vec::new());
    }
    let octaves = upper[0].octaves;
    let added = |tone: ChordTone| FigureTone { tone, octaves };
    match chord_notes {
        ChordNotes::Two => (two_of(voices, &upper), Vec::new()),
        ChordNotes::Three => (voices.to_vec(), Vec::new()),
        ChordNotes::Seventh => (voices.to_vec(), vec![added(ChordTone::Seventh)]),
        ChordNotes::Ninth => {
            (voices.to_vec(), vec![added(ChordTone::Seventh), added(ChordTone::Ninth)])
        }
    }
}

/// The third and seventh of a chord with a seventh, or else the root and third.
fn two_of(voices: &[FigureTone], upper: &[FigureTone]) -> Vec<FigureTone> {
    let has_seventh = upper.iter().any(|voice| voice.tone == ChordTone::Seventh);
    let two = if has_seventh { &upper[upper.len() - TWO_NOTES..] } else { &upper[..TWO_NOTES] };
    voices.iter().copied().filter(|voice| voice.octaves < 0 || two.contains(voice)).collect()
}

/// The lowest voice of the first strike if it is a root, such as the low root of a left hand, or else the root.
fn landing_of(strikes: &[FigureStrike]) -> FigureTone {
    let root = FigureTone { tone: ChordTone::Root, octaves: 0 };
    let first = strikes.first().and_then(|strike| strike.voices.first()).copied();
    first.filter(|voice| voice.tone == ChordTone::Root).unwrap_or(root)
}
