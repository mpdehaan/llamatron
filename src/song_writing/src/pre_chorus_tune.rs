// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's pre-chorus tune, written third, from the measures of its chorus and its verse (WIZ-59.48; Summach, "The
//! Structure, Function, and Genesis of the Prechorus"; Caplin, *Classical Form*, continuation): a short cell, never
//! taken from the hook, said in units shorter than the verse's lines and pushed upward, each unit's top no lower than
//! the one before, until it hands the tune to the chorus a step from the chorus's first strong note. It never reaches
//! the chorus's highest note, never rests and never goes home: every unit ends open. It stops before the chorus,
//! holding its last note or cutting it short, so that the hook's start is heard alone. Five plans lay out its units,
//! and the verse's busyness picks among them: a busy verse gets long rising notes that pull back.

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{Numeral, DEGREES_IN_A_SCALE, I};
use llamatron_music_theory::tune::{degree_of, eighths, TuneNote, TICKS_IN_AN_EIGHTH};
use llamatron_strings::labels;

use crate::chorus_methods::lines::{end, moved, tones_at, Ending, STRONG_BEAT_TICKS};
use crate::chorus_methods::writer::{rhythm_of, split_long, NewLineInputs, Rhythm, Writer};
use crate::chorus_tune::ChorusTune;
use crate::riff::Riff;
use crate::shares::WeightedChoices;
use crate::song_kind::SongKind;
use crate::subgenre::TICKS_IN_A_BAR;
use crate::verse_tune::VerseTune;

/// The bars of a pre-chorus as written.
pub const PRE_CHORUS_BARS: usize = 4;
/// The bars of the verse the pre-chorus is measured against.
const VERSE_BARS: usize = 8;
/// A verse busier than this, in notes a bar, gets a pre-chorus that pulls back.
const BUSY_VERSE: f64 = 6.0;
/// A verse within this many times its chorus's notes a bar is close to the chorus in busyness.
const CLOSE_IN_BUSYNESS: f64 = 1.5;
/// How far a cell's notes spread, in scale steps: a fourth; its one leap is no wider.
const CELL_SPAN: i64 = 3;
/// The most and the fewest notes of a cell.
const MOST_CELL_NOTES: usize = 5;
const FEWEST_CELL_NOTES: usize = 2;
/// How far the first unit's top sits above the verse's middle at most, and below it at most in the dip: a third.
const ABOVE_THE_VERSE: i64 = 2;
const DIP: i64 = 2;
/// The climb from the first unit's top to the hand-off, in scale steps: a fourth at least, a fifth where there is room.
const LEAST_CLIMB: i64 = 3;
const AIMED_CLIMB: i64 = 4;
/// The degrees a unit ends on over any chord, and the fifth, which it ends on only over a chord that is not home.
const MOVING_DEGREES: [i64; 4] = [2, 4, 6, 7];
const FIFTH_DEGREE: i64 = 5;
const HOME_DEGREE: i64 = 1;
const THIRD_DEGREE: i64 = 3;
/// A chord's seventh above its root, in scale steps.
const SEVENTH_ABOVE_ROOT: i64 = 6;
/// The moves a unit is tried at, to end open and start on its chord: as laid out, a step lower, a step higher.
const FITTING_MOVES: [i64; 3] = [0, -1, 1];
/// A held last note lasts two beats at least and stops an eighth before the chorus; a cut one lasts a quarter, with
/// two eighths of silence at least after it.
const HELD_AT_LEAST: usize = eighths(4);
const CUT_LENGTH: usize = eighths(2);
const HOLE_AFTER_A_CUT: usize = eighths(2);
/// The last bar holds at most this many times the chorus's notes a bar.
const LAST_BAR_MOST: f64 = 2.0;
/// How far a two-bar line is raised in its second saying, in scale steps: a third or a fourth.
const RAISED_BY: [i64; 2] = [2, 3];
/// A long rising note is held for most of its bar.
const LONG_NOTE: usize = eighths(6);
/// The rising line that ends the first plan: each note's start and length in eighths in the last bar, and its steps
/// under the hand-off.
const RISING_LINE: [(usize, usize, i64); 3] = [(0, 1, 2), (1, 1, 1), (2, 2, 0)];
/// The first plan's units: where each starts, in half bars, and whether it says the whole cell or its first half.
const SENTENCE_UNITS: [(usize, Saying); 4] =
    [(0, Saying::Whole), (2, Saying::Whole), (4, Saying::FirstHalf), (5, Saying::FirstHalf)];
