// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes a line for the band of a set's song and for each player alone: how loud it is, how much of it lies low, how far
//! it moves a speaker's cone, and its strongest low frequency. Tabs part the columns.

use llamatron_synthesis::dsp::PERCENT;

use super::low_end::{LowEnd, PlayerLowEnd, SongLowEnd};
use super::set_report::BETWEEN_COLUMNS;

/// The decibels of a tenfold in power.
const DECIBELS_A_DECADE: f64 = 10.0;

/// The lines of a set's song: the band, with what the guard changes and how much of the travel two players share, then
/// each player with its share of the travel.
pub(super) fn low_end_rows(file: &str, low_end: &SongLowEnd) -> Vec<String> {
    let band = [in_percent(low_end.shared_travel()), number(low_end.guard)];
    let mut rows = vec![row(file, &low_end.band, &band)];
    for player in &low_end.players {
        let share = in_percent(low_end.travel_share(player));
        rows.push(row(file, player, &[share, String::new()]));
    }
    rows
}

fn row(file: &str, player: &PlayerLowEnd, last: &[String]) -> String {
    let named = [file, &player.name, &player.sound].map(str::to_string);
    let stretches = [&player.song, &player.loudest].map(columns);
    let strongest = player.strongest_hertz;
    let strongest = [strongest.map_or(String::new(), |hertz| format!("{hertz:.0}"))];
    [&named[..], &stretches.concat(), &strongest, last]
        .concat()
        .join(BETWEEN_COLUMNS)
}

/// A stretch's loudness, its shares below 100 Hz and from 100 to 200 Hz, its level below 100 Hz and its cone travel.
fn columns(low_end: &LowEnd) -> Vec<String> {
    let power = low_end.power.max(f64::MIN_POSITIVE);
    vec![
        number(low_end.loudness),
        in_percent(low_end.deep / power),
        in_percent(low_end.low / power),
        number(decibels(low_end.deep)),
        number(decibels(low_end.travel)),
    ]
}

fn decibels(power: f64) -> f64 {
    DECIBELS_A_DECADE * power.log10()
}

fn number(value: f64) -> String {
    format!("{value:.1}")
}

fn in_percent(share: f64) -> String {
    format!("{:.0}", share * PERCENT)
}
