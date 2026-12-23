// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of how loud a song's sections are beside one another, in decibels as the ear weighs them, read from the
//! song played offline.

use llamatron_song_writing::chart::SectionKind;
use llamatron_song_writing::loudness::{
    MOST_BRIDGE_DROP, MOST_CHANGE_AT_A_JOIN, MOST_CHANGE_OVER_A_SONG,
};

use super::heard::{mean, HeardSection, HeardSong};
use super::joins::{joins, LevelStep};
use super::measure::NumberFormat::{Decibels, InAHundred};
use super::measure::{Goal, Measure, MeasureGroup};

pub(super) static LOUDNESS: MeasureGroup = MeasureGroup {
    heading: "The levels as heard, in decibels",
    measures: &[
        Measure::of_all_songs(
            "Largest change at a join of any song",
            "The most the level changes, up or down, from the last two bars of a section to the first two of the next, in \
any of the songs.",
            (Decibels, Goal::AtMost(MOST_CHANGE_AT_A_JOIN)),
            |style| {
                let joins = style.songs.iter().flat_map(joins);
                largest(joins.filter_map(|(_, join)| join.change()))
            },
        ),
        Measure::of_all_songs(
            "Widest song",
            "How much louder a song's loudest section is than its quietest, in the song where that is the most.",
            (Decibels, Goal::AtMost(MOST_CHANGE_OVER_A_SONG)),
            |style| {
                let songs = style.songs.iter();
                largest(songs.filter_map(|song| spread(song, |_| true)))
            },
        ),
        Measure::of_all_songs(
            "Bridge furthest under the section before it",
            "How far a bridge is under the section before it, each whole, in the song where that is the most.",
            (Decibels, Goal::AtLeast(-MOST_BRIDGE_DROP)),
            |style| {
                let songs = style.songs.iter();
                let changes = songs.filter_map(|song| beside(song, SectionKind::Bridge, before));
                changes.min_by(f64::total_cmp)
            },
        ),
        Measure::of_all_songs(
            "Songs the limiter acts in",
            "How many of the songs reach the output's limiter anywhere.",
            (InAHundred, Goal::Unset),
            |style| {
                let songs = style.songs.iter().filter_map(|song| song.limiter);
                mean(songs.map(|limiter| f64::from(limiter.acts())))
            },
        ),
        Measure::of_each_song(
            "Time the limiter acts",
            "How much of a song the output's limiter turns down.",
            (InAHundred, Goal::Unset),
            |song| Some(song.limiter?.share),
        ),
        Measure::of_all_songs(
            "Most the limiter turns down",
            "The most the output's limiter turns any moment of any of the songs down.",
            (Decibels, Goal::Unset),
            |style| {
                let songs = style.songs.iter().filter_map(|song| song.limiter);
                largest(songs.map(|limiter| limiter.most))
            },
        ),
        Measure::of_each_song(
            "Largest change at a join",
            "The most the level changes, up or down, from the last two bars of a section to the first two of the next; a \
join with a player alone on one side is left out.",
            (Decibels, Goal::Unset),
            largest_join,
        ),
        Measure::of_each_song(
            "Quietest to loudest section",
            "How much louder a song's loudest section is than its quietest, the intro and the ending left out.",
            (Decibels, Goal::Unset),
            |song| spread(song, is_inner),
        ),
        Measure::of_each_song(
            "The same with intro and ending",
            "How much louder a song's loudest section is than its quietest, of all its sections.",
            (Decibels, Goal::Unset),
            |song| spread(song, |_| true),
        ),
        Measure::of_each_song(
            "Change when one player comes or goes",
            "The most the level changes, up or down, at a join across which one player alone comes in or drops out.",
            (Decibels, Goal::Unset),
            largest_entry,
        ),
        Measure::of_each_song(
            "First chorus against first verse",
            "How much louder the first chorus is than the first verse, each whole.",
            (Decibels, Goal::Unset),
            |song| {
                let (verse, chorus) = song.verse_and_chorus()?;
                LevelStep::of_sections(verse, chorus).change()
            },
        ),
        Measure::of_each_song(
            "Bridge against the section before it",
            "How much louder a bridge is than the section before it, each whole.",
            (Decibels, Goal::Unset),
            |song| beside(song, SectionKind::Bridge, before),
        ),
        Measure::of_each_song(
            "Bridge against the section after it",
            "How much louder a bridge is than the section after it, each whole.",
            (Decibels, Goal::Unset),
            |song| beside(song, SectionKind::Bridge, after),
        ),
        Measure::of_each_song(
            "Bridge against the first verse",
            "How much louder a bridge is than the first verse, each whole.",
            (Decibels, Goal::Unset),
            |song| beside(song, SectionKind::Bridge, first_verse),
        ),
        Measure::of_each_song(
            "Ending against the section before it",
            "How much louder the ending is than the section before it, each whole.",
            (Decibels, Goal::Unset),
            |song| beside(song, SectionKind::Ending, before),
        ),
        Measure::of_each_song(
            "Ending against the first verse",
            "How much louder the ending is than the first verse, each whole.",
            (Decibels, Goal::Unset),
            |song| beside(song, SectionKind::Ending, first_verse),
        ),
        Measure::of_each_song(
            "A player alone against the band after",
            "How much louder the band's first two bars are than the last two of a player who starts the song alone.",
            (Decibels, Goal::Unset),
            after_a_lone_start,
        ),
    ],
};

