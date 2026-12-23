// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of how a tune is laid out in lines, section by section: the checks of the phrasing note, each the share
//! of songs or sections that pass it. How a section closes or hands on is with the moments.

use std::collections::BTreeSet;

use llamatron_math::constants::units::PAIR;
use llamatron_music_theory::tune::{TuneNote, TICKS_IN_AN_EIGHTH};
use llamatron_song_writing::chart::SectionKind;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;

use super::heard::{
    median, one_if, share_of, share_where, HeardSection, HeardSong, BEAT_TICKS, LINE_BARS,
};
use super::hook::{is_hook, rest_after, rhythm, starts_shared};
use super::measure::NumberFormat::InAHundred;
use super::measure::{Goal, Measure, MeasureGroup};

/// A gap that ends a line is this many times the section's middle gap, as is a last note that ends one.
const GAP_THAT_ENDS_A_LINE: usize = 2;
/// The least share of a section in which the tune rests.
const LEAST_REST: f64 = 0.1;
/// A short line has this share of a long one's notes at most; two lines that pair differ by this many at most.
const SHORT_LINE: f64 = 0.6;
const PAIRED_WITHIN: usize = 2;
/// The most notes of a short hook and of a tag, and the fewest of a running line.
const MOST_SHORT_HOOK_NOTES: usize = 3;
const MOST_TAG_NOTES: usize = 5;
const FEWEST_RUNNING_NOTES: usize = 6;
/// How many times a short hook's rhythm returns.
const HOOK_RETURNS: usize = 2;
/// How far apart two sections are in each of the five ways they can differ.
const PACE_APART: f64 = 0.15;
const LONG_NOTES_APART: f64 = 0.15;
const HEIGHT_APART: i64 = 3;
/// In how many of the five ways a chorus differs from its verse, and a pre-chorus or a bridge.
const CHORUS_DIFFERS_IN: usize = 3;
const OTHERS_DIFFER_IN: usize = 2;
/// The share of places two rising lines have in common, and the most a bridge shares with the hook.
const RISING_LINES_SHARE: f64 = 0.8;
const BRIDGE_SHARES: f64 = 0.5;
/// The share of a line's stresses on beats 1 and 3 or an eighth before.
const STRESSES_IN_PLACE: f64 = 0.7;
const HALF_BAR: usize = TICKS_IN_A_BAR / 2;
const HOME_DEGREE: i64 = 1;

pub(super) static PHRASES: MeasureGroup = MeasureGroup {
    heading: "The tune's lines (the phrasing note's checks, by number)",
    measures: &[
        Measure::of_each_song(
            "1 The tune breathes",
            "The sections in which no run of the tune goes on past two bars (four in a chorus, bridge or solo) with no \
gap, and the tune rests a tenth of the time or more.",
            (InAHundred, Goal::Unset),
            |song| share_where(&sung_sections(song), |section| breathes(section)),
        ),
        Measure::of_each_song(
            "2 Lines are paired or answered",
            "The sections in which one line is much shorter than the longest, or each two lines are of one length.",
            (InAHundred, Goal::Unset),
            |song| share_where(&sung_sections(song), |section| is_paired_or_answered(section)),
        ),
        Measure::of_each_song(
            "3 A chorus has a short hook",
            "The songs whose first main section starts or ends on a unit of three notes or fewer that ends long or \
before a rest and comes back twice.",
            (InAHundred, Goal::Unset),
            |song| song.main_sections().first().map(|section| one_if(has_short_hook(section))),
        ),
        Measure::of_each_song(
            "4 A chorus has a running line",
            "The songs whose first main section has a line of six notes or more, half a beat apart or closer; an anthem \
or a ballad may have none.",
            (InAHundred, Goal::Unset),
            |song| {
                let lines = song.main_sections().first()?.sung_lines();
                Some(one_if(lines.iter().any(|line| is_running(line))))
            },
        ),
        Measure::of_each_song(
            "5 Sections differ from the verse",
            "The choruses, pre-choruses and bridges whose tune differs from the verse's in enough of five ways: pace, \
long notes, height, line lengths and where the first line starts.",
            (InAHundred, Goal::Unset),
            sections_that_differ,
        ),
        Measure::of_each_song(
            "6 A pre-chorus rises",
            "The pre-choruses whose lines start and peak higher one after another, share their rhythm, and end away \
from home.",
            (InAHundred, Goal::Unset),
            |song| share_where(&song.sections_of(SectionKind::PreChorus), |section| rises(section)),
        ),
        Measure::of_each_song(
            "7 A bridge contrasts",
            "The bridges whose rhythm shares under half its places with the hook's, whose first note starts elsewhere \
than the chorus's, and which end away from home.",
            (InAHundred, Goal::Unset),
            bridges_that_contrast,
        ),
        Measure::of_each_song(
            "8 Stresses in place",
            "The lines whose long notes and first notes after a rest fall seven times in ten on beat 1 or 3 or an \
eighth before.",
            (InAHundred, Goal::Unset),
            lines_with_stresses_in_place,
        ),
        Measure::of_each_song(
            "9 Tags share a rhythm",
            "The sections with two or more short tags in which all of them but one at most have one rhythm.",
            (InAHundred, Goal::Unset),
            |song| {
                let tags: Vec<_> = sung_sections(song).into_iter().map(tags_of).collect();
                let several: Vec<_> = tags.iter().filter(|tags| tags.len() > 1).collect();
                share_where(&several, |tags| share_one_rhythm(tags))
            },
        ),
        Measure::of_each_song(
            "10 Peaks in order",
            "The songs whose verse peaks under the chorus, whose pre-chorus peaks no higher than the chorus, and whose \
highest note is in the hook, the bridge or the last chorus.",
            (InAHundred, Goal::Unset),
            |song| peaks_in_order(song).map(one_if),
        ),
        Measure::of_each_song(
            "11 The ending is made longer",
            "The songs whose last main section is longer than the first, and whose last note is the home note, on beat \
1 or 3, as long as any in the song.",
            (InAHundred, Goal::Unset),
            |song| ending_is_longer(song).map(one_if),
        ),
    ],
};

