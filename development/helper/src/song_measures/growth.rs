// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of whether a song grows: its chorus against its verse, its last chorus against its first, its levels,
//! and which players sound where.

use std::collections::BTreeSet;

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::song::constants::genres::ROCK;
use llamatron_song_writing::chart::SectionKind;
use llamatron_song_writing::energy::MOST_ENERGY;

use super::contrast::differences_of_playing;
use super::heard::{
    mean, one_if, share_of, share_where, HeardClip, HeardSection, HeardSong, StyleSongs, TrackRole,
};
use super::measure::NumberFormat::{Amount, InAHundred, Times};
use super::measure::{Goal, Measure, MeasureGroup};

/// How many times its first chorus's notes a last chorus has, in a song that grows.
const FULLER_BY: f64 = 1.1;
/// The differences of playing between verse and chorus, of the four, in a song that grows.
const DIFFERENCES_OF_PLAYING: usize = 2;
/// The songs of sixty that grow.
const SONGS_THAT_GROW: f64 = 54.0 / 60.0;
/// The level under which some player is silent.
const FULL_LEVEL: i64 = 8;

pub(super) static GROWTH: MeasureGroup = MeasureGroup {
    heading: "The song grows",
    measures: &[
        Measure::of_each_song(
            "Chorus louder than verse",
            "How much louder the band's mean note is in the first chorus than in the first verse, of 127; in a song \
of one kind of main section, the loudest of them than the first.",
            (Amount, Goal::Unset),
            chorus_louder_by,
        ),
        Measure::of_each_song(
            "Last chorus fuller than first",
            "The band's notes a bar in the last main section, as a multiple of the first's.",
            (Times, Goal::AtLeast(FULLER_BY)),
            last_chorus_fuller_by,
        ),
        Measure::of_each_song(
            "Songs that grow",
            "The songs whose last chorus has 1.1 times the first's notes a bar or more, and whose chorus is told from \
the verse by two or more of the four differences of playing.",
            (InAHundred, Goal::AtLeast(SONGS_THAT_GROW)),
            |song| grows(song).map(one_if),
        ),
        Measure::of_each_song(
            "Differences of playing, of four",
            "How many of the four are true of a song's chorus against its verse: a player more is in; the chord players' \
notes ring twice as long or are struck more often; the band is 5 half steps wider; the drummer marks the time elsewhere or \
plays another beat.",
            (Amount, Goal::AtLeast(DIFFERENCES_OF_PLAYING as f64)),
            |song| differences_of_playing(song).map(|count| count as f64),
        ),
        Measure::of_each_song(
            "Levels from quietest to loudest",
            "The steps of Energy from a song's quietest section to its loudest.",
            (Amount, Goal::Unset),
            energy_span,
        ),
        Measure::of_all_songs(
            "States no song reaches",
            "The states the players and the drummer declare that are at levels no section of any song has.",
            (Amount, Goal::AtMost(0.0)),
            |style| Some(unreached_states(style).len() as f64),
        ),
        Measure::of_each_song(
            "Sets of players in a song",
            "How many different sets of players a song's sections have.",
            (Amount, Goal::Unset),
            sets_of_players,
        ),
        Measure::of_each_song(
            "Joins where a player enters or leaves",
            "The joins between two sections across which the set of players changes.",
            (InAHundred, Goal::Unset),
            joins_that_change_players,
        ),
        Measure::of_each_song(
            "A player out under level 8",
            "The sections under Energy 8 in which at least one of the song's players is silent.",
            (InAHundred, Goal::AtLeast(1.0)),
            quiet_sections_with_a_player_out,
        ),
        Measure::of_each_song(
            "Second line from the second chorus",
            "The main sections after the first in which the lead or the voices sound under the tune.",
            (InAHundred, Goal::AtLeast(1.0)),
            later_choruses_with_a_second_line,
        ),
        Measure::of_all_songs(
            "Clips that play nothing",
            "The clips written into the songs that play no note at all.",
            (Amount, Goal::AtMost(0.0)),
            silent_clips,
        ),
        Measure::of_each_song(
            "Every change on beat 1 for everyone",
            "The entrances and exits of players that fall on a section's first bar, where a band also has some come in \
or stop inside a section.",
            (InAHundred, Goal::Unset),
            changes_at_a_section_start,
        )
        .of_genre(ROCK),
    ],
};

/// The band's mean loudness in a section.
fn loudness(section: &HeardSection) -> Option<f64> {
    mean(
        section
            .notes_of(HeardClip::is_of_the_band)
            .iter()
            .map(|note| note.velocity as f64),
    )
}

/// The band's notes a bar in a section.
fn notes_a_bar(section: &HeardSection) -> Option<f64> {
    share_of(
        section.notes_of(HeardClip::is_of_the_band).len(),
        section.bars,
    )
}

