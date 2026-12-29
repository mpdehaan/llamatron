// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes how loud a style's songs are as heard: the measures of it, every section of every song, the largest joins with
//! what causes each, and what the rise from verse to chorus is made of.

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::bass_report::bass_report;
use super::heard::{mean, median, HeardSection, HeardSong, StyleSongs};
use super::joins::{velocity_in, LevelStep, StepCauses};
use super::loudness::band_joins;
use super::measure::NumberFormat::Amount;
use super::player_levels::player_report;
use super::registry::SOUND_GROUPS;
use super::report::{filled, group_rows, in_decibels, shown, velocity_text};
use super::text::{
    MSG_CAUSES, MSG_CHORUS_COLUMNS, MSG_CHORUS_PLAYER, MSG_CHORUS_RISE, MSG_JOIN, MSG_JOINS,
    MSG_JOIN_SHARE, MSG_LEVELS_STYLE, MSG_NONE_READ, MSG_SECTIONS, MSG_SECTIONS_OF_SONG,
    MSG_SECTION_LEVEL,
};

/// How many joins and how many players of a join's change are listed.
const JOINS_LISTED: usize = 5;
const SHARES_LISTED: usize = 4;
/// The least a player's share of a join's change is to be listed, in decibels.
const LEAST_SHARE: f64 = 0.3;

/// The whole report of a style whose songs were played offline.
pub(super) fn level_report(style: &StyleSongs) -> String {
    let title = [
        (fill::NAME, style.name.into()),
        (fill::COUNT, style.songs.len().into()),
    ];
    let parts = [
        vec![named(MSG_LEVELS_STYLE, &title)],
        SOUND_GROUPS
            .iter()
            .flat_map(|group| group_rows(group, style))
            .collect(),
        join_rows(style),
        chorus_rows(style),
        player_report(style),
        bass_report(style),
        section_rows(style),
    ];
    parts.concat().join("\n")
}

/// A line for each song: its sections in order, each with its level and the band's mean velocity.
fn section_rows(style: &StyleSongs) -> Vec<String> {
    let section = |section: &HeardSection| {
        let level = section.levels.as_ref()?.heard.whole;
        let of_section = [
            (fill::PART, section.part.word().to_string()),
            (fill::VALUE, format!("{level:.1}")),
            (fill::VELOCITY, velocity_text(section.band_velocity())),
        ];
        Some(filled(MSG_SECTION_LEVEL, &of_section))
    };
    let song = |song: &HeardSong| {
        let sections: Vec<String> = song.sections.iter().filter_map(section).collect();
        let song = [
            (fill::SONG, song.seed.to_string()),
            (fill::TEXT, sections.join(", ")),
        ];
        filled(MSG_SECTIONS_OF_SONG, &song)
    };
    let heading = [String::new(), MSG_SECTIONS.to_string()];
    heading
        .into_iter()
        .chain(style.songs.iter().map(song))
        .collect()
}

/// A join of a style's songs: its song, the place of the section after it, and the step.
struct StyleJoin<'s> {
    song: &'s HeardSong,
    place: usize,
    step: LevelStep<'s>,
    change: f64,
}

/// The middle join and the largest, and what causes the largest ones.
fn join_rows(style: &StyleSongs) -> Vec<String> {
    let mut joins: Vec<StyleJoin<'_>> = Vec::new();
    for song in &style.songs {
        for (place, step) in band_joins(song) {
            joins.extend(step.change().map(|change| StyleJoin {
                song,
                place,
                step,
                change,
            }));
        }
    }
    joins.sort_by(|one, other| other.change.abs().total_cmp(&one.change.abs()));
    let sizes: Vec<f64> = joins.iter().map(|join| join.change.abs()).collect();
    let (Some(largest), Some(middle)) = (sizes.first().copied(), median(sizes)) else {
        return Vec::new();
    };
    let counted = [
        (fill::COUNT, joins.len().to_string()),
        (fill::MIDDLE, in_decibels(middle)),
        (fill::MOST, in_decibels(largest)),
    ];
    let mut rows = vec![String::new(), filled(MSG_JOINS, &counted)];
    rows.extend(joins.iter().take(JOINS_LISTED).flat_map(join_row));
    rows
}