/// A thinned bar keeps every other note.
const EVERY_OTHER: usize = 2;
/// The tightening plan's last bar: the held pitch twice in eighths, then the hand-off a step or a third above it.
const TIGHTENED_REPEATS: usize = 2;
const TIGHTENED_UNDER_THE_HAND_OFF: i64 = 2;
/// How far the first half of an eight-bar pre-chorus sits under the second, in scale steps: a third.
const FIRST_HALF_UNDER: i64 = 2;
/// The cells made new, each note's start and length in eighths, half a bar to a bar long.
const NEW_CELLS: [&[(usize, usize)]; 6] = [
    &[(0, 1), (1, 1), (2, 2)],
    &[(0, 1), (1, 1), (2, 1), (3, 1)],
    &[(0, 2), (2, 1), (3, 1)],
    &[(0, 1), (1, 2), (3, 1)],
    &[(0, 1), (1, 1), (2, 1), (3, 1), (4, 2)],
    &[(0, 3), (3, 1)],
];

/// How a pre-chorus lays out its units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreChorusPlan {
    /// A cell, the cell again, its first half twice, each higher, then a rising line to the hand-off: the sentence.
    ShortShortLong,
    /// A cell climbing a step a bar, three times, then changed to end on the hand-off.
    ClimbingSteps,
    /// One long note a bar, each higher, on notes that are not at rest.
    LongRisingNotes,
    /// One pitch, its rhythm denser each bar, then a step or a third up to the hand-off.
    OneNoteTightening,
    /// A two-bar line, then the line a third or a fourth higher ending on the hand-off.
    LineAndLineRaised,
}

/// Every plan, in the order a person is offered them.
impl ClosedSet for PreChorusPlan {
    const ALL: &'static [PreChorusPlan] = &[
        PreChorusPlan::ShortShortLong,
        PreChorusPlan::ClimbingSteps,
        PreChorusPlan::LongRisingNotes,
        PreChorusPlan::OneNoteTightening,
        PreChorusPlan::LineAndLineRaised,
    ];
    /// Each plan by the name a person sees.
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_PLAN_CELL_CELL_RUN,
        labels::MSG_WIZARD_PLAN_CLIMBING_STEPS,
        labels::MSG_WIZARD_PLAN_LONG_NOTES_RISE,
        labels::MSG_WIZARD_PLAN_ONE_NOTE_BUILDS,
        labels::MSG_WIZARD_PLAN_LINE_RAISED,
    ];
}

impl PreChorusPlan {
    /// How the plan's busyness stands against the verse's.
    pub(crate) fn busyness(self) -> Busyness {
        match self {
            PreChorusPlan::ShortShortLong
            | PreChorusPlan::ClimbingSteps
            | PreChorusPlan::OneNoteTightening => Busyness::SpeedUp,
            PreChorusPlan::LongRisingNotes => Busyness::PullBack,
            PreChorusPlan::LineAndLineRaised => Busyness::HoldLevel,
        }
    }

    /// How the plan's units climb: the climbing steps and the long rising notes each higher, the rest never lower.
    fn rise(self) -> Rise {
        match self {
            PreChorusPlan::ClimbingSteps | PreChorusPlan::LongRisingNotes => Rise::EachHigher,
            PreChorusPlan::ShortShortLong
            | PreChorusPlan::OneNoteTightening
            | PreChorusPlan::LineAndLineRaised => Rise::NeverLower,
        }
    }

    /// Whether the plan fits a pre-chorus that must pull back or must not, over chords that move every bar or not:
    /// the tightening plan's one pitch needs chords moving under it.
    fn fits(self, needed: Busyness, chords: ChordMotion) -> bool {
        let pulls_back = self.busyness() == Busyness::PullBack;
        let busy_enough = pulls_back == (needed == Busyness::PullBack);
        busy_enough && (self != PreChorusPlan::OneNoteTightening || chords == ChordMotion::EveryBar)
    }
}

/// How a pre-chorus's busyness stands against its verse's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Busyness {
    /// Near the verse's at first, denser toward the end.
    SpeedUp,
    /// Long notes under both the verse's busyness and the chorus's, the band building beneath.
    PullBack,
    /// Within a note a bar of the verse's.
    HoldLevel,
}

/// How much of the cell a unit says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Saying {
    Whole,
    FirstHalf,
}

impl Saying {
    /// The notes a unit says, from the cell and its first half.
    fn of<'a>(self, cell: &'a [TuneNote], half: &'a [TuneNote]) -> &'a [TuneNote] {
        match self {
            Saying::Whole => cell,
            Saying::FirstHalf => half,
        }
    }
}

/// Whether a pre-chorus's chords change every bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChordMotion {
    EveryBar,
    Held,
}

/// Where a pre-chorus's cell comes from: never the hook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellSource {
    /// Made new, against the verse: a rhythm the verse's opening and the hook's do not have.
    New,
    /// The rhythm of the verse's last bar, on new notes: the verse dissolving into the pre-chorus.
    VersesTail,
    /// The rhythm the band's riff already plays.
    BandFigure,
}