fn sung_sections(song: &HeardSong) -> Vec<&HeardSection> {
    song.sections
        .iter()
        .filter(|section| !section.tune.is_empty())
        .collect()
}

/// The middle distance between the starts of a tune's notes; none of fewer than two.
fn middle_gap(tune: &[TuneNote]) -> Option<usize> {
    let mut gaps: Vec<usize> = tune
        .windows(PAIR)
        .map(|pair| pair[1].start - pair[0].start)
        .collect();
    gaps.sort_unstable();
    gaps.get(gaps.len() / 2).copied()
}

/// The ticks each run of the tune lasts, a run ending where a gap clearly larger than the others, or a note clearly
/// longer, ends a line.
fn runs(tune: &[TuneNote]) -> Vec<usize> {
    let (Some(first), Some(gap)) = (tune.first(), middle_gap(tune)) else {
        return Vec::new();
    };
    let mut lengths: Vec<usize> = tune.iter().map(|note| note.length).collect();
    lengths.sort_unstable();
    let long = lengths[lengths.len() / 2] * GAP_THAT_ENDS_A_LINE;
    let (mut runs, mut run_start) = (Vec::new(), first.start);
    for pair in tune.windows(PAIR) {
        let silence = pair[1].start.saturating_sub(pair[0].end());
        let is_wide = pair[1].start - pair[0].start >= gap * GAP_THAT_ENDS_A_LINE;
        if (is_wide && silence >= TICKS_IN_AN_EIGHTH) || pair[0].length >= long {
            runs.push(pair[0].end() - run_start);
            run_start = pair[1].start;
        }
    }
    runs.push(tune[tune.len() - 1].end() - run_start);
    runs
}

fn breathes(section: &HeardSection) -> bool {
    let is_short = matches!(section.part, SectionKind::Verse | SectionKind::PreChorus);
    let most_bars = if is_short { LINE_BARS } else { LINE_BARS * 2 };
    let rests = section.tune_rest().is_some_and(|rest| rest >= LEAST_REST);
    rests
        && runs(&section.tune)
            .into_iter()
            .all(|run| run <= most_bars * TICKS_IN_A_BAR)
}

fn is_paired_or_answered(section: &HeardSection) -> bool {
    let counts: Vec<usize> = section.sung_lines().iter().map(Vec::len).collect();
    let longest = counts.iter().copied().max().unwrap_or(0) as f64;
    let has_answer = counts
        .iter()
        .any(|count| *count as f64 <= longest * SHORT_LINE);
    has_answer
        || counts
            .chunks(PAIR)
            .all(|pair| pair[0].abs_diff(pair[pair.len() - 1]) <= PAIRED_WITHIN)
}

/// The starts of a line's first notes, counted from the first, where they make a short hook: they last a bar at most
/// and end on a note of two beats or before half a beat of rest.
fn short_hook(line: &[TuneNote], notes: usize) -> Option<Vec<usize>> {
    let unit = line.get(..notes)?;
    let (first, last) = (unit.first()?, unit.last()?);
    let next = line
        .get(notes)
        .map_or(TICKS_IN_A_BAR * LINE_BARS, |note| note.start);
    let ends = last.length >= HALF_BAR || next.saturating_sub(last.end()) >= TICKS_IN_AN_EIGHTH;
    let fits = last.start - first.start < TICKS_IN_A_BAR;
    (ends && fits).then(|| unit.iter().map(|note| note.start - first.start).collect())
}

