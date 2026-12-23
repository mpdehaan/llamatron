// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes how loud a style's players are beside one another: each alone against the band, the velocity each writes in its
//! states, and the drums whose hits stand out most.

use std::collections::BTreeMap;

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_strings::text::fill;

use super::heard::{mean, median, DeclaredStates, HeardClip, HeardSection, StyleSongs, TrackRole};
use super::report::{filled, in_decibels, velocity_text};
use super::text::{
    MSG_DRUM_HIT, MSG_DRUM_HITS, MSG_PLAYER_LEVEL, MSG_PLAYER_LEVELS, MSG_STATE_VELOCITIES,
    MSG_STATE_VELOCITY,
};

/// How many drums are listed.
const DRUMS_LISTED: usize = 12;

/// Three tables, each after an empty line and its heading.
pub(super) fn player_report(style: &StyleSongs) -> Vec<String> {
    let tables = [
        (MSG_PLAYER_LEVELS, player_rows(style)),
        (MSG_STATE_VELOCITIES, state_rows(style)),
        (MSG_DRUM_HITS, drum_rows(style)),
    ];
    let table = |(heading, rows): (&str, Vec<String>)| {
        [String::new(), heading.to_string()].into_iter().chain(rows)
    };
    tables.into_iter().flat_map(table).collect()
}

/// Every clip of a style that sounds, with its section.
fn sounding_clips(style: &StyleSongs) -> impl Iterator<Item = (&HeardSection, &HeardClip)> {
    let sections = style.songs.iter().flat_map(|song| &song.sections);
    let clips = sections.flat_map(|section| section.clips.iter().map(move |clip| (section, clip)));
    clips.filter(|(_, clip)| clip.role != TrackRole::Guide && !clip.notes.is_empty())
}

/// How loud each player is alone against the band, the middle of the sections it plays in, by its sound.
fn player_rows(style: &StyleSongs) -> Vec<String> {
    let mut players: BTreeMap<(&str, &str), Vec<f64>> = BTreeMap::new();
    for (section, clip) in sounding_clips(style) {
        if let (Some(band), Some(played)) = (&section.levels, &clip.played) {
            let player = (clip.track.as_str(), played.sound.as_str());
            let over = played.levels.whole - band.unguarded.whole;
            players.entry(player).or_default().push(over);
        }
    }
    let row = |((player, sound), levels): ((&str, &str), Vec<f64>)| {
        let row = [
            (fill::NAME, format!("{player:<10}")),
            (fill::VALUE, format!("{:>10}", in_decibels(median(levels)?))),
            (fill::SOUND, sound.to_string()),
        ];
        Some(filled(MSG_PLAYER_LEVEL, &row))
    };
    players.into_iter().filter_map(row).collect()
}

/// The mean velocity of what each player plays in each of its states.
fn state_rows(style: &StyleSongs) -> Vec<String> {
    let row = |states: &DeclaredStates| {
        let clips = sounding_clips(style).filter(|(_, clip)| clip.track == states.player);
        let mut velocities: Vec<Vec<f64>> = vec![Vec::new(); states.enters.len()];
        for (section, clip) in clips {
            let Some(state) = section.state_of(&states.player) else {
                continue;
            };
            velocities[state].extend(clip.notes.iter().map(|note| note.velocity as f64));
        }
        let is_heard = velocities.iter().any(|state| !state.is_empty());
        let means = velocities
            .into_iter()
            .map(|state| format!("{:>6}", velocity_text(mean(state))));
        let row = [
            (fill::NAME, format!("{:<10}", states.player)),
            (fill::NUMBERS, means.collect::<String>()),
        ];
        is_heard.then(|| filled(MSG_STATE_VELOCITY, &row))
    };
    style.states.iter().filter_map(row).collect()
}

/// What is read of a drum in one kind of section: its velocities, and how far its hits pass what else sounds, over every
/// frequency and between 2 and 5 kHz.
#[derive(Default)]
struct DrumReadings {
    velocities: Vec<f64>,
    whole: Vec<f64>,
    presence: Vec<f64>,
}

/// The middle hit of a drum in one kind of section.
struct DrumMiddle<'s> {
    drum: &'s str,
    part: &'static str,
    velocity: f64,
    whole: f64,
    presence: f64,
}

/// The drums whose hits pass everything else that sounds by the most between 2 and 5 kHz, by kind of section.
fn drum_rows(style: &StyleSongs) -> Vec<String> {
    let row = |middle: &DrumMiddle<'_>| {
        let row = [
            (fill::NAME, format!("{:<16}", middle.drum)),
            (fill::PART, format!("{:<11}", middle.part)),
            (fill::VELOCITY, format!("{:>4.0}", middle.velocity)),
            (fill::VALUE, format!("{:>10}", in_decibels(middle.whole))),
            (
                fill::AMOUNT,
                format!("{:>10}", in_decibels(middle.presence)),
            ),
        ];
        filled(MSG_DRUM_HIT, &row)
    };
    let mut middles = drum_middles(style);
    middles.sort_by(|one, other| other.presence.total_cmp(&one.presence));
    middles.iter().take(DRUMS_LISTED).map(row).collect()
}

fn drum_middles(style: &StyleSongs) -> Vec<DrumMiddle<'_>> {
    let mut drums: BTreeMap<(&str, &'static str), DrumReadings> = BTreeMap::new();
    for (section, clip) in sounding_clips(style) {
        for hits in clip.played.iter().flat_map(|played| &played.hits) {
            let readings = drums.entry((&hits.drum, section.part.word())).or_default();
            readings.velocities.push(hits.velocity);
            readings.whole.push(hits.over_the_rest.whole);
            readings.presence.push(hits.over_the_rest.presence);
        }
    }
    let middle = |((drum, part), readings): ((_, _), DrumReadings)| {
        Some(DrumMiddle {
            drum,
            part,
            velocity: median(readings.velocities)?,
            whole: median(readings.whole)?,
            presence: median(readings.presence)?,
        })
    };
    drums.into_iter().filter_map(middle).collect()
}
