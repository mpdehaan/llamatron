// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's verse tune, written after its chorus and against it (WIZ-59.47; Temperley, "The Melodic-Harmonic
//! 'Divorce' in Rock", loose verse and tight chorus; Nobile, *Form as Harmony in Rock Music*): by the chorus's writer,
//! to a verse structure drawn from the subgenre's, eight bars of four lines. It is lower than the chorus (its highest
//! note at least two scale steps under the chorus's), busier (its line's rhythm the hook's with its longer notes split,
//! so that it has more notes a bar), it starts differently (after the downbeat where the hook starts on it), it never
//! closes, and it borrows from the hook only the one link its style allows. Its last line leads into the chorus: it
//! ends a step from the chorus's first strong note, under it where it can, or on degree 5 beneath it, and never home;
//! where a pre-chorus comes between, the pre-chorus leads into the chorus and the verse ends partly resolved.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::numeral::{Numeral, DEGREES_IN_A_SCALE};
use llamatron_music_theory::tune::{degree_of, TuneNote, TICKS_IN_AN_EIGHTH};
use llamatron_strings::labels;

use crate::chorus_methods::lines::{end, moved, Ending, LINES, LINE_TICKS, STRONG_BEAT_TICKS};
use crate::chorus_methods::phrase_structures::{written_chorus, ChorusInputs, PhraseStructure};
use crate::chorus_methods::writer::{rhythm_of, split_long, NewLineInputs, Rhythm, Writer};
use crate::chorus_tune::{ChorusLeadIn, ChorusTune};
use crate::contrast::ContrastStrengths;
use crate::section_tune::{SectionTune, TunePlan};
use crate::subgenre::TICKS_IN_A_BAR;

/// A third, in scale steps: how far under its ceiling the verse starts, and how far under the hook the verse's own
/// echoes and thinner figures of it sit.
const A_THIRD: i64 = 2;
/// How many times the rhythm's longer notes may be split to make it busy enough.
const MOST_SPLITS: usize = 3;
/// The degree a verse hands off on where a step from the chorus's first strong note will not do, and the home note it
/// never ends on.
const HAND_OFF_DEGREE: i64 = 5;
const HOME_DEGREE: i64 = 1;
/// A thinner figure keeps every other note.
const EVERY_OTHER: usize = 2;

/// The link a verse has to its song's hook: one at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerseLink {
    /// Nothing but the frame: contrast alone carries the song.
    Nothing,
    /// The hook's first bar's rhythm, once, in the verse's last line, on lower notes.
    SharedRhythm,
    /// The hook's contour inverted: where the hook rises, the verse's line falls.
    InvertedContour,
    /// The hook's figure on fewer notes and lower: songs whose verse and chorus share their chords.
    SimplifiedHook,
}

/// The links a verse may have to the hook, in the order a person is offered them, each by the name a person sees.
impl ClosedSet for VerseLink {
    const ALL: &'static [VerseLink] = &[
        VerseLink::Nothing,
        VerseLink::SharedRhythm,
        VerseLink::InvertedContour,
        VerseLink::SimplifiedHook,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_VERSE_LINK_NONE,
        labels::MSG_WIZARD_VERSE_LINK_SHARED_RHYTHM,
        labels::MSG_WIZARD_VERSE_LINK_INVERTED_CONTOUR,
        labels::MSG_WIZARD_VERSE_LINK_SIMPLIFIED_HOOK,
    ];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(labels::MSG_WIZARD_VERSE_LINK_NONE);
}

/// What the verse tune is written from: the chorus's writer, the verse's chords for eight bars, its structure, its link
/// to the hook, and how the chorus is reached.
pub(crate) struct VerseInputs<'a> {
    pub(crate) writer: &'a dyn Writer,
    pub(crate) chords: &'a [Numeral],
    pub(crate) structure: PhraseStructure,
    pub(crate) verse_link: VerseLink,
    pub(crate) arrival: ChorusLeadIn,
    /// How far under the chorus and how much busier the verse stands, by the subgenre's strengths.
    pub(crate) contrast: ContrastStrengths,
}

/// The song's verse tune, eight bars.
pub type VerseTune = SectionTune<VersePlan>;

