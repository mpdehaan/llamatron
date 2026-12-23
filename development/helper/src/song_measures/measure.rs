// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a measure of a style's songs is: its name, what it counts in one sentence, how it is read, the number to reach
//! where there is one, and how its number is written for a person.

use super::heard::{mean, HeardSong, StyleSongs};

/// How a measure is read: from each song, the style's number being the mean of the songs that have one; or from all the
/// style's songs together.
#[derive(Clone, Copy)]
pub(super) enum MeasureReading {
    EachSong(fn(&HeardSong) -> Option<f64>),
    AllSongs(fn(&StyleSongs) -> Option<f64>),
}

/// The number a measure should reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Goal {
    AtLeast(f64),
    AtMost(f64),
    Between(f64, f64),
    /// The number each style should reach is not declared for the style yet, or nothing is asked of it.
    Unset,
}

impl Goal {
    /// Whether a number reaches the goal; none where there is no goal.
    pub(super) fn is_reached_by(self, number: f64) -> Option<bool> {
        match self {
            Goal::AtLeast(least) => Some(number >= least),
            Goal::AtMost(most) => Some(number <= most),
            Goal::Between(least, most) => Some((least..=most).contains(&number)),
            Goal::Unset => None,
        }
    }
}

/// How a measure's number is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NumberFormat {
    /// A share, as so many in a hundred.
    InAHundred,
    /// A count or an amount, to one decimal.
    Amount,
    /// A ratio of two amounts, to two decimals.
    Times,
    /// A change of level, in decibels to one decimal, with its sign.
    Decibels,
}

/// One measure of a style's songs.
pub(super) struct Measure {
    pub(super) name: &'static str,
    /// What it counts, in one sentence.
    pub(super) counts: &'static str,
    pub(super) format: NumberFormat,
    pub(super) goal: Goal,
    pub(super) reading: MeasureReading,
    /// The genre the measure is of, where it is of one alone.
    pub(super) genre: Option<&'static str>,
}

impl Measure {
    /// A measure read from each song, of every genre.
    pub(super) const fn of_each_song(
        name: &'static str,
        counts: &'static str,
        (format, goal): (NumberFormat, Goal),
        read: fn(&HeardSong) -> Option<f64>,
    ) -> Measure {
        Measure {
            name,
            counts,
            format,
            goal,
            reading: MeasureReading::EachSong(read),
            genre: None,
        }
    }

    /// A measure read from all of a style's songs together, of every genre.
    pub(super) const fn of_all_songs(
        name: &'static str,
        counts: &'static str,
        (format, goal): (NumberFormat, Goal),
        read: fn(&StyleSongs) -> Option<f64>,
    ) -> Measure {
        Measure {
            name,
            counts,
            format,
            goal,
            reading: MeasureReading::AllSongs(read),
            genre: None,
        }
    }

    /// The measure, of one genre's styles alone.
    pub(super) const fn of_genre(self, genre: &'static str) -> Measure {
        Measure {
            genre: Some(genre),
            ..self
        }
    }

    /// Whether the measure is asked of a style: a style of its genre, where it is of one.
    pub(super) fn is_of(&self, style: &StyleSongs) -> bool {
        self.genre.is_none_or(|genre| genre == style.genre)
    }

    /// The measure's number for a style; none where none of its songs has one.
    pub(super) fn read(&self, style: &StyleSongs) -> Option<f64> {
        match self.reading {
            MeasureReading::EachSong(read) => mean(style.songs.iter().filter_map(read)),
            MeasureReading::AllSongs(read) => read(style),
        }
    }
}

/// Measures of one subject.
pub(super) struct MeasureGroup {
    pub(super) heading: &'static str,
    pub(super) measures: &'static [Measure],
}