/// How a pre-chorus stops before the chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreChorusEnding {
    /// Its last note held two beats or more, stopping an eighth before the chorus.
    Held,
    /// Its last note short, then silence.
    Cut,
}

/// A style's pre-chorus: its plans, its cells' sources, and how it stops.
pub(crate) struct PreChorusStyle {
    pub(crate) plans: WeightedChoices<PreChorusPlan>,
    pub(crate) cells: WeightedChoices<CellSource>,
    pub(crate) ending: PreChorusEnding,
}

/// What a pre-chorus is written from: the chorus's writer, its chords, the finished verse and chorus, and the riff.
pub struct PreChorusInputs<'a> {
    pub writer: &'a dyn Writer,
    pub chords: &'a [Numeral],
    pub verse: &'a VerseTune,
    pub chorus: &'a ChorusTune,
    pub riff: Option<&'a Riff>,
}

/// The choices a pre-chorus is written to: its plan, its cell's source and how it stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreChorusChoices {
    pub plan: PreChorusPlan,
    pub cell: CellSource,
    pub ending: PreChorusEnding,
}

/// The song's pre-chorus tune: the choices it was written to and its four bars of notes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreChorusTune {
    pub choices: PreChorusChoices,
    pub notes: Vec<TuneNote>,
}

/// What the pre-chorus measures in its verse and its chorus.
struct PreChorusMetrics {
    verse_middle: i64,
    verse_top: i64,
    verse_a_bar: f64,
    chorus_first: i64,
    chorus_top: i64,
    chorus_a_bar: f64,
}

impl PreChorusMetrics {
    fn of(verse: &VerseTune, chorus: &ChorusTune) -> PreChorusMetrics {
        let chorus_first = chorus
            .notes
            .iter()
            .find(|note| note.start.is_multiple_of(STRONG_BEAT_TICKS))
            .or(chorus.notes.first())
            .map_or(0, |note| note.step);
        PreChorusMetrics {
            verse_middle: middle_of(&verse.notes),
            verse_top: peak_of(&verse.notes),
            verse_a_bar: verse.notes.len() as f64 / VERSE_BARS as f64,
            chorus_first,
            chorus_top: peak_of(&chorus.notes),
            chorus_a_bar: chorus.notes.len() as f64 / chorus.bars.max(1) as f64,
        }
    }

    /// The highest step the pre-chorus reaches: a step under the chorus's highest note, and no more than a step over
    /// the chorus's first strong note.
    fn ceiling(&self) -> i64 {
        (self.chorus_top - 1).min(self.chorus_first + 1)
    }

    /// The first unit's top: a fifth under the hand-off where the verse allows, within a third of the verse's middle
    /// and no higher than the verse's highest note, dipping lower where that leaves less than a fourth to climb, or
    /// less than a fifth where each unit must sit higher than the one before.
    fn first_top(&self, hand_off: i64, rise: Rise) -> i64 {
        let least_climb = match rise {
            Rise::EachHigher => AIMED_CLIMB,
            Rise::NeverLower => LEAST_CLIMB,
        };
        let near_the_verse = (hand_off - AIMED_CLIMB)
            .clamp(self.verse_middle - DIP, self.verse_middle + ABOVE_THE_VERSE);
        near_the_verse.min(self.verse_top).min(hand_off - least_climb)
    }

    /// Whether the pre-chorus must pull back: after a busy verse, or a verse on the chorus's chords and close to it in
    /// busyness.
    fn needed_busyness(&self, kind: SongKind) -> Busyness {
        let shares_chords = kind == SongKind::VerseAndChorusOnOneLoop;
        let close = self.verse_a_bar <= self.chorus_a_bar * CLOSE_IN_BUSYNESS;
        if self.verse_a_bar > BUSY_VERSE || (shares_chords && close) {
            Busyness::PullBack
        } else {
            Busyness::SpeedUp
        }
    }
}

fn peak_of(notes: &[TuneNote]) -> i64 {
    notes.iter().map(|note| note.step).max().unwrap_or(0)
}

/// The middle step of some notes: the median.
fn middle_of(notes: &[TuneNote]) -> i64 {
    let mut steps: Vec<i64> = notes.iter().map(|note| note.step).collect();
    steps.sort_unstable();
    steps.get(steps.len() / 2).copied().unwrap_or(0)
}

