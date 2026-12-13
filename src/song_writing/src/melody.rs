// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each section's tune, written from the main idea in lines of two bars (WIZ-28.7 to WIZ-28.10). The chorus is framed
//! by the hook: the hook opens it and returns, an answer follows each statement, a step lower and settled on its own
//! chords, and the last line lands home. The intro states the hook. The verse recites lower than the hook's peak, in a
//! rhythm of its own, mostly by step, each line ending with a breath. The ending holds the home note.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::Numeral;
use llamatron_music_theory::tune::{eighths, step_of, TuneNote};

use crate::chart::SectionKind;
use crate::chorus_tune::ChorusTune;
use crate::draws::{DrawSource, SeededPicks};
use crate::main_idea::shape::nearest_tone;
use crate::main_idea::MainIdea;
use crate::pre_chorus_tune::PreChorusTune;
use crate::returns::{changed_verse, fills_of, VerseChange, VerseReturns};
use crate::solo::{written_solo, SoloInputs};
use crate::song_tunes::SongTunes;
use crate::subgenre::TICKS_IN_A_BAR;
use crate::verse_tune::VerseTune;

/// The bars of a line of the tune, and the lines a statement of the hook and its answer take together.
const LINE_BARS: usize = 2;
const HOOK_AND_ANSWER_LINES: usize = 2;
/// The singer's middle octave, where a tune with no notes to go by sits, and the home degree a tune lands on.
const MIDDLE_OCTAVE: i64 = 4;
const HOME_DEGREE: i64 = 1;
/// How far the answer sits under the hook it answers, in scale steps.
const ANSWER_BELOW: i64 = -1;
/// How far under the hook's peak the verse's highest note stays, in scale steps: a third or more.
const VERSE_UNDER_PEAK: i64 = 2;
/// The verse's line, in eighths: even eighths rising to two quarters, then a shorter bar that leaves a beat's breath.
const VERSE_LINE: [(usize, usize); 10] =
    [(0, 1), (1, 1), (2, 1), (3, 1), (4, 2), (6, 2), (8, 1), (9, 1), (10, 2), (12, 2)];
/// The verse's moves from note to note, drawn: mostly a step or no move.
const VERSE_MOVES: [i64; 5] = [-1, 0, 0, 1, -1];
/// The ticks of the half bar whose start is a strong beat.
const TICKS_IN_A_STRONG_BEAT: usize = eighths(4);

/// What every section's tune is written from: the main idea, and the song's draws.
pub(crate) struct SectionTuneInputs<'c> {
    pub(crate) main_idea: &'c MainIdea,
    pub(crate) draws: &'c SeededPicks,
    /// The song's one chorus tune, where its kind has a chorus of its own.
    pub(crate) chorus: Option<&'c ChorusTune>,
    /// The song's verse tune, written against its chorus, where it has one.
    pub(crate) verse: Option<&'c VerseTune>,
    /// The song's pre-chorus tune, written from its verse and chorus, where it has one.
    pub(crate) pre_chorus: Option<&'c PreChorusTune>,
    /// How each section's lines are written beyond its tune: the returning verses' changes and the solo's setting.
    pub(crate) plan: &'c SectionPlan,
}

/// How a song's sections are written beyond their tunes: the changes each returning verse takes, and how the lead
/// solos.
pub(crate) struct SectionPlan {
    pub(crate) returns: VerseReturns,
    pub(crate) solo: SoloInputs,
}

impl<'c> SectionTuneInputs<'c> {
    /// The context of a song's main idea, draws and tunes.
    pub(crate) fn new(
        main_idea: &'c MainIdea,
        draws: &'c SeededPicks,
        tunes: &'c SongTunes,
        plan: &'c SectionPlan,
    ) -> SectionTuneInputs<'c> {
        SectionTuneInputs {
            main_idea,
            draws,
            chorus: tunes.chorus.as_ref(),
            verse: tunes.verse.as_ref(),
            pre_chorus: tunes.pre_chorus.as_ref(),
            plan,
        }
    }
}

