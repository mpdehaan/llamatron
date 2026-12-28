// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of a song's hook, the two-bar figure its main tune starts with, and of the chorus it stands in: its
//! rhythm, its notes, the room its lines leave, and how often it is heard.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::sound_ranges::is_in_range;
use llamatron_music_theory::tune::{TuneNote, TICKS_IN_AN_EIGHTH};

use super::heard::{
    mean, one_if, share_of, share_where, HeardClip, HeardSection, HeardSong, StyleSongs, TrackRole,
    BEAT_TICKS, LINE_TICKS,
};
use super::measure::NumberFormat::{Amount, InAHundred};
use super::measure::{Goal, Measure, MeasureGroup};

/// The notes of a hook's head, which every statement of it repeats.
const HEAD_NOTES: usize = 4;
/// The fewest different notes a hook has that is no chant.
const FEWEST_PITCHES: usize = 3;
/// The share of the band's notes off the eighths that shows a band playing triplets or sixteenths.
const PLAYS_FINER: f64 = 0.05;
/// The half steps a hook's section spans at most.
const WIDEST_SPAN: f64 = 14.0;

pub(super) static HOOK: MeasureGroup = MeasureGroup {
    heading: "The hook and its chorus",
    measures: &[
        Measure::of_each_song(
            "Lines that end with a rest",
            "The main tune's two-bar lines that end with a beat of rest or more.",
            (InAHundred, Goal::AtLeast(0.9)),
            |song| share_where(&main_lines(song), |line| rest_after(line) >= BEAT_TICKS),
        ),
        Measure::of_each_song(
            "Chorus time with no tune",
            "The time of the main sections in which the tune is silent.",
            (InAHundred, Goal::Unset),
            |song| mean(song.main_sections().into_iter().filter_map(HeardSection::tune_rest)),
        ),
        Measure::of_each_song(
            "Verse starts shared with the hook",
            "The places at which a note of the verse's first line starts that a note of the hook starts at too.",
            (InAHundred, Goal::AtMost(0.4)),
            verse_starts_shared,
        ),
        Measure::of_all_songs(
            "Commonest hook rhythm",
            "The songs that have the one hook rhythm most songs have.",
            (InAHundred, Goal::AtMost(0.3)),
            |style| {
                let counts = rhythm_counts(style);
                share_of(counts.values().copied().max()?, counts.values().sum())
            },
        ),
        Measure::of_all_songs(
            "Different hook rhythms",
            "How many different rhythms the songs' hooks have.",
            (Amount, Goal::Unset),
            |style| Some(rhythm_counts(style).len() as f64),
        ),
        Measure::of_all_songs(
            "Hook rhythms in even use",
            "How many rhythms would give the same variety if each were used as often as the others.",
            (Amount, Goal::AtLeast(6.0)),
            |style| even_number(rhythm_counts(style).into_values()),
        ),
        Measure::of_each_song(
            "Hooks of one or two notes",
            "The songs whose hook has fewer than three different notes.",
            (InAHundred, Goal::AtMost(0.1)),
            |song| {
                let pitches: BTreeSet<i64> = song.hook.iter().map(|note| note.step).collect();
                (!pitches.is_empty()).then(|| one_if(pitches.len() < FEWEST_PITCHES))
            },
        ),
        Measure::of_all_songs(
            "Widest chorus tune",
            "The half steps from the lowest note of the tune to its highest in the widest main section of all.",
            (Amount, Goal::AtMost(WIDEST_SPAN)),
            |style| {
                let sections = style.songs.iter().flat_map(HeardSong::main_sections);
                sections.filter_map(tune_span).max_by(f64::total_cmp)
            },
        ),
        Measure::of_each_song(
            "Tune's span over the song",
            "The half steps from the lowest note of the tune to its highest over the whole song.",
            (Amount, Goal::Unset),
            |song| {
                let pitches = song.sections.iter().flat_map(HeardSection::tune_pitches);
                span(&pitches.collect::<Vec<_>>())
            },
        ),
        Measure::of_each_song(
            "Early notes",
            "The first main section's notes that start off the beat with no note on the beat after them.",
            (InAHundred, Goal::Between(0.2, 0.34)),
            |song| early_share(&song.main_sections().first()?.tune),
        ),
        Measure::of_each_song(
            "Tune notes on the band's triplets or sixteenths",
            "The main tune's notes that start off the eighths, in a song whose band plays off the eighths.",
            (InAHundred, Goal::AtLeast(0.3)),
            finer_tune_notes,
        ),
        Measure::of_each_song(
            "Long notes in the hook",
            "The hook's notes that last a beat or longer.",
            (InAHundred, Goal::Unset),
            |song| share_where(&song.hook, |note| note.length >= BEAT_TICKS),
        ),
        Measure::of_each_song(
            "Times the hook is stated",
            "The lines of the tune over the whole song that have the hook's rhythm and its first four notes, at any \
height.",
            (Amount, Goal::Between(7.0, 12.0)),
            |song| (!song.hook.is_empty()).then(|| hook_statements(song) as f64),
        ),
        Measure::of_each_song(
            "Hook's top note in range",
            "The songs whose main tune's highest note its instrument can play.",
            (InAHundred, Goal::AtLeast(1.0)),
            tops_in_range,
        ),
    ],
};