impl PreChorusInputs<'_> {
    /// The choices drawn from a style: a plan that the verse's busyness and the chords allow, the sentence or the long
    /// rising notes where the style offers none, and a cell's source.
    pub(crate) fn drawn_choices(
        &self,
        style: &PreChorusStyle,
        kind: SongKind,
        generator: &mut MersenneTwister,
    ) -> PreChorusChoices {
        let needed = PreChorusMetrics::of(self.verse, self.chorus).needed_busyness(kind);
        let motion = motion_of(self.chords);
        let fallback = match needed {
            Busyness::PullBack => PreChorusPlan::LongRisingNotes,
            Busyness::SpeedUp | Busyness::HoldLevel => PreChorusPlan::ShortShortLong,
        };
        let plan = style
            .plans
            .draw_among(|plan| plan.fits(needed, motion), generator)
            .copied()
            .unwrap_or(fallback);
        PreChorusChoices { plan, cell: *style.cells.draw(generator), ending: style.ending }
    }

    /// The cell: one bar's notes from its source, narrowed to a fourth with one leap at most, its top at step 0.
    fn cell(&self, source: CellSource, generator: &mut MersenneTwister) -> Vec<TuneNote> {
        let rhythm = self.cell_rhythm(source);
        let line = NewLineInputs {
            rhythm: &rhythm,
            from: middle_of(&self.verse.notes),
            chords: &self.chords[..1],
        };
        narrowed(&self.writer.notes_on(&line, generator))
    }

    /// The cell's rhythm from its source, a new one where the source gives too few notes.
    fn cell_rhythm(&self, source: CellSource) -> Rhythm {
        let taken = match source {
            CellSource::New => Vec::new(),
            CellSource::VersesTail => last_bar_of(&self.verse.notes, VERSE_BARS),
            CellSource::BandFigure => self.riff.map(riff_rhythm).unwrap_or_default(),
        };
        if taken.len() >= FEWEST_CELL_NOTES {
            return taken.into_iter().take(MOST_CELL_NOTES).collect();
        }
        self.new_cell_rhythm()
    }

    /// A new cell's rhythm: the first that neither the verse's opening bar nor the hook's has, starting an eighth after
    /// the downbeat where the hook starts on it.
    fn new_cell_rhythm(&self) -> Rhythm {
        let hook_on_the_bar_line = self.chorus.hook.first().is_some_and(|note| note.start == 0);
        let start = if hook_on_the_bar_line { TICKS_IN_AN_EIGHTH } else { 0 };
        let taken = [first_bar_of(&self.verse.notes), first_bar_of(&self.chorus.hook)];
        let cells: Vec<Rhythm> = NEW_CELLS.iter().map(|cell| in_ticks(cell, start)).collect();
        cells
            .iter()
            .find(|cell| !taken.contains(cell))
            .or(cells.first())
            .cloned()
            .unwrap_or_default()
    }
}

/// Whether chords change every bar.
fn motion_of(chords: &[Numeral]) -> ChordMotion {
    if chords.windows(PAIR).any(|pair| pair[0] == pair[1]) {
        ChordMotion::Held
    } else {
        ChordMotion::EveryBar
    }
}

/// A cell's rhythm in eighths as ticks, started some ticks into the bar.
fn in_ticks(cell: &[(usize, usize)], start: usize) -> Rhythm {
    cell.iter().map(|(at, length)| (start + eighths(*at), eighths(*length))).collect()
}

/// The rhythm of the first bar of some notes.
fn first_bar_of(notes: &[TuneNote]) -> Rhythm {
    rhythm_of(
        &notes
            .iter()
            .filter(|note| note.start < TICKS_IN_A_BAR)
            .copied()
            .collect::<Vec<TuneNote>>(),
    )
}

/// The rhythm of the last bar of some bars of notes, placed from the bar's start.
fn last_bar_of(notes: &[TuneNote], bars: usize) -> Rhythm {
    let from = (bars - 1) * TICKS_IN_A_BAR;
    notes
        .iter()
        .filter(|note| note.start >= from)
        .map(|note| (note.start - from, note.length))
        .collect()
}

/// A riff's hits as a rhythm in ticks.
fn riff_rhythm(riff: &Riff) -> Rhythm {
    riff.hits.iter().map(|hit| (eighths(hit.at), eighths(hit.eighths))).collect()
}

/// Notes whose moves are a step or none, but for one leap of a fourth at most, kept within a fourth and moved so that
/// their top is step 0.
fn narrowed(notes: &[TuneNote]) -> Vec<TuneNote> {
    let mut leapt = false;
    let mut narrow: Vec<TuneNote> = Vec::new();
    for note in notes {
        let step = narrow.last().map_or(note.step, |before| {
            before.step + limited_move(note.step - before.step, &mut leapt)
        });
        narrow.push(TuneNote { step, ..*note });
    }
    let top = peak_of(&narrow);
    narrow
        .iter()
        .map(|note| TuneNote { step: note.step.max(top - CELL_SPAN) - top, ..*note })
        .collect()
}

/// A move kept to a step, or to a fourth for the first leap.
fn limited_move(wanted: i64, leapt: &mut bool) -> i64 {
    if wanted.abs() <= 1 {
        return wanted;
    }
    if *leapt {
        return wanted.signum();
    }
    *leapt = true;
    wanted.clamp(-CELL_SPAN, CELL_SPAN)
}

