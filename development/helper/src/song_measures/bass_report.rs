// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes the low end of a style's songs: how much of the band lies below 100 Hz and from 100 to 200 Hz, how far it moves
//! a speaker's cone, and how much of that each player gives; each number the middle one of the songs.

use std::collections::BTreeMap;

use llamatron_strings::text::fill;

use super::heard::{median, StyleSongs};
use super::measure::NumberFormat::InAHundred;
use super::report::{filled, in_decibels, shown};
use super::text::{MSG_BASS, MSG_BASS_COLUMNS, MSG_BASS_PLAYER, MSG_CONE_TRAVEL, MSG_NONE_READ};
use crate::sound_levels::low_end::{LowEnd, SongLowEnd};

/// The decibels of a tenfold in power.
const DECIBELS_A_DECADE: f64 = 10.0;

/// What is read of a player in the songs it plays in: its share of the cone travel, its level below 100 Hz against the
/// band's, and its strongest low frequency.
#[derive(Default)]
struct PlayerBass {
    shares: Vec<f64>,
    levels: Vec<f64>,
    hertz: Vec<f64>,
}

/// The band's low end and a line a player, after an empty line.
pub(super) fn bass_report(style: &StyleSongs) -> Vec<String> {
    let mut songs: Vec<&SongLowEnd> = Vec::new();
    songs.extend(style.songs.iter().filter_map(|song| song.low_end.as_ref()));
    if songs.is_empty() {
        return Vec::new();
    }
    let middle = |read: &dyn Fn(&SongLowEnd) -> f64| {
        let numbers = songs.iter().map(|song| read(song)).collect();
        median(numbers).unwrap_or_default()
    };
    let share = |read: &dyn Fn(&SongLowEnd) -> f64| shown(middle(read), InAHundred);
    let deep = |low_end: &LowEnd| low_end.deep / low_end.power;
    let low = |low_end: &LowEnd| low_end.low / low_end.power;
    let band = [
        (fill::BEFORE, share(&|song| deep(&song.band.song))),
        (fill::AFTER, share(&|song| low(&song.band.song))),
        (fill::LOWEST, share(&|song| deep(&song.band.loudest))),
        (fill::HIGHEST, share(&|song| low(&song.band.loudest))),
    ];
    let travel = middle(&|song| decibels(song.band.song.travel / song.band.song.power));
    let travel = [
        (fill::VALUE, in_decibels(travel)),
        (fill::AMOUNT, share(&SongLowEnd::shared_travel)),
        (fill::OTHER, in_decibels(middle(&|song| song.guard))),
    ];
    let heading = [
        String::new(),
        filled(MSG_BASS, &band),
        filled(MSG_CONE_TRAVEL, &travel),
        MSG_BASS_COLUMNS.to_string(),
    ];
    [&heading[..], &player_rows(&songs)].concat()
}

fn player_rows(songs: &[&SongLowEnd]) -> Vec<String> {
    let mut players: BTreeMap<&str, PlayerBass> = BTreeMap::new();
    for song in songs {
        for player in &song.players {
            let read = players.entry(&player.name).or_default();
            read.shares.push(song.travel_share(player));
            let level = decibels(player.song.deep / song.band.song.deep);
            read.levels.push(level);
            read.hertz.extend(player.strongest_hertz);
        }
    }
    players.into_iter().filter_map(player_row).collect()
}

fn player_row((name, bass): (&str, PlayerBass)) -> Option<String> {
    let strongest = median(bass.hertz);
    let strongest = strongest.map_or(MSG_NONE_READ.to_string(), |hertz| format!("{hertz:.0}"));
    let row = [
        (fill::NAME, format!("{name:<10}")),
        (
            fill::AMOUNT,
            format!("{:>14}", shown(median(bass.shares)?, InAHundred)),
        ),
        (
            fill::VALUE,
            format!("{:>16}", in_decibels(median(bass.levels)?)),
        ),
        (fill::NUMBER, format!("{strongest:>14}")),
    ];
    Some(filled(MSG_BASS_PLAYER, &row))
}

fn decibels(ratio: f64) -> f64 {
    DECIBELS_A_DECADE * ratio.log10()
}