fn chorus_louder_by(song: &HeardSong) -> Option<f64> {
    if let Some((verse, chorus)) = song.verse_and_chorus() {
        return Some(loudness(chorus)? - loudness(verse)?);
    }
    let levels: Vec<f64> = song
        .main_sections()
        .into_iter()
        .filter_map(loudness)
        .collect();
    let loudest = levels.iter().copied().max_by(f64::total_cmp)?;
    Some(loudest - levels[0])
}

fn last_chorus_fuller_by(song: &HeardSong) -> Option<f64> {
    let main = song.main_sections();
    let [first, .., last] = main.as_slice() else {
        return None;
    };
    let first_notes = notes_a_bar(first).filter(|notes| *notes > 0.0)?;
    Some(notes_a_bar(last)? / first_notes)
}

/// Whether a song's last chorus is fuller than its first; none where it has only one main section.
pub(super) fn ends_fuller(song: &HeardSong) -> Option<bool> {
    last_chorus_fuller_by(song).map(|times| times >= FULLER_BY)
}

/// Whether a song's last chorus is fuller than its first, and its chorus told from its verse by how it is played; of a
/// song with no verse or no chorus the first is asked alone.
pub(super) fn grows(song: &HeardSong) -> Option<bool> {
    let is_told = differences_of_playing(song).is_none_or(|count| count >= DIFFERENCES_OF_PLAYING);
    ends_fuller(song).map(|fuller| fuller && is_told)
}

fn energy_span(song: &HeardSong) -> Option<f64> {
    let levels = || song.sections.iter().map(|section| section.energy);
    Some((levels().max()? - levels().min()?) as f64)
}

/// A state no song of a style reaches: the player, and which of the player's states it is, counted from 1.
pub(super) fn unreached_states(style: &StyleSongs) -> Vec<(String, usize)> {
    let sections = style.songs.iter().flat_map(|song| &song.sections);
    let reached: BTreeSet<i64> = sections.map(|section| section.energy).collect();
    let mut unreached = Vec::new();
    for declared in &style.states {
        let ends = declared
            .enters
            .iter()
            .skip(1)
            .copied()
            .chain([MOST_ENERGY + 1]);
        for (place, (start, end)) in declared.enters.iter().copied().zip(ends).enumerate() {
            if start < end && reached.range(start..end).next().is_none() {
                unreached.push((declared.player.clone(), place + 1));
            }
        }
    }
    unreached
}

fn sets_of_players(song: &HeardSong) -> Option<f64> {
    let sets: BTreeSet<BTreeSet<&str>> = song.sections.iter().map(HeardSection::sounding).collect();
    (!sets.is_empty()).then_some(sets.len() as f64)
}

fn joins_that_change_players(song: &HeardSong) -> Option<f64> {
    let joins: Vec<_> = song.sections.windows(PAIR).collect();
    share_where(&joins, |pair| pair[0].sounding() != pair[1].sounding())
}

fn quiet_sections_with_a_player_out(song: &HeardSong) -> Option<f64> {
    let everyone: BTreeSet<&str> = song
        .sections
        .iter()
        .flat_map(HeardSection::players)
        .collect();
    let quiet: Vec<_> = song
        .sections
        .iter()
        .filter(|each| each.energy < FULL_LEVEL)
        .collect();
    share_where(&quiet, |section| section.players().len() < everyone.len())
}

fn later_choruses_with_a_second_line(song: &HeardSong) -> Option<f64> {
    let later: Vec<_> = song.main_sections().into_iter().skip(1).collect();
    share_where(&later, |section| section.has_second_line())
}

fn silent_clips(style: &StyleSongs) -> Option<f64> {
    let sections = style.songs.iter().flat_map(|song| &song.sections);
    let clips = sections.flat_map(|section| &section.clips);
    let silent = clips.filter(|clip| clip.role != TrackRole::Guide && clip.notes.is_empty());
    Some(silent.count() as f64)
}

/// The share of players' entrances and exits, inside the song, that fall on a section's first bar.
fn changes_at_a_section_start(song: &HeardSong) -> Option<f64> {
    let (mut at_start, mut inside) = (0, 0);
    let inner = song
        .sections
        .windows(PAIR)
        .filter(|pair| pair[1].part != SectionKind::Ending);
    for pair in inner {
        let (before, after) = (pair[0].players(), pair[1].players());
        for player in before.symmetric_difference(&after) {
            let clip = pair[1].clips.iter().find(|clip| clip.track == *player);
            let first = clip.and_then(|clip| clip.notes.first());
            if first.is_some_and(|note| note.bar() > 0) {
                inside += 1;
            } else {
                at_start += 1;
            }
        }
    }
    share_of(at_start, at_start + inside)
}
