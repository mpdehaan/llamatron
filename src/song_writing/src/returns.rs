// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a verse changes when it returns (WIZ-59.49): every verse after the first takes one change or two, drawn by
//! weight (judgment): new pickups rising into its lines, the longest note of each line split in two, two short notes
//! joined, the lead filling the breath at each line's end, or, where the wizard drew the form and the verse is whole
//! statements of its tune, half its length. A verse that carries the song's main tune keeps its notes, since the hook's
//! rhythm never changes. A person may pick a returning verse's first variation and its second, or no second.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::tune::{eighths, TuneNote, TICKS_IN_AN_EIGHTH};
use llamatron_strings::labels;

use crate::chart::{Section, SectionKind};
use crate::choices::section::{self, ChosenSection};
use crate::chorus_methods::lines::LINE_TICKS;
use crate::constants::draw_sources::DrawSource;
use crate::draws::SeededPicks;
use crate::shares::{share, Weighted, WeightedChoices};

/// A variation a returning verse takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerseVariation {
    NewPickups,
    SplitNotes,
    JoinedNotes,
    Fills,
    HalfLength,
}

/// The variations a person picks among for a returning verse: every variation but half length, which a verse's bars
/// make.
pub const PICKED_VARIATIONS: [VerseVariation; 4] = [
    VerseVariation::NewPickups,
    VerseVariation::SplitNotes,
    VerseVariation::JoinedNotes,
    VerseVariation::Fills,
];

/// Every variation, each by the name a person sees.
impl ClosedSet for VerseVariation {
    const ALL: &'static [VerseVariation] = &[
        VerseVariation::NewPickups,
        VerseVariation::SplitNotes,
        VerseVariation::JoinedNotes,
        VerseVariation::Fills,
        VerseVariation::HalfLength,
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_VARIATION_PICKUPS,
        labels::MSG_WIZARD_VARIATION_SPLIT_NOTES,
        labels::MSG_WIZARD_VARIATION_JOINED_NOTES,
        labels::MSG_WIZARD_VARIATION_LEAD_FILLS,
        labels::MSG_WIZARD_VARIATION_HALF_LENGTH,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// A person's second variation for a returning verse: another variation, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SecondVariation {
    Also(VerseVariation),
    Nothing,
}

/// The second variations a person picks among, none first, each by the name a person sees.
impl ClosedSet for SecondVariation {
    const ALL: &'static [SecondVariation] = &[
        SecondVariation::Nothing,
        SecondVariation::Also(VerseVariation::NewPickups),
        SecondVariation::Also(VerseVariation::SplitNotes),
        SecondVariation::Also(VerseVariation::JoinedNotes),
        SecondVariation::Also(VerseVariation::Fills),
    ];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_VARIATION_NONE,
        labels::MSG_WIZARD_VARIATION_PICKUPS,
        labels::MSG_WIZARD_VARIATION_SPLIT_NOTES,
        labels::MSG_WIZARD_VARIATION_JOINED_NOTES,
        labels::MSG_WIZARD_VARIATION_LEAD_FILLS,
    ];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(labels::MSG_WIZARD_VARIATION_NONE);
}

/// How often each variation is drawn (judgment).
static VARIATION_SHARES: [Weighted<VerseVariation>; 5] = [
    share(VerseVariation::NewPickups, 25.0),
    share(VerseVariation::SplitNotes, 20.0),
    share(VerseVariation::JoinedNotes, 15.0),
    share(VerseVariation::Fills, 25.0),
    share(VerseVariation::HalfLength, 15.0),
];
const VARIATIONS: WeightedChoices<VerseVariation> = WeightedChoices::new(&VARIATION_SHARES);
/// The chance a returning verse takes a second variation (judgment).
const SECOND_VARIATION_CHANCE: f64 = 0.4;
/// The number of the first verse that returns, counted from 1.
const SECOND_VERSE: i64 = 2;
/// The bars of one statement of the verse's tune: a verse of whole statements may return at half its length.
const VERSE_TUNE_BARS: usize = 8;
/// The pickups' length, two eighths rising by step into the line's first note, and the steps under it they start.
const PICKUP_TICKS: usize = eighths(2);
const PICKUP_STEPS: [i64; 2] = [-2, -1];
/// The shortest note split in two, and the longest a joined note is made from.
const SPLIT_LEAST: usize = eighths(2);
const JOINED_MOST: usize = eighths(1);
/// The lead's fill: the shortest breath it fills, and the steps over the line's last note it plays, falling to it.
const FILL_LEAST: usize = eighths(2);
const FILL_STEPS: [i64; 3] = [2, 1, 0];

/// Whether a song's returning verses may be halved: in a form the wizard drew whose verses carry no refrain; not in a
/// person's own form, which stands, nor where halving would cut the refrain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VerseLength {
    MayHalve,
    Kept,
}

