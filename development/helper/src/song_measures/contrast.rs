// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The counts on which a song's first verse and its first chorus differ: eight of the tune, three of the harmony and
//! three of the band, each the share of songs it is true of, and how many of each kind are true of a song.

use llamatron_math::constants::units::PAIR;
use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::drums::DrumTrack;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;

use super::drums::time_surface;
use super::heard::{
    mean, one_if, share_of, share_where, HeardClip, HeardSection, HeardSong, TrackRole, STRONG_BARS,
};
use super::hook::{early_share, starts_shared};
use super::measure::NumberFormat::{Amount, InAHundred};
use super::measure::{Goal, Measure, MeasureGroup};
use super::phrases::{line_pattern, line_start, middle_height};

/// The least differences, in the order the counts stand.
const HEIGHT_APART: i64 = 4;
const TOP_APART: i64 = 3;
const RANGE_WIDER: i64 = 3;
const PLACES_SHARED: f64 = 0.4;
const LINES_THAT_START_ELSEWHERE: usize = 3;
const LONG_TIME_MORE: f64 = 0.15;
const LONGEST_NOTE_TIMES: usize = 2;
const PACE_APART: f64 = 0.3;
const EARLY_APART: f64 = 0.1;
const CHORD_NOTES_APART: f64 = 0.15;
const CHORD_PACE_TIMES: f64 = 2.0;
const NOTE_LENGTH_TIMES: f64 = 2.0;
const SPAN_WIDER: i64 = 5;
/// The longest note is of two beats or more.
const TWO_BEATS: usize = TICKS_IN_A_BAR / 2;
/// The players that join in a chorus: one or two.
const PLAYERS_THAT_JOIN: std::ops::RangeInclusive<usize> = 1..=2;
/// How many lines are compared, and how many of the harmony's and of the band's counts must hold.
const LINES_COMPARED: usize = 4;
const HARMONY_COUNTS_NEEDED: f64 = 2.0;
const BAND_COUNTS_NEEDED: f64 = 3.0;

/// A song's first verse and first chorus, and whether they differ in one way.
type Count = fn(&HeardSection, &HeardSection) -> bool;

const TUNE_COUNTS: [Count; 6] = [
    is_higher,
    shares_few_places,
    starts_elsewhere,
    holds_longer,
    has_other_lines,
    sits_otherwise,
];
const HARMONY_COUNTS: [Count; 3] = [
    changes_chords_at_another_pace,
    starts_on_another_chord,
    withholds_a_chord,
];
/// The four ways a chorus is told from its verse by who plays and how.
const PLAYING_COUNTS: [Count; 4] = [
    has_a_player_more,
    rings_longer_or_strikes_more,
    is_wider,
    has_another_beat,
];
const BAND_COUNTS: [Count; 3] = [
    keeps_time_elsewhere,
    strikes_longer_or_shorter,
    is_wider_with_more_players,
];