fn has_short_hook(section: &HeardSection) -> bool {
    let lines = section.sung_lines();
    let comes_back = |line: &Vec<TuneNote>| {
        (1..=MOST_SHORT_HOOK_NOTES).any(|notes| {
            let unit = short_hook(line, notes);
            let same = lines
                .iter()
                .filter(|other| short_hook(other, notes) == unit)
                .count();
            unit.is_some() && same > HOOK_RETURNS
        })
    };
    lines.first().is_some_and(comes_back) || lines.last().is_some_and(comes_back)
}

fn is_running(line: &[TuneNote]) -> bool {
    line.len() >= FEWEST_RUNNING_NOTES
        && middle_gap(line).is_some_and(|gap| gap <= TICKS_IN_AN_EIGHTH)
}

/// The middle height of a section's tune, in half steps.
pub(super) fn middle_height(section: &HeardSection) -> Option<i64> {
    median(
        section
            .tune_pitches()
            .into_iter()
            .map(|pitch| pitch as f64)
            .collect(),
    )
    .map(|pitch| pitch as i64)
}

/// Where a section's first line starts: on beat 1, before it, or after it.
pub(super) fn line_start(line: &[TuneNote]) -> Option<LineStart> {
    let place = line.first()?.start % TICKS_IN_A_BAR;
    Some(match place {
        0 => LineStart::Downbeat,
        place if place >= HALF_BAR => LineStart::Pickup,
        _ => LineStart::Later,
    })
}

/// Where in a bar a line starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LineStart {
    Pickup,
    Downbeat,
    Later,
}

/// Which of a section's lines are short beside its longest.
pub(super) fn line_pattern(section: &HeardSection) -> Vec<bool> {
    let counts: Vec<usize> = section.sung_lines().iter().map(Vec::len).collect();
    let longest = counts.iter().copied().max().unwrap_or(0) as f64;
    counts
        .into_iter()
        .map(|count| count as f64 <= longest * SHORT_LINE)
        .collect()
}

/// In how many of the five ways a section's tune differs from another's.
fn ways_apart(section: &HeardSection, other: &HeardSection) -> usize {
    let pace = |each: &HeardSection| share_of(each.tune.len(), each.bars).unwrap_or(0.0);
    let long = |each: &HeardSection| {
        share_where(&each.tune, |note| note.length >= BEAT_TICKS).unwrap_or(0.0)
    };
    let start = |each: &HeardSection| each.sung_lines().first().and_then(|line| line_start(line));
    let heights = middle_height(section).zip(middle_height(other));
    let ways = [
        (pace(section) / pace(other) - 1.0).abs() >= PACE_APART,
        (long(section) - long(other)).abs() >= LONG_NOTES_APART,
        heights.is_some_and(|(one, two)| (one - two).abs() >= HEIGHT_APART),
        line_pattern(section) != line_pattern(other),
        start(section) != start(other),
    ];
    ways.into_iter().filter(|is_apart| *is_apart).count()
}

fn sections_that_differ(song: &HeardSong) -> Option<f64> {
    let verse = song
        .sections_of(SectionKind::Verse)
        .into_iter()
        .find(|each| !each.tune.is_empty())?;
    let others: Vec<(&HeardSection, usize)> = sung_sections(song)
        .into_iter()
        .filter_map(|section| match section.part {
            SectionKind::Chorus => Some((section, CHORUS_DIFFERS_IN)),
            SectionKind::PreChorus | SectionKind::Bridge => Some((section, OTHERS_DIFFER_IN)),
            _ => None,
        })
        .collect();
    share_where(&others, |(section, least)| {
        ways_apart(section, verse) >= *least
    })
}

fn peak(notes: &[TuneNote]) -> Option<i64> {
    notes.iter().map(|note| note.step).max()
}

/// Whether a section's lines climb: each starts and peaks above the one before in the first one's rhythm, and the last
/// ends away from home.
fn rises(section: &HeardSection) -> bool {
    let lines = section.sung_lines();
    let climbs = lines.windows(PAIR).all(|pair| {
        let shares =
            starts_shared(&pair[1], &pair[0]).is_some_and(|share| share >= RISING_LINES_SHARE);
        shares && pair[1][0].step > pair[0][0].step && peak(&pair[1]) > peak(&pair[0])
    });
    lines.len() > 1 && climbs && ends_away_from_home(section)
}

fn ends_away_from_home(section: &HeardSection) -> bool {
    section
        .tune
        .last()
        .is_some_and(|note| note.degree() != HOME_DEGREE)
}