/// What the verse tune is written to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VersePlan {
    pub structure: PhraseStructure,
}

/// The verse tune, written against the song's chorus tune.
pub(crate) fn written_verse_tune(
    frame: &VerseInputs<'_>,
    chorus: &ChorusTune,
    generator: &mut MersenneTwister,
) -> VerseTune {
    let ceiling = peak_of(&chorus.notes).min(peak_of(&chorus.plan.hook))
        - frame.contrast.verse_under_the_chorus();
    let writer = verse_writer(frame, chorus, ceiling);
    let request = ChorusInputs::new(frame.chords, &writer, frame.structure);
    let mut notes = written_chorus(&request, generator);
    endings_under(&mut notes, frame.structure, ceiling);
    let last_chord = frame.chords.last().map(|chord| chord.tones_in_key()).unwrap_or_default();
    let handing = HandOff { chorus, arrival: frame.arrival, ceiling, last_chord };
    handing.applied(&mut notes);
    VerseTune { plan: VersePlan { structure: frame.structure }, notes }
}

/// The chorus's writer as it writes the verse under a ceiling, on the verse's busier rhythm.
fn verse_writer<'a>(
    frame: &VerseInputs<'a>,
    chorus: &'a ChorusTune,
    ceiling: i64,
) -> VerseWriter<'a> {
    let busier_by = frame.contrast.verse_busier_by();
    VerseWriter {
        inner: frame.writer,
        rhythm: verse_rhythm(&chorus.plan.hook, chorus.notes.len(), busier_by),
        ceiling,
        verse_link: frame.verse_link,
        hook: &chorus.plan.hook,
    }
}

fn peak_of(notes: &[TuneNote]) -> i64 {
    notes.iter().map(|note| note.step).max().unwrap_or(0)
}

/// The verse line's rhythm: the hook's, its longer notes split until the verse has enough more notes a bar than the
/// chorus, its first note moved after the downbeat where the hook starts on it.
fn verse_rhythm(hook: &[TuneNote], chorus_notes: usize, busier_by: f64) -> Rhythm {
    let wanted = (chorus_notes as f64 / LINES as f64 * busier_by).ceil() as usize;
    let mut rhythm = rhythm_of(hook);
    for _ in 0..MOST_SPLITS {
        if rhythm.len() >= wanted {
            break;
        }
        rhythm = split_long(&rhythm);
    }
    after_the_downbeat(rhythm)
}

/// A rhythm whose first note, where it starts on the downbeat, starts an eighth later and ends where it ended; one no
/// longer than that eighth is left out, the note after it then the first.
fn after_the_downbeat(mut rhythm: Rhythm) -> Rhythm {
    match rhythm.first().copied() {
        Some((0, length)) if length > TICKS_IN_AN_EIGHTH => {
            rhythm[0] = (TICKS_IN_AN_EIGHTH, length - TICKS_IN_AN_EIGHTH);
        }
        Some((0, _)) => {
            rhythm.remove(0);
        }
        _ => {}
    }
    rhythm
}

/// How the verse hands off to its chorus: the chorus, how it is reached, the verse's ceiling, and the tones of its last
/// chord.
struct HandOff<'a> {
    chorus: &'a ChorusTune,
    arrival: ChorusLeadIn,
    ceiling: i64,
    last_chord: Vec<i64>,
}

impl HandOff<'_> {
    /// The verse's last line handing off: after the verse, into the chorus's first strong note, or its first where none
    /// is strong, as in a tune set into a riff's gaps; after a pre-chorus, ending partly resolved.
    fn applied(&self, notes: &mut [TuneNote]) {
        if self.arrival == ChorusLeadIn::AfterPreChorus {
            ended_half(notes, self.ceiling);
            return;
        }
        let sung = &self.chorus.notes;
        let strong = sung.iter().find(|note| note.start.is_multiple_of(STRONG_BEAT_TICKS));
        if let (Some(target), Some(last)) = (strong.or(sung.first()), notes.last_mut()) {
            last.step = self.handing_step(target.step);
        }
    }

    /// The step the verse hands off on, a tone of the verse's last chord at or under the ceiling: a step under the
    /// chorus's first strong note, else a step over it, else degree 5 beneath it, else the chord's nearest tone beneath
    /// it; never the home note, since a verse never closes.
    fn handing_step(&self, target: i64) -> i64 {
        let fits = |step: &i64| {
            let degree = degree_of(*step);
            *step <= self.ceiling && degree != HOME_DEGREE && self.last_chord.contains(&degree)
        };
        let from = target.min(self.ceiling + 1);
        let mut beneath = (from - DEGREES_IN_A_SCALE..from).rev().filter(fits);
        let five = beneath.clone().find(|step| degree_of(*step) == HAND_OFF_DEGREE);
        let a_step_away = [target - 1, target + 1].into_iter().find(fits);
        a_step_away.or(five).or(beneath.next()).unwrap_or(self.ceiling)
    }
}