/// Where the pre-chorus climbs from and to: its first unit's top and its last note.
struct ClimbEnds {
    first_top: i64,
    hand_off: i64,
}

/// A pre-chorus laid out: its units, each at its level, and the notes that rise into the hand-off, ending on it.
struct PreChorusLayout {
    units: Vec<Vec<TuneNote>>,
    approach: Vec<TuneNote>,
}

impl PreChorusLayout {
    /// The units fitted onto their chords as they climb, the tightening plan's held as laid out, since its misfit
    /// against the moving chords is the point; then the approach.
    fn placed(self, plan: PreChorusPlan, chords: &[Numeral], climb: &Climb) -> Vec<TuneNote> {
        let mut notes = if plan == PreChorusPlan::OneNoteTightening {
            self.units.concat()
        } else {
            fitted_units(&self.units, chords, climb)
        };
        notes.extend(self.approach);
        notes
    }
}

/// Tops spaced evenly from the first to the last, never falling.
fn levels(count: usize, first: i64, last: i64) -> Vec<i64> {
    let rise = (last - first).max(0);
    let spans = count.saturating_sub(1).max(1) as i64;
    (0..count as i64).map(|place| first + rise * place / spans).collect()
}

/// The notes of a cell that start in its first half, the first note at least.
fn first_half(cell: &[TuneNote]) -> Vec<TuneNote> {
    let cell_end = cell.iter().map(|note| note.end()).max().unwrap_or(0);
    let half: Vec<TuneNote> =
        cell.iter().filter(|note| note.start * 2 < cell_end).copied().collect();
    if half.is_empty() {
        return cell.iter().take(1).copied().collect();
    }
    half
}

/// Notes at a bar, their top at a level, their last note moved to the hand-off.
fn ending_on(notes: &[TuneNote], at: usize, aim: &ClimbEnds) -> Vec<TuneNote> {
    let mut ending = moved(notes, at, aim.hand_off - 1);
    if let Some(last) = ending.last_mut() {
        last.step = aim.hand_off;
    }
    ending
}

impl PreChorusPlan {
    /// The plan laid out from a cell toward its aim.
    fn layout(
        self,
        cell: &[TuneNote],
        aim: &ClimbEnds,
        generator: &mut MersenneTwister,
    ) -> PreChorusLayout {
        match self {
            PreChorusPlan::ShortShortLong => short_short_long(cell, aim),
            PreChorusPlan::ClimbingSteps => climbing_steps(cell, aim),
            PreChorusPlan::LongRisingNotes => long_rising_notes(cell, aim),
            PreChorusPlan::OneNoteTightening => one_note_tightening(cell, aim),
            PreChorusPlan::LineAndLineRaised => {
                line_and_line_raised(cell, aim, *generator.choice(&RAISED_BY))
            }
        }
    }
}

/// The cell in bars 1 and 2, its first half twice in bar 3, each higher, then a line rising to the hand-off.
fn short_short_long(cell: &[TuneNote], aim: &ClimbEnds) -> PreChorusLayout {
    let half = first_half(cell);
    let tops = levels(SENTENCE_UNITS.len(), aim.first_top, aim.hand_off - 1);
    let half_bar = TICKS_IN_A_BAR / 2;
    let units = SENTENCE_UNITS
        .iter()
        .zip(tops)
        .map(|((half_bars, saying), top)| moved(saying.of(cell, &half), half_bars * half_bar, top))
        .collect();
    let last_bar = (PRE_CHORUS_BARS - 1) * TICKS_IN_A_BAR;
    let approach = RISING_LINE
        .iter()
        .map(|(at, length, under)| TuneNote {
            start: last_bar + eighths(*at),
            length: eighths(*length),
            step: aim.hand_off - under,
        })
        .collect();
    PreChorusLayout { units, approach }
}

/// The cell a step higher each bar for three bars, from four steps under the hand-off, then once more a step higher,
/// ending on the hand-off.
fn climbing_steps(cell: &[TuneNote], aim: &ClimbEnds) -> PreChorusLayout {
    let sayings = PRE_CHORUS_BARS - 1;
    let first = aim.hand_off - 1 - sayings as i64;
    let units =
        (0..sayings).map(|bar| moved(cell, bar * TICKS_IN_A_BAR, first + bar as i64)).collect();
    let approach = ending_on(cell, sayings * TICKS_IN_A_BAR, aim);
    PreChorusLayout { units, approach }
}