/// A join, and under it where its change comes from.
fn join_row(join: &StyleJoin<'_>) -> Vec<String> {
    let step = &join.step;
    let place = [
        (fill::SONG, join.song.seed.to_string()),
        (fill::NUMBER, (join.place + 1).to_string()),
        (fill::BEFORE, step.before.part.word().to_string()),
        (fill::AFTER, step.after.part.word().to_string()),
        (fill::AMOUNT, in_decibels(join.change)),
    ];
    let causes = step.causes().map(|causes| causes_text(&causes));
    let under = causes.into_iter().chain([shares(step).join("; ")]);
    let under = under.map(|line| format!("      {line}"));
    [filled(MSG_JOIN, &place)]
        .into_iter()
        .chain(under)
        .collect()
}

/// The parts of a change of level, by what causes each.
fn causes_text(causes: &StepCauses) -> String {
    let causes = [
        (fill::VELOCITY, in_decibels(causes.velocity)),
        (fill::NOTES, in_decibels(causes.notes)),
        (fill::OTHER, in_decibels(causes.entries)),
        (fill::VALUE, in_decibels(causes.guard)),
    ];
    filled(MSG_CAUSES, &causes)
}

/// What the players with the largest shares of a step give it, each with its velocities.
fn shares(step: &LevelStep<'_>) -> Vec<String> {
    let mut shares: Vec<(&str, f64)> = Vec::new();
    for player in step.players() {
        shares.extend(step.share_of(player).map(|share| (player, share)));
    }
    shares.retain(|(_, share)| share.abs() >= LEAST_SHARE);
    shares.sort_by(|(_, one), (_, other)| other.abs().total_cmp(&one.abs()));
    let given = |(player, share): &(&str, f64)| {
        let given = [
            (fill::NAME, player.to_string()),
            (fill::AMOUNT, in_decibels(*share)),
            (
                fill::BEFORE,
                velocity_text(velocity_in(step.before, player)),
            ),
            (fill::AFTER, velocity_text(velocity_in(step.after, player))),
        ];
        filled(MSG_JOIN_SHARE, &given)
    };
    shares.iter().take(SHARES_LISTED).map(given).collect()
}

/// What the rise from first verse to first chorus is made of: how much by velocity, by the notes and by who comes in; and
/// each player's share of it and of the rise of the band's mean velocity, all the mean of the songs.
fn chorus_rows(style: &StyleSongs) -> Vec<String> {
    let pairs = style.songs.iter().filter_map(HeardSong::verse_and_chorus);
    let steps: Vec<LevelStep<'_>> = pairs
        .map(|(verse, chorus)| LevelStep::of_sections(verse, chorus))
        .collect();
    let causes: Vec<StepCauses> = steps.iter().filter_map(LevelStep::causes).collect();
    let Some(causes) = mean_causes(&causes) else {
        return Vec::new();
    };
    let rise = filled(MSG_CHORUS_RISE, &[(fill::WHAT, causes_text(&causes))]);
    let mut rows = vec![String::new(), rise, MSG_CHORUS_COLUMNS.to_string()];
    let players = style.sounding_tracks();
    rows.extend(
        players
            .into_iter()
            .filter_map(|player| chorus_row(player, &steps)),
    );
    rows
}

fn mean_causes(causes: &[StepCauses]) -> Option<StepCauses> {
    let mean_of = |read: fn(&StepCauses) -> f64| mean(causes.iter().map(read));
    Some(StepCauses {
        velocity: mean_of(|causes| causes.velocity)?,
        notes: mean_of(|causes| causes.notes)?,
        entries: mean_of(|causes| causes.entries)?,
        guard: mean_of(|causes| causes.guard)?,
    })
}

/// One player's part of the rise from verse to chorus, and by how much its own sound rises where it plays in both.
fn chorus_row(player: &str, steps: &[LevelStep<'_>]) -> Option<String> {
    let share = mean(steps.iter().filter_map(|step| step.share_of(player)))?;
    let points = mean(
        steps
            .iter()
            .filter_map(|step| step.velocity_share_of(player)),
    )?;
    let own = mean(steps.iter().filter_map(|step| step.change_of(player)));
    let row = [
        (fill::NAME, format!("{player:<10}")),
        (fill::AMOUNT, format!("{:>10}", in_decibels(share))),
        (fill::NUMBER, format!("{:>12}", shown(points, Amount))),
        (
            fill::VALUE,
            format!("{:>12}", own.map_or(MSG_NONE_READ.to_string(), in_decibels)),
        ),
    ];
    Some(filled(MSG_CHORUS_PLAYER, &row))
}
