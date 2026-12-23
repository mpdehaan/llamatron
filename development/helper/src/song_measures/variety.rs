// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of how different a style's songs are from one another: how they start and end, their whole shapes, and
//! whether a player's bars or the tune's lines come back in other songs.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_song_writing::band::PlayerRole;

use super::heard::{
    share_of, HeardClip, HeardSection, HeardSong, StyleSongs, TrackRole, LINE_BARS,
};
use super::measure::NumberFormat::{Amount, InAHundred};
use super::measure::{Goal, Measure, MeasureGroup};
use super::moments::join_of;

/// The goals: different starts, endings and whole shapes; the commonest start and form; and the most of a player's bars
/// found in other songs.
const STARTS: f64 = 4.0;
const ENDINGS: f64 = 3.0;
const SHAPES: f64 = 8.0;
const COMMONEST_START: f64 = 0.45;
const COMMONEST_SHAPE: f64 = 0.35;
const SHARED_BARS: f64 = 0.1;
const SHARED_DRUM_BARS: f64 = 0.25;

pub(super) static VARIETY: MeasureGroup = MeasureGroup {
    heading: "The style's songs against one another",
    measures: &[
        Measure::of_all_songs(
            "Different starts",
            "How many ways the songs start, by who plays in the first two bars.",
            (Amount, Goal::AtLeast(STARTS)),
            |style| Some(tallies(style, start_of).len() as f64),
        ),
        Measure::of_all_songs(
            "Commonest start",
            "The songs that start the one way most songs do.",
            (InAHundred, Goal::AtMost(COMMONEST_START)),
            |style| commonest(style, start_of),
        ),
        Measure::of_all_songs(
            "Different endings",
            "How many ways the songs end, by the length of the ending and whether the drums lead into it.",
            (Amount, Goal::AtLeast(ENDINGS)),
            |style| Some(tallies(style, ending_of).len() as f64),
        ),
        Measure::of_all_songs(
            "Different whole shapes",
            "How many orders of sections the songs have.",
            (Amount, Goal::AtLeast(SHAPES)),
            |style| Some(tallies(style, shape_of).len() as f64),
        ),
        Measure::of_all_songs(
            "Commonest whole shape",
            "The songs that have the one order of sections most songs have.",
            (InAHundred, Goal::AtMost(COMMONEST_SHAPE)),
            |style| commonest(style, shape_of),
        ),
        Measure::of_all_songs(
            "Bass and chord bars found in other songs",
            "The bars of the bass and the chord players that another song has note for note in the same chord, the \
player's loudness left out.",
            (InAHundred, Goal::AtMost(SHARED_BARS)),
            |style| shared_bars(style, |clip| clip.is_player() && clip.role != TrackRole::Player(PlayerRole::LeadFills)),
        ),
        Measure::of_all_songs(
            "Drum bars found in other songs",
            "The bars of the drums that another song has stroke for stroke.",
            (InAHundred, Goal::AtMost(SHARED_DRUM_BARS)),
            |style| shared_bars(style, HeardClip::is_drum),
        ),
        Measure::of_all_songs(
            "Tune lines found in other songs",
            "The two-bar lines of the tune that another song has note for note.",
            (InAHundred, Goal::AtMost(0.0)),
            shared_lines,
        ),
    ],
};

/// How many songs have each value of a question.
fn tallies<T: Ord>(style: &StyleSongs, question: fn(&HeardSong) -> T) -> BTreeMap<T, usize> {
    let mut counts = BTreeMap::new();
    for song in &style.songs {
        *counts.entry(question(song)).or_default() += 1;
    }
    counts
}

fn commonest<T: Ord>(style: &StyleSongs, question: fn(&HeardSong) -> T) -> Option<f64> {
    share_of(
        tallies(style, question).into_values().max()?,
        style.songs.len(),
    )
}

fn start_of(song: &HeardSong) -> BTreeSet<String> {
    let first = song.sections.first();
    first.map_or(BTreeSet::new(), |section| {
        section
            .sounding_before(LINE_BARS)
            .into_iter()
            .map(str::to_string)
            .collect()
    })
}

/// How a song ends: the bars of its ending, who plays its last bar, and whether the section before leads into it.
type SongEnd = (usize, BTreeSet<String>, bool);

fn ending_of(song: &HeardSong) -> SongEnd {
    let [.., before, last] = song.sections.as_slice() else {
        return (0, BTreeSet::new(), false);
    };
    let final_bar = last.bars.saturating_sub(1);
    let playing = last.clips.iter().filter(|clip| {
        clip.role != TrackRole::Guide && clip.notes.iter().any(|note| note.bar() == final_bar)
    });
    (
        last.bars,
        playing.map(|clip| clip.track.clone()).collect(),
        join_of(before).is_some(),
    )
}

/// The order of a song's sections, each by its kind's word.
fn shape_of(song: &HeardSong) -> Vec<&'static str> {
    song.sections
        .iter()
        .map(|section| section.part.word())
        .collect()
}

/// One bar of a clip, with the chord it is under, as half steps from the chord's root.
type BarKey = (String, Vec<(usize, usize, i64)>);

fn bar_keys(section: &HeardSection, clip: &HeardClip) -> Vec<BarKey> {
    let mut keys = Vec::new();
    for (bar, chord) in section.chords.iter().enumerate() {
        let root = section.home + section.root_above_home(*chord);
        let notes: Vec<_> = clip
            .bar_notes(bar)
            .into_iter()
            .map(|(place, length, pitch)| {
                (place, length, pitch - if clip.is_drum() { 0 } else { root })
            })
            .collect();
        if !notes.is_empty() {
            keys.push((clip.track.clone(), notes));
        }
    }
    keys
}

/// The share of the different things each song has that another song has too.
fn found_elsewhere<T: Ord>(songs: &[BTreeSet<T>]) -> Option<f64> {
    let mut counts: BTreeMap<&T, usize> = BTreeMap::new();
    for thing in songs.iter().flatten() {
        *counts.entry(thing).or_default() += 1;
    }
    let whole: usize = songs.iter().map(BTreeSet::len).sum();
    share_of(counts.values().filter(|count| **count > 1).sum(), whole)
}

fn shared_bars(style: &StyleSongs, picks: fn(&HeardClip) -> bool) -> Option<f64> {
    let bars = |song: &HeardSong| -> BTreeSet<BarKey> {
        song.sections
            .iter()
            .flat_map(|section| section.clips.iter().map(move |clip| (section, clip)))
            .filter(|(_, clip)| picks(clip))
            .flat_map(|(section, clip)| bar_keys(section, clip))
            .collect()
    };
    found_elsewhere(&style.songs.iter().map(bars).collect::<Vec<_>>())
}

fn shared_lines(style: &StyleSongs) -> Option<f64> {
    let lines = |song: &HeardSong| -> BTreeSet<Vec<(usize, usize, i64)>> {
        let lines = song.sections.iter().flat_map(HeardSection::sung_lines);
        lines
            .map(|line| {
                line.iter()
                    .map(|note| (note.start, note.length, note.step))
                    .collect()
            })
            .collect()
    };
    found_elsewhere(&style.songs.iter().map(lines).collect::<Vec<_>>())
}