fn bridges_that_contrast(song: &HeardSong) -> Option<f64> {
    let hook = &song.hook;
    let chorus = song
        .main_sections()
        .first()
        .and_then(|section| section.tune.first())
        .copied();
    let bridges = song.sections_of(SectionKind::Bridge);
    let sung: Vec<_> = bridges
        .into_iter()
        .filter(|section| !section.tune.is_empty())
        .collect();
    share_where(&sung, |section| {
        let first = section.sung_lines().swap_remove(0);
        let shares = starts_shared(&first, hook).is_some_and(|share| share < BRIDGE_SHARES);
        let starts = chorus.is_some_and(|note| note.start != section.tune[0].start);
        shares && starts && ends_away_from_home(section)
    })
}

/// The places of a line's stresses: its long notes, and its notes after a rest.
fn stresses(line: &[TuneNote]) -> Vec<usize> {
    let after_rest = line
        .windows(PAIR)
        .filter(|pair| pair[1].start > pair[0].end());
    let long = line.iter().filter(|note| note.length >= BEAT_TICKS);
    let places: BTreeSet<usize> = line
        .first()
        .into_iter()
        .chain(after_rest.map(|pair| &pair[1]))
        .chain(long)
        .map(|note| note.start)
        .collect();
    places.into_iter().collect()
}

fn lines_with_stresses_in_place(song: &HeardSong) -> Option<f64> {
    let lines: Vec<_> = sung_sections(song)
        .into_iter()
        .flat_map(HeardSection::sung_lines)
        .collect();
    share_where(&lines, |line| {
        let in_place = |start: &usize| {
            let from_the_half = start % HALF_BAR;
            from_the_half == 0 || from_the_half == HALF_BAR - TICKS_IN_AN_EIGHTH
        };
        share_where(&stresses(line), in_place).is_some_and(|share| share >= STRESSES_IN_PLACE)
    })
}

/// A section's tags: its lines of a few notes in a bar or less, where other lines are longer.
fn tags_of(section: &HeardSection) -> Vec<Vec<(usize, usize)>> {
    let lines = section.sung_lines();
    let longest = lines.iter().map(Vec::len).max().unwrap_or(0) as f64;
    let is_tag = |line: &&Vec<TuneNote>| {
        let is_short = line.len() <= MOST_TAG_NOTES && line.len() as f64 <= longest * SHORT_LINE;
        is_short && line[line.len() - 1].start - line[0].start < TICKS_IN_A_BAR
    };
    lines
        .iter()
        .filter(is_tag)
        .map(|line| rhythm(line))
        .collect()
}

fn share_one_rhythm(tags: &[Vec<(usize, usize)>]) -> bool {
    let commonest = tags
        .iter()
        .map(|tag| tags.iter().filter(|other| *other == tag).count())
        .max();
    commonest.is_some_and(|count| count + 1 >= tags.len())
}

fn peaks_in_order(song: &HeardSong) -> Option<bool> {
    let (verse, chorus) = song.verse_and_chorus()?;
    let (verse, chorus) = (peak(&verse.tune)?, peak(&chorus.tune)?);
    let pre_chorus = song.sections_of(SectionKind::PreChorus);
    let builds_under = pre_chorus
        .iter()
        .filter_map(|each| peak(&each.tune))
        .all(|top| top <= chorus);
    let highest = song
        .sections
        .iter()
        .filter_map(|each| peak(&each.tune))
        .max()?;
    let last = song.sections_of(SectionKind::Chorus).last().copied()?;
    let is_peak_place = |section: &HeardSection| {
        let in_the_hook = section
            .sung_lines()
            .iter()
            .any(|line| is_hook(line, &song.hook) && peak(line) == Some(highest));
        let may_peak = section.part == SectionKind::Bridge || std::ptr::eq(section, last);
        in_the_hook || (may_peak && peak(&section.tune) == Some(highest))
    };
    Some(verse < chorus && builds_under && song.sections.iter().any(is_peak_place))
}

fn ending_is_longer(song: &HeardSong) -> Option<bool> {
    let main = song.main_sections();
    let [first, .., last] = main.as_slice() else {
        return None;
    };
    let notes = || song.sections.iter().flat_map(|section| &section.tune);
    let (final_note, longest) = (notes().last()?, notes().map(|note| note.length).max()?);
    let lands = final_note.degree() == HOME_DEGREE && final_note.start % HALF_BAR == 0;
    Some(last.bars > first.bars && lands && final_note.length == longest)
}

/// Whether a section's lines leave rests of two sizes or more, a breath and a longer one.
pub(super) fn breathes_in_two_sizes(section: &HeardSection) -> bool {
    let rests: BTreeSet<usize> = section
        .sung_lines()
        .iter()
        .map(|line| rest_after(line))
        .collect();
    rests.into_iter().filter(|rest| *rest > 0).count() > 1
}