/// The larger of some changes, up or down; none where there are none.
fn largest(changes: impl Iterator<Item = f64>) -> Option<f64> {
    changes.map(f64::abs).max_by(f64::total_cmp)
}

/// The changes of level at a song's joins, those with a player alone on one side left out.
pub(super) fn band_joins(song: &HeardSong) -> Vec<(usize, LevelStep<'_>)> {
    let mut joins = joins(song);
    joins.retain(|(_, join)| !join.has_a_lone_player() && join.change().is_some());
    joins
}

fn largest_join(song: &HeardSong) -> Option<f64> {
    largest(
        band_joins(song)
            .iter()
            .filter_map(|(_, join)| join.change()),
    )
}

fn largest_entry(song: &HeardSong) -> Option<f64> {
    let joins = band_joins(song);
    let entries = joins.iter().filter(|(_, join)| join.entries().len() == 1);
    largest(entries.filter_map(|(_, join)| join.change()))
}

fn is_inner(section: &HeardSection) -> bool {
    !matches!(section.part, SectionKind::Intro | SectionKind::Ending)
}

/// How much louder the loudest of some sections is than the quietest.
fn spread(song: &HeardSong, picks: fn(&HeardSection) -> bool) -> Option<f64> {
    let sections = song.sections.iter().filter(|section| picks(section));
    let levels = sections.filter_map(|section| section.levels.as_ref());
    let mut heard: Vec<f64> = levels
        .map(|levels| levels.heard.whole)
        .filter(|level| level.is_finite())
        .collect();
    heard.sort_by(f64::total_cmp);
    Some(heard.last()? - heard.first()?)
}

/// How much louder a song's first section of a kind is than another section.
fn beside(
    song: &HeardSong,
    part: SectionKind,
    other: fn(&HeardSong, usize) -> Option<&HeardSection>,
) -> Option<f64> {
    let place = song
        .sections
        .iter()
        .position(|section| section.part == part)?;
    LevelStep::of_sections(other(song, place)?, &song.sections[place]).change()
}

fn before(song: &HeardSong, place: usize) -> Option<&HeardSection> {
    song.sections.get(place.checked_sub(1)?)
}

fn after(song: &HeardSong, place: usize) -> Option<&HeardSection> {
    song.sections.get(place + 1)
}

fn first_verse(song: &HeardSong, _: usize) -> Option<&HeardSection> {
    song.sections_of(SectionKind::Verse).first().copied()
}

fn after_a_lone_start(song: &HeardSong) -> Option<f64> {
    let (_, join) = joins(song).into_iter().next()?;
    let is_alone = join.before.sounding().len() == 1;
    join.change().filter(|_| is_alone)
}