/// One long note a bar, starting where the cell starts, each higher, the last the hand-off.
fn long_rising_notes(cell: &[TuneNote], aim: &ClimbEnds) -> PreChorusLayout {
    let start = cell.first().map_or(0, |note| note.start);
    let long = vec![TuneNote { start, length: LONG_NOTE.min(TICKS_IN_A_BAR - start), step: 0 }];
    let sayings = PRE_CHORUS_BARS - 1;
    let tops = levels(sayings, aim.first_top, aim.hand_off - 1);
    let units = tops
        .iter()
        .enumerate()
        .map(|(bar, top)| moved(&long, bar * TICKS_IN_A_BAR, *top))
        .collect();
    let approach = moved(&long, sayings * TICKS_IN_A_BAR, aim.hand_off);
    PreChorusLayout { units, approach }
}

/// The cell's rhythm on one pitch, the fifth under the hand-off where it lies within a third, denser each bar, then
/// the pitch twice and a step or a third up to the hand-off.
fn one_note_tightening(cell: &[TuneNote], aim: &ClimbEnds) -> PreChorusLayout {
    let pitch = (aim.hand_off - TIGHTENED_UNDER_THE_HAND_OFF - 1..aim.hand_off)
        .rev()
        .find(|step| degree_of(*step) == FIFTH_DEGREE)
        .unwrap_or(aim.hand_off - TIGHTENED_UNDER_THE_HAND_OFF);
    let mut rhythm = rhythm_of(cell);
    let mut units = Vec::new();
    for bar in 0..PRE_CHORUS_BARS - 1 {
        units.push(on_one_pitch(&rhythm, bar * TICKS_IN_A_BAR, pitch));
        rhythm = split_long(&rhythm);
    }
    let last_bar = (PRE_CHORUS_BARS - 1) * TICKS_IN_A_BAR;
    let repeats: Rhythm =
        (0..TIGHTENED_REPEATS).map(|place| (eighths(place), TICKS_IN_AN_EIGHTH)).collect();
    let mut approach = on_one_pitch(&repeats, last_bar, pitch);
    approach.push(TuneNote {
        start: last_bar + eighths(TIGHTENED_REPEATS),
        length: CUT_LENGTH,
        step: aim.hand_off,
    });
    PreChorusLayout { units, approach }
}

/// A rhythm's notes on one pitch, placed from a tick.
fn on_one_pitch(rhythm: &[(usize, usize)], at: usize, step: i64) -> Vec<TuneNote> {
    rhythm
        .iter()
        .map(|(start, length)| TuneNote { start: at + start, length: *length, step })
        .collect()
}

/// A two-bar line (the cell, then its first half), then the line raised by a third or a fourth, ending on the hand-off.
fn line_and_line_raised(cell: &[TuneNote], aim: &ClimbEnds, raise: i64) -> PreChorusLayout {
    let mut line = cell.to_vec();
    line.extend(moved(&first_half(cell), TICKS_IN_A_BAR, 0));
    let level = aim.hand_off - 1 - raise;
    let half_way = PRE_CHORUS_BARS / 2 * TICKS_IN_A_BAR;
    PreChorusLayout {
        units: vec![moved(&line, 0, level)],
        approach: ending_on(&line, half_way, aim),
    }
}

/// How high a unit may sit: its top no lower than the unit's before it, and no higher than the ceiling.
struct Bounds {
    floor: i64,
    ceiling: i64,
}

impl Bounds {
    fn hold(&self, unit: &[TuneNote]) -> bool {
        let top = peak_of(unit);
        top >= self.floor && top <= self.ceiling
    }
}

/// How a plan's units climb: each higher than the one before, or never lower; and the highest a unit may reach,
/// under the hand-off.
struct Climb {
    rise: Rise,
    ceiling: i64,
}

impl Climb {
    /// The highest a unit may reach among some units: where each must sit higher, a step under the ceiling for each
    /// unit after it, so that they have room to rise.
    fn ceiling_of(&self, place: usize, count: usize) -> i64 {
        match self.rise {
            Rise::EachHigher => self.ceiling - (count - 1 - place) as i64,
            Rise::NeverLower => self.ceiling,
        }
    }
}

/// Whether each unit must sit higher than the one before, or only never lower.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rise {
    EachHigher,
    NeverLower,
}

/// The units moved whole, each by a step at most, so that each ends open over its chord and, where it can, starts on a
/// tone of its chord, each climbing from the one before as the plan has it.
fn fitted_units(units: &[Vec<TuneNote>], chords: &[Numeral], climb: &Climb) -> Vec<TuneNote> {
    let mut notes = Vec::new();
    let mut floor = i64::MIN;
    for (place, unit) in units.iter().enumerate() {
        let bounds = Bounds { floor, ceiling: climb.ceiling_of(place, units.len()) };
        let fitted = fitted_unit(unit, chords, &bounds);
        floor = match climb.rise {
            Rise::EachHigher => peak_of(&fitted) + 1,
            Rise::NeverLower => peak_of(&fitted),
        };
        notes.extend(fitted);
    }
    notes
}