pub(super) static CONTRAST: MeasureGroup = MeasureGroup {
    heading: "The chorus against the verse",
    measures: &[
        Measure::of_each_song(
            "Counts of the tune that differ, of six",
            "How many of the first six counts under this are true of a song; the two after them are read and not asked \
for.",
            (Amount, Goal::Unset),
            |song| how_many(song, &TUNE_COUNTS),
        ),
        Measure::of_each_song(
            "Tune: higher",
            "The songs whose chorus tune lies 4 half steps above the verse's and peaks 3 above it.",
            (InAHundred, Goal::Unset),
            |song| holds(song, is_higher),
        ),
        Measure::of_each_song(
            "Tune: another rhythm",
            "The songs whose verse shares under 40 in a hundred of its first line's starting places with the chorus.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| holds(song, shares_few_places),
        ),
        Measure::of_each_song(
            "Tune: lines start elsewhere",
            "The songs in which three of the first four lines start in another part of the bar than the verse's.",
            (InAHundred, Goal::AtLeast(1.0)),
            |song| holds(song, starts_elsewhere),
        ),
        Measure::of_each_song(
            "Tune: longer notes",
            "The songs whose chorus spends 15 in a hundred more of its sung time on notes of two beats or more, its \
longest note twice the verse's.",
            (InAHundred, Goal::Unset),
            |song| holds(song, holds_longer),
        ),
        Measure::of_each_song(
            "Tune: another pattern of lines",
            "The songs whose chorus has its long and short lines in another order than the verse.",
            (InAHundred, Goal::Unset),
            |song| holds(song, has_other_lines),
        ),
        Measure::of_each_song(
            "Tune: sits otherwise on beat and chords",
            "The songs whose chorus and verse differ by 10 in a hundred in early notes and 15 in notes of the chord.",
            (InAHundred, Goal::Unset),
            |song| holds(song, sits_otherwise),
        ),
        Measure::of_each_song(
            "Tune: wider (read, not asked for)",
            "The songs whose chorus tune spans 3 half steps more than the verse's.",
            (InAHundred, Goal::Unset),
            |song| holds(song, |verse, chorus| spans(chorus) - spans(verse) >= RANGE_WIDER),
        ),
        Measure::of_each_song(
            "Tune: another pace (read, not asked for)",
            "The songs whose chorus and verse differ by 30 in a hundred in notes a bar.",
            (InAHundred, Goal::Unset),
            |song| holds(song, |verse, chorus| (pace(chorus) / pace(verse) - 1.0).abs() >= PACE_APART),
        ),
        Measure::of_each_song(
            "Counts of the harmony that differ, of three",
            "How many of the three are true of a song: chords that change twice as often or half as often, another \
first chord, and a chord of the chorus the verse does not have on beat 1 of its odd bars.",
            (Amount, Goal::AtLeast(HARMONY_COUNTS_NEEDED)),
            |song| how_many(song, &HARMONY_COUNTS),
        ),
        Measure::of_each_song(
            "Counts of the band that differ, of three",
            "How many of the three are true of a song: the hand that marks the time strikes something else, the chord \
players' notes are twice or half as long, and one or two more players with a band 5 half steps wider.",
            (Amount, Goal::AtLeast(BAND_COUNTS_NEEDED)),
            |song| how_many(song, &BAND_COUNTS),
        ),
        Measure::of_each_song(
            "Band: time marked elsewhere",
            "The songs whose drummer marks the time on another drum in the chorus than in the verse.",
            (InAHundred, Goal::Unset),
            |song| holds(song, keeps_time_elsewhere),
        ),
        Measure::of_each_song(
            "Band: chords twice or half as long",
            "The songs whose chord players' notes are twice as long in the chorus as in the verse, or half.",
            (InAHundred, Goal::Unset),
            |song| holds(song, strikes_longer_or_shorter),
        ),
        Measure::of_each_song(
            "Band: more players and wider",
            "The songs whose chorus has one or two players more than the verse, the band 5 half steps wider.",
            (InAHundred, Goal::Unset),
            |song| holds(song, is_wider_with_more_players),
        ),
    ],
};

/// Whether a count holds for a song; none where the song has no verse and chorus.
fn holds(song: &HeardSong, count: Count) -> Option<f64> {
    song.verse_and_chorus()
        .map(|(verse, chorus)| one_if(count(verse, chorus)))
}

fn count_true(song: &HeardSong, counts: &[Count]) -> Option<usize> {
    let (verse, chorus) = song.verse_and_chorus()?;
    Some(counts.iter().filter(|count| count(verse, chorus)).count())
}

fn how_many(song: &HeardSong, counts: &[Count]) -> Option<f64> {
    count_true(song, counts).map(|count| count as f64)
}

/// How many of the four differences of playing a song's chorus has from its verse; none where it lacks either.
pub(super) fn differences_of_playing(song: &HeardSong) -> Option<usize> {
    count_true(song, &PLAYING_COUNTS)
}

fn is_higher(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let top = |section: &HeardSection| section.tune_pitches().into_iter().max();
    let middles = middle_height(chorus).zip(middle_height(verse));
    let tops = top(chorus).zip(top(verse));
    middles.is_some_and(|(high, low)| high - low >= HEIGHT_APART)
        && tops.is_some_and(|(high, low)| high - low >= TOP_APART)
}

fn shares_few_places(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let (verse, chorus) = (verse.sung_lines(), chorus.sung_lines());
    let firsts = verse.first().zip(chorus.first());
    let shared = firsts.and_then(|(verse, chorus)| starts_shared(verse, chorus));
    shared.is_some_and(|share| share < PLACES_SHARED)
}

fn starts_elsewhere(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let (verse, chorus) = (verse.lines(), chorus.lines());
    let pairs = verse.iter().zip(&chorus).take(LINES_COMPARED);
    let elsewhere = pairs.filter(|(one, two)| line_start(one) != line_start(two));
    elsewhere.count() >= LINES_THAT_START_ELSEWHERE
}

fn holds_longer(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let long_time = |tune: &[TuneNote]| {
        let time = |notes: &mut dyn Iterator<Item = &TuneNote>| -> usize {
            notes.map(|note| note.length).sum()
        };
        let long = time(&mut tune.iter().filter(|note| note.length >= TWO_BEATS));
        share_of(long, time(&mut tune.iter())).unwrap_or(0.0)
    };
    let longest = |tune: &[TuneNote]| tune.iter().map(|note| note.length).max().unwrap_or(0);
    long_time(&chorus.tune) - long_time(&verse.tune) >= LONG_TIME_MORE
        && longest(&chorus.tune) >= longest(&verse.tune) * LONGEST_NOTE_TIMES
}