/// The variations each returning verse of a song takes, the second verse's first: as drawn, and as taken, a person's
/// choices over the drawn ones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct VerseReturns {
    drawn: Vec<Vec<VerseVariation>>,
    variations: Vec<Vec<VerseVariation>>,
}

impl VerseReturns {
    /// The variations of every verse after the first in a form, drawn.
    pub(crate) fn drawn(
        form: &[ChosenSection],
        length: VerseLength,
        draws: &SeededPicks,
    ) -> VerseReturns {
        let mut generator = draws.from(DrawSource::VERSE_RETURNS);
        let verses: Vec<&ChosenSection> =
            form.iter().filter(|own| own.section().part == SectionKind::Verse).collect();
        let drawn: Vec<Vec<VerseVariation>> = verses
            .iter()
            .skip(1)
            .map(|own| {
                own.kept_or(drawn_variations(may_halve(length, own.section().bars), &mut generator))
            })
            .collect();
        let variations = verses
            .iter()
            .skip(1)
            .zip(&drawn)
            .map(|(own, drawn)| own.variations_over(drawn))
            .collect();
        VerseReturns { drawn, variations }
    }

    /// The variations the wizard drew for a section: a verse's by its number, none for any other section.
    pub(crate) fn drawn_of(&self, section: &Section) -> &[VerseVariation] {
        if section.part == SectionKind::Verse {
            self.drawn_of_verse(section.number)
        } else {
            &[]
        }
    }

    /// The variations the wizard drew for a verse, by its number among the verses, counted from 1: none for the first.
    pub(crate) fn drawn_of_verse(&self, number: i64) -> &[VerseVariation] {
        let returns = usize::try_from(number - SECOND_VERSE).ok();
        returns.and_then(|place| self.drawn.get(place)).map_or(&[], Vec::as_slice)
    }

    /// The variations a verse takes, by its number among the verses, counted from 1: none for the first.
    pub(crate) fn of_verse(&self, number: i64) -> &[VerseVariation] {
        let returns = usize::try_from(number - SECOND_VERSE).ok();
        returns.and_then(|place| self.variations.get(place)).map_or(&[], Vec::as_slice)
    }

    /// A form with each verse that returns at half length halved.
    pub(crate) fn shortened(&self, mut form: Vec<ChosenSection>) -> Vec<ChosenSection> {
        let verses = form.iter_mut().filter(|own| own.section().part == SectionKind::Verse);
        for (number, own) in (1..).zip(verses) {
            let bars = self.bars_of(number, own.section().bars);
            // The program's own value, half the wizard's form's bars, so a refusal is not guarded against.
            let _ = own.set(&section::BARS, Some(bars as i64));
        }
        form
    }

    /// A verse's bars as it returns: half where it returns at half length.
    fn bars_of(&self, number: i64, bars: usize) -> usize {
        if self.of_verse(number).contains(&VerseVariation::HalfLength) {
            bars / 2
        } else {
            bars
        }
    }
}

/// Whether a verse may return at half length: where the song's verses may be halved and it is whole statements of
/// its tune.
fn may_halve(length: VerseLength, bars: usize) -> bool {
    length == VerseLength::MayHalve && bars.is_multiple_of(VERSE_TUNE_BARS)
}

/// One variation or two for a returning verse, half length only where the verse may be halved.
fn drawn_variations(halves: bool, generator: &mut MersenneTwister) -> Vec<VerseVariation> {
    let allowed = |variation: &VerseVariation| halves || *variation != VerseVariation::HalfLength;
    let first = *VARIATIONS.draw_among(allowed, generator).unwrap_or(&VerseVariation::NewPickups);
    let mut variations = vec![first];
    if generator.random() < SECOND_VARIATION_CHANCE {
        let other = |variation: &VerseVariation| allowed(variation) && *variation != first;
        variations.extend(VARIATIONS.draw_among(other, generator).copied());
    }
    variations
}

/// A returning verse's notes with its variations of notes made. Where the verse keeps its length and the variations
/// drawn find nothing to change in its notes, the first variation of notes that does, so that it never returns the
/// same: the lead's fills may find no breath to fill.
pub(crate) fn varied_verse(notes: &[TuneNote], variations: &[VerseVariation]) -> Vec<TuneNote> {
    if variations.is_empty() {
        return notes.to_vec();
    }
    let changed =
        variations.iter().fold(notes.to_vec(), |changed, variation| variation.applied(&changed));
    if changed != notes || variations.contains(&VerseVariation::HalfLength) {
        return changed;
    }
    NOTE_VARIATIONS
        .iter()
        .map(|variation| variation.applied(notes))
        .find(|fallback| fallback != notes)
        .unwrap_or(changed)
}

/// The variations made to a verse's own notes, in the order a verse that finds nothing to change tries them.
const NOTE_VARIATIONS: [VerseVariation; 3] =
    [VerseVariation::NewPickups, VerseVariation::SplitNotes, VerseVariation::JoinedNotes];