/// How far under the hook's peak each kind of reciting line stays, in scale steps: the verse a third, the pre-chorus
/// a step, climbing toward the chorus, and the bridge reaching the peak itself, for contrast.
const PRE_CHORUS_UNDER_PEAK: i64 = 1;
const BRIDGE_UNDER_PEAK: i64 = 0;

/// A section's tune, its notes placed from the section's start, over its chords a bar each, by its part and its number
/// among its part's sections. A solo has none: the lead plays it.
pub(crate) fn tune_of(
    part: SectionKind,
    number: i64,
    chords: &[Numeral],
    context: &SectionTuneInputs<'_>,
) -> Vec<TuneNote> {
    let idea = context.main_idea;
    match part {
        SectionKind::Intro => repeated_hook(chords.len(), idea),
        SectionKind::Chorus => {
            main_tune_over(context, part, chords.len()).unwrap_or_else(|| chorus_tune(chords, idea))
        }
        SectionKind::Verse => verse_tune_over(chords, number, context),
        SectionKind::PreChorus => pre_chorus_tune_over(chords, context),
        SectionKind::Bridge => {
            reciting_tune(chords, context, DrawSource::BridgeTune, BRIDGE_UNDER_PEAK)
        }
        SectionKind::Solo => Vec::new(),
        SectionKind::Ending => held_home(idea),
    }
}

/// A verse's tune: the song's main tune where it is the verse's, its hook unchanged; else its verse tune, else a
/// reciting tune, changed as the verse returns.
fn verse_tune_over(
    chords: &[Numeral],
    number: i64,
    context: &SectionTuneInputs<'_>,
) -> Vec<TuneNote> {
    if let Some(main) = main_tune_over(context, SectionKind::Verse, chords.len()) {
        return main;
    }
    let tune = context
        .verse
        .and_then(|verse| verse.over_bars(chords.len()))
        .unwrap_or_else(|| reciting_tune(chords, context, DrawSource::VerseTune, VERSE_UNDER_PEAK));
    changed_verse(&tune, context.plan.returns.of_verse(number))
}

/// The lead's fills in a verse that returns with them, in the breaths of its tune; empty in any other section.
pub(crate) fn verse_fills(
    part: SectionKind,
    number: i64,
    tune: &[TuneNote],
    context: &SectionTuneInputs<'_>,
) -> Vec<TuneNote> {
    let fills = context.plan.returns.of_verse(number).contains(&VerseChange::Fills);
    if part != SectionKind::Verse || !fills {
        return Vec::new();
    }
    fills_of(tune)
}

/// A pre-chorus's tune: the song's pre-chorus tune where it has one, else a reciting tune.
fn pre_chorus_tune_over(chords: &[Numeral], context: &SectionTuneInputs<'_>) -> Vec<TuneNote> {
    let Some(tune) = context.pre_chorus else {
        return reciting_tune(chords, context, DrawSource::PreChorusTune, PRE_CHORUS_UNDER_PEAK);
    };
    tune.over_bars(chords.len())
}

/// The song's main tune laid over a section of some bars, where it is laid over this part.
fn main_tune_over(
    context: &SectionTuneInputs<'_>,
    part: SectionKind,
    bars: usize,
) -> Option<Vec<TuneNote>> {
    context.chorus.filter(|tune| tune.part == part).and_then(|tune| tune.over_bars(bars))
}

/// A reciting tune drawn from its own source, kept a number of scale steps under the hook's peak.
fn reciting_tune(
    chords: &[Numeral],
    context: &SectionTuneInputs<'_>,
    source: DrawSource,
    under_peak: i64,
) -> Vec<TuneNote> {
    let ceiling = peak_of(context.main_idea) - under_peak;
    reciting_line(chords, ceiling, &mut context.draws.from(source))
}

/// The solo the lead plays over a section's chords, from the song's hook (235 A), as the song's plan says it solos.
pub(crate) fn solo_line(chords: &[Numeral], context: &SectionTuneInputs<'_>) -> Vec<TuneNote> {
    let mut generator = context.draws.from(DrawSource::SoloLine);
    written_solo(chords, &context.main_idea.notes, context.plan.solo, &mut generator)
}