fn fitted_unit(unit: &[TuneNote], chords: &[Numeral], bounds: &Bounds) -> Vec<TuneNote> {
    let tried: Vec<Vec<TuneNote>> = FITTING_MOVES
        .iter()
        .map(|steps| moved(unit, 0, *steps))
        .filter(|moved_unit| bounds.hold(moved_unit))
        .collect();
    tried
        .iter()
        .find(|each| ends_open(each, chords) && starts_on_its_chord(each, chords))
        .or_else(|| tried.iter().find(|each| ends_open(each, chords)))
        .or(tried.first())
        .cloned()
        .unwrap_or_else(|| unit.to_vec())
}

/// Whether some notes end open: on a degree that is not at rest, or on the fifth over a chord that is not home.
fn ends_open(notes: &[TuneNote], chords: &[Numeral]) -> bool {
    let Some(last) = notes.last() else {
        return true;
    };
    let degree = last.degree();
    let chord = chords.get(last.start / TICKS_IN_A_BAR).copied().unwrap_or(I);
    MOVING_DEGREES.contains(&degree) || (degree == FIFTH_DEGREE && !chord.is_home())
}

fn starts_on_its_chord(notes: &[TuneNote], chords: &[Numeral]) -> bool {
    notes.first().is_some_and(|first| tones_at(chords, first.start).contains(&first.degree()))
}

/// The note the pre-chorus hands off on, by the chorus's first strong note's degree, best first: a step under or over
/// it, degree 5 beneath it, or the fifth itself held over as a common note; the first a tone of the last chord (or
/// its seventh) under the ceiling, else the nearest such tone under the chorus's note.
fn hand_off_step(chorus_first: i64, last_chord: Numeral, ceiling: i64) -> i64 {
    let tones = tones_with_seventh(last_chord);
    let allowed = |step: &i64| {
        *step <= ceiling
            && tones.contains(&degree_of(*step))
            && (degree_of(*step) != HOME_DEGREE || !last_chord.is_home())
    };
    hand_off_candidates(chorus_first)
        .into_iter()
        .find(|step| allowed(step))
        .or_else(|| {
            (chorus_first - DEGREES_IN_A_SCALE..chorus_first).rev().find(|step| allowed(step))
        })
        .unwrap_or(chorus_first - 1)
}

/// The hand-off's candidates, best first, from the chorus's first strong note.
fn hand_off_candidates(chorus_first: i64) -> Vec<i64> {
    let five_beneath = (chorus_first - DEGREES_IN_A_SCALE..chorus_first)
        .rev()
        .find(|step| degree_of(*step) == FIFTH_DEGREE)
        .unwrap_or(chorus_first - 1);
    match degree_of(chorus_first) {
        HOME_DEGREE => vec![chorus_first + 1, chorus_first - 1, five_beneath],
        THIRD_DEGREE => vec![chorus_first - 1, chorus_first + 1, five_beneath],
        FIFTH_DEGREE => vec![chorus_first - 1, chorus_first + 1, chorus_first],
        _ => vec![chorus_first - 1, chorus_first + 1],
    }
}

/// The degrees of a chord's root, third, fifth and seventh.
fn tones_with_seventh(chord: Numeral) -> Vec<i64> {
    let mut tones = chord.tones_in_key();
    let seventh = (chord.degree() - 1 + SEVENTH_ABOVE_ROOT).rem_euclid(DEGREES_IN_A_SCALE) + 1;
    tones.push(seventh);
    tones
}

/// The pre-chorus tune, written to its choices.
pub fn written_pre_chorus_tune(
    frame: &PreChorusInputs<'_>,
    choices: PreChorusChoices,
    generator: &mut MersenneTwister,
) -> PreChorusTune {
    let measures = PreChorusMetrics::of(frame.verse, frame.chorus);
    let ceiling = measures.ceiling();
    let last_chord = frame.chords.last().copied().unwrap_or(I);
    let hand_off = hand_off_step(measures.chorus_first, last_chord, ceiling);
    let aim = ClimbEnds { first_top: measures.first_top(hand_off, choices.plan.rise()), hand_off };
    let cell = frame.cell(choices.cell, generator);
    let layout = choices.plan.layout(&cell, &aim, generator);
    let climb = Climb { rise: choices.plan.rise(), ceiling: ceiling.min(hand_off - 1) };
    let notes = layout.placed(choices.plan, frame.chords, &climb);
    let finish = FinalChecks { measures: &measures, ceiling, ending: choices.ending };
    PreChorusTune { choices, notes: finish.finished(notes) }
}

/// What the written notes are checked against at the end: the measures, the ceiling, and how the pre-chorus stops.
struct FinalChecks<'a> {
    measures: &'a PreChorusMetrics,
    ceiling: i64,
    ending: PreChorusEnding,
}