impl VerseVariation {
    /// A verse's notes with this variation made, where it changes the notes.
    fn applied(self, notes: &[TuneNote]) -> Vec<TuneNote> {
        match self {
            VerseVariation::NewPickups => with_pickups(notes),
            VerseVariation::SplitNotes => by_line(notes, split_longest),
            VerseVariation::JoinedNotes => by_line(notes, join_shortest),
            VerseVariation::Fills | VerseVariation::HalfLength => notes.to_vec(),
        }
    }
}

/// The notes of each line changed by a function of the line.
fn by_line(notes: &[TuneNote], change: fn(&[TuneNote]) -> Vec<TuneNote>) -> Vec<TuneNote> {
    lines_of(notes).iter().flat_map(|line| change(line)).collect()
}

/// The notes grouped into their lines of two bars, in order.
fn lines_of(notes: &[TuneNote]) -> Vec<Vec<TuneNote>> {
    let mut lines: Vec<Vec<TuneNote>> = Vec::new();
    for note in notes {
        let line = note.start / LINE_TICKS;
        if lines.len() <= line {
            lines.resize(line + 1, Vec::new());
        }
        lines[line].push(*note);
    }
    lines
}

/// Two eighths rising by step into the first note of each line after the first, where the breath before it is free.
fn with_pickups(notes: &[TuneNote]) -> Vec<TuneNote> {
    let mut changed = notes.to_vec();
    for line in lines_of(notes).iter().skip(1) {
        let Some(first) = line.first() else {
            continue;
        };
        changed.extend(pickups_into(first, notes));
    }
    changed.sort_by_key(|note| note.start);
    changed
}

/// The pickups into a line's first note, where no note sounds in the beat before its line starts.
fn pickups_into(first: &TuneNote, notes: &[TuneNote]) -> Vec<TuneNote> {
    let line_start = first.start - first.start % LINE_TICKS;
    let Some(start) = line_start.checked_sub(PICKUP_TICKS) else {
        return Vec::new();
    };
    if notes.iter().any(|note| note.end() > start && note.start < line_start) {
        return Vec::new();
    }
    PICKUP_STEPS
        .iter()
        .enumerate()
        .map(|(place, below)| TuneNote {
            start: start + place * TICKS_IN_AN_EIGHTH,
            length: TICKS_IN_AN_EIGHTH,
            step: first.step + below,
        })
        .collect()
}

/// A line with its longest note of a beat or more split into two on the same step.
fn split_longest(line: &[TuneNote]) -> Vec<TuneNote> {
    let longest = line
        .iter()
        .enumerate()
        .filter(|(_, note)| note.length >= SPLIT_LEAST)
        .max_by_key(|(_, note)| note.length);
    let Some((place, note)) = longest else {
        return line.to_vec();
    };
    let first = note.length / SPLIT_LEAST * TICKS_IN_AN_EIGHTH;
    let halves = [
        TuneNote { length: first, ..*note },
        TuneNote { start: note.start + first, length: note.length - first, ..*note },
    ];
    let mut changed = line.to_vec();
    changed.splice(place..=place, halves);
    changed
}

/// A line with its first two short notes in a row joined into one, the first's step held through both.
fn join_shortest(line: &[TuneNote]) -> Vec<TuneNote> {
    let pair = line.windows(PAIR).position(|pair| {
        pair[0].length <= JOINED_MOST
            && pair[1].length <= JOINED_MOST
            && pair[0].end() == pair[1].start
    });
    let Some(place) = pair else {
        return line.to_vec();
    };
    let mut changed = line.to_vec();
    changed[place].length += changed[place + 1].length;
    changed.remove(place + 1);
    changed
}

/// The lead's fills in a returning verse: in the breath after each line's last note, notes falling by step to it.
pub(crate) fn fills_of(notes: &[TuneNote]) -> Vec<TuneNote> {
    lines_of(notes)
        .iter()
        .enumerate()
        .flat_map(|(place, line)| fill_after(line, (place + 1) * LINE_TICKS))
        .collect()
}

/// The fill in the breath between a line's last note and the line's end, where the breath is a beat or longer.
fn fill_after(line: &[TuneNote], line_end: usize) -> Vec<TuneNote> {
    let Some(last) = line.last() else {
        return Vec::new();
    };
    let start = last.end().next_multiple_of(TICKS_IN_AN_EIGHTH);
    let breath = line_end.saturating_sub(start);
    if breath < FILL_LEAST {
        return Vec::new();
    }
    let count = (breath / TICKS_IN_AN_EIGHTH).min(FILL_STEPS.len());
    FILL_STEPS[FILL_STEPS.len() - count..]
        .iter()
        .enumerate()
        .map(|(place, over)| TuneNote {
            start: start + place * TICKS_IN_AN_EIGHTH,
            length: TICKS_IN_AN_EIGHTH,
            step: last.step + over,
        })
        .collect()
}