/// The hook stated in every line.
fn repeated_hook(bars: usize, idea: &MainIdea) -> Vec<TuneNote> {
    (0..bars / LINE_BARS).flat_map(|line| moved(&idea.notes, line, 0)).collect()
}

/// The chorus: the hook in the odd lines, its answer in the even ones, the last landing home.
fn chorus_tune(chords: &[Numeral], idea: &MainIdea) -> Vec<TuneNote> {
    let lines = chords.len() / LINE_BARS;
    let mut notes = Vec::new();
    for line in 0..lines {
        if line.is_multiple_of(HOOK_AND_ANSWER_LINES) {
            notes.extend(moved(&idea.notes, line, 0));
            continue;
        }
        let mut answer = moved(&idea.notes, line, ANSWER_BELOW);
        settle(&mut answer, chords);
        if line + 1 == lines {
            land_home(&mut answer);
        }
        notes.extend(answer);
    }
    notes
}

/// A reciting tune: each line in the verse's own rhythm, never over a ceiling, mostly by step.
fn reciting_line(
    chords: &[Numeral],
    ceiling: i64,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let first_tones = chords.first().map(|chord| chord.tones_in_key()).unwrap_or_default();
    let mut step = nearest_tone(ceiling - VERSE_UNDER_PEAK, &first_tones).min(ceiling);
    let mut notes = Vec::new();
    for line in 0..chords.len() / LINE_BARS {
        notes.extend(verse_line(line, &mut step, ceiling, generator));
    }
    settle(&mut notes, chords);
    for note in &mut notes {
        note.step = note.step.min(ceiling);
    }
    notes
}

/// The hook's highest step, or the singer's middle home note where the hook has none.
fn peak_of(idea: &MainIdea) -> i64 {
    let middle = step_of(HOME_DEGREE, MIDDLE_OCTAVE);
    idea.notes.iter().map(|note| note.step).max().unwrap_or(middle)
}

/// One line of the verse in its own rhythm, each note a drawn move from the last, never over the ceiling.
fn verse_line(
    line: usize,
    step: &mut i64,
    ceiling: i64,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let offset = line * LINE_BARS * TICKS_IN_A_BAR;
    let mut notes = Vec::new();
    for (start, length) in VERSE_LINE {
        *step = (*step + *generator.choice(&VERSE_MOVES)).min(ceiling);
        notes.push(TuneNote {
            start: offset + eighths(start),
            length: eighths(length),
            step: *step,
        });
    }
    notes
}

/// The ending: the home note nearest the hook's last note, held through the first bar.
fn held_home(idea: &MainIdea) -> Vec<TuneNote> {
    let middle = step_of(HOME_DEGREE, MIDDLE_OCTAVE);
    let last = idea.notes.last().map_or(middle, |note| note.step);
    let step = nearest_tone(last, &[HOME_DEGREE]);
    vec![TuneNote { start: 0, length: TICKS_IN_A_BAR, step }]
}

/// Notes moved to a line of the section and a number of scale steps up or down.
fn moved(notes: &[TuneNote], line: usize, steps: i64) -> Vec<TuneNote> {
    let offset = line * LINE_BARS * TICKS_IN_A_BAR;
    notes
        .iter()
        .map(|note| TuneNote {
            start: note.start + offset,
            length: note.length,
            step: note.step + steps,
        })
        .collect()
}

/// The notes on beats 1 and 3 moved to the nearest tone of the chord under them.
fn settle(notes: &mut [TuneNote], chords: &[Numeral]) {
    for note in notes.iter_mut().filter(|note| note.start.is_multiple_of(TICKS_IN_A_STRONG_BEAT)) {
        if let Some(chord) = chords.get(note.start / TICKS_IN_A_BAR) {
            note.step = nearest_tone(note.step, &chord.tones_in_key());
        }
    }
}

/// The line's last note moved to the nearest home note.
fn land_home(notes: &mut [TuneNote]) {
    if let Some(last) = notes.last_mut() {
        last.step = nearest_tone(last.step, &[HOME_DEGREE]);
    }
}