/// The rhythm of a line: each note's start and length.
pub(super) fn rhythm(line: &[TuneNote]) -> Vec<(usize, usize)> {
    line.iter().map(|note| (note.start, note.length)).collect()
}

/// Whether a line of the tune states a hook: its notes start where the hook's do, and its first four move as the hook's
/// first four do, at any height.
pub(super) fn is_hook(line: &[TuneNote], hook: &[TuneNote]) -> bool {
    let starts =
        |notes: &[TuneNote]| -> Vec<usize> { notes.iter().map(|note| note.start).collect() };
    let moves = |notes: &[TuneNote]| -> Vec<i64> {
        let head = &notes[..notes.len().min(HEAD_NOTES)];
        head.windows(PAIR)
            .map(|pair| pair[1].step - pair[0].step)
            .collect()
    };
    !hook.is_empty() && starts(line) == starts(hook) && moves(line) == moves(hook)
}

/// The ticks of rest between a line's last note and the line's end.
pub(super) fn rest_after(line: &[TuneNote]) -> usize {
    LINE_TICKS.saturating_sub(line.last().map_or(0, |note| note.end()))
}

/// The share of a line's starting places that another line has too.
pub(super) fn starts_shared(line: &[TuneNote], other: &[TuneNote]) -> Option<f64> {
    let places: BTreeSet<usize> = other.iter().map(|note| note.start).collect();
    share_where(line, |note| places.contains(&note.start))
}

/// The share of a tune's notes that start off the beat with no note on the beat after them.
pub(super) fn early_share(tune: &[TuneNote]) -> Option<f64> {
    let starts: BTreeSet<usize> = tune.iter().map(|note| note.start).collect();
    let starts_in_order: Vec<usize> = starts.iter().copied().collect();
    share_where(&starts_in_order, |start| {
        start % BEAT_TICKS != 0 && !starts.contains(&start.next_multiple_of(BEAT_TICKS))
    })
}

/// How many entries used equally often would vary as much as these do: one over the sum of the squared shares.
pub(super) fn even_number(counts: impl IntoIterator<Item = usize>) -> Option<f64> {
    let counts: Vec<f64> = counts.into_iter().map(|count| count as f64).collect();
    let whole: f64 = counts.iter().sum();
    let squares: f64 = counts
        .iter()
        .map(|count| count * count / (whole * whole))
        .sum();
    (whole > 0.0).then_some(1.0 / squares)
}

fn main_lines(song: &HeardSong) -> Vec<Vec<TuneNote>> {
    song.main_sections()
        .into_iter()
        .flat_map(HeardSection::sung_lines)
        .collect()
}

fn verse_starts_shared(song: &HeardSong) -> Option<f64> {
    let (verse, _) = song.verse_and_chorus()?;
    starts_shared(verse.sung_lines().first()?, &song.hook)
}

/// How many songs have each rhythm of a hook.
fn rhythm_counts(style: &StyleSongs) -> BTreeMap<Vec<(usize, usize)>, usize> {
    let mut counts = BTreeMap::new();
    for song in style.songs.iter().filter(|song| !song.hook.is_empty()) {
        *counts.entry(rhythm(&song.hook)).or_default() += 1;
    }
    counts
}

fn span(pitches: &[i64]) -> Option<f64> {
    Some((pitches.iter().max()? - pitches.iter().min()?) as f64)
}

fn tune_span(section: &HeardSection) -> Option<f64> {
    span(&section.tune_pitches())
}

fn finer_tune_notes(song: &HeardSong) -> Option<f64> {
    let first = *song.main_sections().first()?;
    let band = first.notes_of(HeardClip::is_of_the_band);
    share_where(&band, |note| note.tick() % TICKS_IN_AN_EIGHTH != 0)
        .filter(|share| *share >= PLAYS_FINER)?;
    share_where(&first.tune, |note| note.start % TICKS_IN_AN_EIGHTH != 0)
}

fn hook_statements(song: &HeardSong) -> usize {
    let lines = song.sections.iter().flat_map(HeardSection::lines);
    lines.filter(|line| is_hook(line, &song.hook)).count()
}

fn tops_in_range(song: &HeardSong) -> Option<f64> {
    let main = song.main_sections();
    let tunes = main
        .iter()
        .filter_map(|section| section.clip_of(TrackRole::Tune));
    let tops: Vec<(i64, i64)> = tunes
        .filter_map(|clip| Some((clip.sound?, clip.notes.iter().map(|note| note.pitch).max()?)))
        .collect();
    share_where(&tops, |(sound, pitch)| is_in_range(*sound, *pitch))
}