impl FinalChecks<'_> {
    /// The notes in order, each ending by the next's start, none over the ceiling, the chorus's first strong note kept
    /// out of the last bar but for the hand-off, the last bar thinned where it is far busier than the chorus, and the
    /// hole left before the chorus.
    fn finished(&self, mut notes: Vec<TuneNote>) -> Vec<TuneNote> {
        notes.sort_by_key(|note| note.start);
        notes.dedup_by_key(|note| note.start);
        trimmed_to_the_next(&mut notes);
        for note in &mut notes {
            note.step = note.step.min(self.ceiling);
        }
        let mut notes = self.thinned(notes);
        self.unspent(&mut notes);
        with_hole(&mut notes, self.ending);
        notes
    }

    /// The last bar with every other note left out, the last kept, where it holds more than twice the chorus's
    /// notes a bar.
    fn thinned(&self, notes: Vec<TuneNote>) -> Vec<TuneNote> {
        let last_bar = (PRE_CHORUS_BARS - 1) * TICKS_IN_A_BAR;
        let in_last_bar = notes.iter().filter(|note| note.start >= last_bar).count();
        if (in_last_bar as f64) <= self.measures.chorus_a_bar * LAST_BAR_MOST {
            return notes;
        }
        let count = notes.len();
        notes
            .into_iter()
            .enumerate()
            .filter(|(place, note)| {
                note.start < last_bar || place % EVERY_OTHER == 1 || place + 1 == count
            })
            .map(|(_, note)| note)
            .collect()
    }

    /// The chorus's first strong note moved a step down wherever it sounds in the last bar before the hand-off, so
    /// that it is not spent before the chorus.
    fn unspent(&self, notes: &mut [TuneNote]) {
        let last_bar = (PRE_CHORUS_BARS - 1) * TICKS_IN_A_BAR;
        let Some((_, before_the_last)) = notes.split_last_mut() else {
            return;
        };
        let spent = self.measures.chorus_first;
        for note in
            before_the_last.iter_mut().filter(|note| note.start >= last_bar && note.step == spent)
        {
            note.step -= 1;
        }
    }
}

/// Each note held only until the next starts.
fn trimmed_to_the_next(notes: &mut [TuneNote]) {
    let starts: Vec<usize> = notes.iter().skip(1).map(|note| note.start).collect();
    for (note, next) in notes.iter_mut().zip(starts) {
        note.length = note.length.min(next - note.start).max(1);
    }
}

/// The last note held two beats or more and stopping an eighth before the chorus, or cut to a quarter with silence
/// after it, moved earlier where it starts too late for that, the notes it would overlap left out.
fn with_hole(notes: &mut Vec<TuneNote>, ending: PreChorusEnding) {
    let section_end = PRE_CHORUS_BARS * TICKS_IN_A_BAR;
    let (least, gap) = match ending {
        PreChorusEnding::Held => (HELD_AT_LEAST, TICKS_IN_AN_EIGHTH),
        PreChorusEnding::Cut => (CUT_LENGTH, HOLE_AFTER_A_CUT),
    };
    let Some(mut last) = notes.pop() else {
        return;
    };
    last.start = last.start.min(section_end - gap - least);
    notes.retain(|note| note.start < last.start);
    trimmed_to_the_next(notes);
    if let Some(before) = notes.last_mut() {
        before.length = before.length.min(last.start - before.start).max(1);
    }
    last.length = match ending {
        PreChorusEnding::Held => section_end - gap - last.start,
        PreChorusEnding::Cut => CUT_LENGTH,
    };
    notes.push(last);
}

impl PreChorusTune {
    /// The tune with the notes a person wrote by hand in place of the wizard's, where there are any.
    pub(crate) fn with_notes_by_hand(self, by_hand: Option<&[TuneNote]>) -> PreChorusTune {
        match by_hand {
            Some(notes) => PreChorusTune { notes: notes.to_vec(), ..self },
            None => self,
        }
    }

    /// The pre-chorus laid over a section of some bars: four as written; eight as two halves, the first a third lower
    /// and ending open short of the hand-off; fewer than four as the last bars; any bars past four or eight left silent,
    /// the last chord held under the hole.
    pub(crate) fn over_bars(&self, bars: usize) -> Vec<TuneNote> {
        if bars < PRE_CHORUS_BARS {
            let from = (PRE_CHORUS_BARS - bars) * TICKS_IN_A_BAR;
            return self
                .notes
                .iter()
                .filter(|note| note.start >= from)
                .map(|note| TuneNote { start: note.start - from, ..*note })
                .collect();
        }
        if bars < 2 * PRE_CHORUS_BARS {
            return self.notes.clone();
        }
        let mut first = moved(&self.notes, 0, -FIRST_HALF_UNDER);
        end(&mut first, Ending::Open);
        first.extend(moved(&self.notes, PRE_CHORUS_BARS * TICKS_IN_A_BAR, 0));
        first
    }
}