fn has_other_lines(verse: &HeardSection, chorus: &HeardSection) -> bool {
    line_pattern(verse) != line_pattern(chorus)
}

fn sits_otherwise(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let apart = |one: Option<f64>, two: Option<f64>, least: f64| {
        one.zip(two)
            .is_some_and(|(one, two)| (one - two).abs() >= least)
    };
    let on_chord =
        |section: &HeardSection| share_where(&section.tune, |note| section.is_on_its_chord(note));
    apart(
        early_share(&chorus.tune),
        early_share(&verse.tune),
        EARLY_APART,
    ) && apart(on_chord(chorus), on_chord(verse), CHORD_NOTES_APART)
}

/// The half steps a section's tune spans.
fn spans(section: &HeardSection) -> i64 {
    let pitches = section.tune_pitches();
    let ends = pitches.iter().max().zip(pitches.iter().min());
    ends.map_or(0, |(highest, lowest)| highest - lowest)
}

fn pace(section: &HeardSection) -> f64 {
    share_of(section.tune.len(), section.bars).unwrap_or(0.0)
}

/// Whether one number is so many times another, or the reverse.
fn is_times_apart(one: f64, two: f64, times: f64) -> bool {
    one >= two * times || two >= one * times
}

fn changes_chords_at_another_pace(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let changes = |section: &HeardSection| {
        let changed = section
            .chords
            .windows(PAIR)
            .filter(|pair| pair[0] != pair[1])
            .count();
        (changed + 1) as f64 / section.bars as f64
    };
    is_times_apart(changes(verse), changes(chorus), CHORD_PACE_TIMES)
}

fn starts_on_another_chord(verse: &HeardSection, chorus: &HeardSection) -> bool {
    verse.chords.first() != chorus.chords.first()
}

fn withholds_a_chord(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let strong: Vec<_> = verse.chords.iter().step_by(STRONG_BARS).collect();
    chorus.chords.iter().any(|chord| !strong.contains(&chord))
}

fn keeps_time_elsewhere(verse: &HeardSection, chorus: &HeardSection) -> bool {
    time_surface(verse) != time_surface(chorus)
}

/// How long the chord players' notes last in a section, in bars.
fn chord_length(section: &HeardSection) -> Option<f64> {
    let notes = section.notes_of(HeardClip::is_chord_player);
    mean(
        notes
            .iter()
            .map(|note| note.end.to_float() - note.start.to_float()),
    )
}

fn strikes_longer_or_shorter(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let lengths = chord_length(verse).zip(chord_length(chorus));
    lengths.is_some_and(|(one, two)| is_times_apart(one, two, NOTE_LENGTH_TIMES))
}

fn rings_longer_or_strikes_more(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let lengths = chord_length(verse).zip(chord_length(chorus));
    let rings = lengths.is_some_and(|(verse, chorus)| chorus >= verse * NOTE_LENGTH_TIMES);
    let strikes = |section: &HeardSection| {
        let players = section.clips.iter().filter(|clip| clip.is_chord_player());
        share_of(players.map(|clip| clip.strikes().len()).sum(), section.bars).unwrap_or(0.0)
    };
    rings || strikes(chorus) > strikes(verse)
}

/// How many more players sound in the chorus than in the verse.
fn players_that_join(verse: &HeardSection, chorus: &HeardSection) -> usize {
    chorus.players().len().saturating_sub(verse.players().len())
}

fn has_a_player_more(verse: &HeardSection, chorus: &HeardSection) -> bool {
    players_that_join(verse, chorus) > 0
}

fn is_wider(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let span = |section: &HeardSection| {
        let pitches = || {
            section
                .notes_of(HeardClip::is_player)
                .into_iter()
                .map(|note| note.pitch)
        };
        pitches()
            .max()
            .zip(pitches().min())
            .map_or(0, |(highest, lowest)| highest - lowest)
    };
    span(chorus) - span(verse) >= SPAN_WIDER
}

fn is_wider_with_more_players(verse: &HeardSection, chorus: &HeardSection) -> bool {
    PLAYERS_THAT_JOIN.contains(&players_that_join(verse, chorus)) && is_wider(verse, chorus)
}

/// Whether the drummer marks the time on another drum, or strikes the kick and the snare in other places in the
/// section's first bar.
fn has_another_beat(verse: &HeardSection, chorus: &HeardSection) -> bool {
    let beat = |section: &HeardSection| {
        [DrumTrack::Kick, DrumTrack::Snare].map(|drum| {
            section
                .clip_of(TrackRole::Drum(drum))
                .map(|clip| clip.bar_notes(0))
        })
    };
    keeps_time_elsewhere(verse, chorus) || beat(verse) != beat(chorus)
}