/// Each line's last note, where its ending has carried it over the ceiling, on the nearest degree of the same ending at
/// or under it, so that the verse never reaches into the chorus's register.
fn endings_under(notes: &mut [TuneNote], structure: PhraseStructure, ceiling: i64) {
    for (line, asked) in structure.lines().iter().enumerate() {
        let lines_last = notes.iter().rposition(|note| note.start / LINE_TICKS == line);
        let Some(last) = lines_last.and_then(|place| notes.get_mut(place)) else {
            continue;
        };
        if last.step > ceiling {
            last.step = highest_of(asked.ending.degrees(), ceiling);
        }
    }
}

/// The highest step at or under a ceiling that falls on one of some degrees.
fn highest_of(degrees: &[i64], ceiling: i64) -> i64 {
    (ceiling - DEGREES_IN_A_SCALE..=ceiling)
        .rev()
        .find(|step| degrees.contains(&degree_of(*step)))
        .unwrap_or(ceiling)
}

/// A verse's last line ended partly resolved, leading into the pre-chorus: its last note on the nearest degree 3 or 5
/// at or under the verse's ceiling, so that the verse never reaches into the chorus's register.
fn ended_half(notes: &mut [TuneNote], ceiling: i64) {
    let last_line = LINES - 1;
    let Some(from) = notes.iter().position(|note| note.start / LINE_TICKS == last_line) else {
        return;
    };
    end(&mut notes[from..], Ending::PartlyResolved);
    let Some(last) = notes.last_mut().filter(|last| last.step > ceiling) else {
        return;
    };
    last.step = highest_of(Ending::PartlyResolved.degrees(), ceiling);
}

/// The chorus's writer, writing a verse: each line on the verse's own busy rhythm, the answer with new notes from where
/// the line ends, lowered whole under the ceiling, the link to the hook made where the style allows one.
struct VerseWriter<'a> {
    inner: &'a dyn Writer,
    rhythm: Rhythm,
    ceiling: i64,
    verse_link: VerseLink,
    hook: &'a [TuneNote],
}

impl VerseWriter<'_> {
    /// Notes moved down whole until none is above the ceiling.
    fn lowered(&self, notes: Vec<TuneNote>) -> Vec<TuneNote> {
        let over = peak_of(&notes) - self.ceiling;
        if over <= 0 {
            return notes;
        }
        notes.into_iter().map(|note| TuneNote { step: note.step - over, ..note }).collect()
    }

    /// The verse's opening line as its link to the hook shapes it.
    fn linked(&self, line: Vec<TuneNote>) -> Vec<TuneNote> {
        match self.verse_link {
            VerseLink::Nothing | VerseLink::SharedRhythm => line,
            VerseLink::InvertedContour => turned_over(&line, self.hook),
            VerseLink::SimplifiedHook => thinner(self.hook),
        }
    }
}

impl Writer for VerseWriter<'_> {
    fn hook(&self, chords: &[Numeral], generator: &mut MersenneTwister) -> Vec<TuneNote> {
        let from = self.ceiling - A_THIRD;
        let line = NewLineInputs { rhythm: &self.rhythm, from, chords };
        let written = self.inner.notes_on(&line, generator);
        self.lowered(self.linked(written))
    }

    fn answer(
        &self,
        hook: &[TuneNote],
        chords: &[Numeral],
        generator: &mut MersenneTwister,
    ) -> Vec<TuneNote> {
        let from = hook.last().map_or(self.ceiling, |note| note.step);
        let line = NewLineInputs { rhythm: &self.rhythm, from, chords };
        let answer = self.inner.notes_on(&line, generator);
        let answer = if self.verse_link == VerseLink::SharedRhythm {
            echoed(&answer, self.hook)
        } else {
            answer
        };
        self.lowered(answer)
    }

    fn notes_on(&self, line: &NewLineInputs<'_>, generator: &mut MersenneTwister) -> Vec<TuneNote> {
        self.lowered(self.inner.notes_on(line, generator))
    }
}

/// A line whose moves go the other way from the hook's: where the hook goes up from its first note to its last, the
/// line comes down by the same moves, and the other way about.
fn turned_over(line: &[TuneNote], hook: &[TuneNote]) -> Vec<TuneNote> {
    let rises = match (hook.first(), hook.last()) {
        (Some(first), Some(last)) => last.step > first.step,
        _ => return line.to_vec(),
    };
    let Some(first) = line.first().map(|note| note.step) else {
        return line.to_vec();
    };
    let line_rises = line.last().is_some_and(|last| last.step > first);
    if rises != line_rises {
        return line.to_vec();
    }
    line.iter().map(|note| TuneNote { step: 2 * first - note.step, ..*note }).collect()
}

/// The hook's first bar on fewer notes, every other one, a third lower.
fn thinner(hook: &[TuneNote]) -> Vec<TuneNote> {
    let first_bar: Vec<TuneNote> =
        hook.iter().filter(|note| note.start < TICKS_IN_A_BAR).copied().collect();
    let mut kept: Vec<TuneNote> = first_bar.iter().step_by(EVERY_OTHER).copied().collect();
    for (place, note) in kept.iter_mut().enumerate() {
        let next = first_bar
            .iter()
            .step_by(EVERY_OTHER)
            .nth(place + 1)
            .map_or(LINE_TICKS, |each| each.start);
        note.length = next - note.start;
        note.step -= A_THIRD;
    }
    kept
}

/// An answer whose second bar takes the hook's first bar's rhythm, once, on the answer's own notes.
fn echoed(answer: &[TuneNote], hook: &[TuneNote]) -> Vec<TuneNote> {
    let head: Vec<TuneNote> =
        answer.iter().filter(|note| note.start < TICKS_IN_A_BAR).copied().collect();
    let steps: Vec<i64> = answer.iter().map(|note| note.step).collect();
    let echo =
        hook.iter().filter(|note| note.start < TICKS_IN_A_BAR).enumerate().map(|(place, note)| {
            TuneNote {
                start: note.start + TICKS_IN_A_BAR,
                length: note.length,
                step: steps.get(place).copied().unwrap_or(note.step) - A_THIRD,
            }
        });
    head.into_iter().chain(echo).collect()
}

/// A tune's first bars, their last note on the step the whole tune ends on.
fn first_bars(notes: &[TuneNote], bars: usize) -> Vec<TuneNote> {
    let is_in_them = |note: &&TuneNote| note.start < bars * TICKS_IN_A_BAR;
    let mut lines: Vec<TuneNote> = notes.iter().filter(is_in_them).copied().collect();
    if let (Some(last), Some(hand_off)) = (lines.last_mut(), notes.last()) {
        last.step = hand_off.step;
    }
    lines
}

impl TunePlan for VersePlan {
    /// Eight bars as written, sixteen as the eight twice, four as the verse's first two lines, ending on the step the
    /// verse ends on, which hands off to what follows it.
    fn over_bars(&self, notes: &[TuneNote], bars: usize) -> Option<Vec<TuneNote>> {
        let verse_bars = LINES * LINE_TICKS / TICKS_IN_A_BAR;
        let half = verse_bars / 2;
        if bars == half {
            return Some(first_bars(notes, half));
        }
        if !bars.is_multiple_of(verse_bars) {
            return None;
        }
        let statements = bars / verse_bars;
        Some(
            (0..statements)
                .flat_map(|time| moved(notes, time * verse_bars * TICKS_IN_A_BAR, 0))
                .collect(),
        )
    }
}
