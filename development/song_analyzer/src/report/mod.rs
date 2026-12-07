// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The report of one song's measures as plain text: a line about the song, its sections, the first verse against
//! the first chorus, who plays where, the hook, each section against the one before, and with the parts flag each
//! section's parts. Each table has a legend under it.

mod table;

use llamatron_names::fill;
use llamatron_strings::named;

use crate::heard::{HeardSong, Section};
use crate::measures::distance::Distance;
use crate::measures::hook::HookMeasure;
use crate::measures::part::PartMeasure;
use crate::measures::section::SectionMeasure;
use crate::measures::song::{Contrast, SongMeasure};
use crate::names::{
    BLUE_NOTES, BUSIER, COUNT_FAILED, COUNT_PASSED, DISTANCES_HEADING, DISTANCE_COLUMNS, GUESSED,
    HOOK_COLUMNS, HOOK_HEADING, LIST_JOIN, LONGER_CHORDS, MORE_PLAYERS, NO_HOOK, NO_PART, NO_VALUE,
    NO_VERSE_AND_CHORUS, ONSET_JOIN, PARTS_HEADING, PART_COLUMNS, PEAK_CHECK, PERCENT,
    PLAYERS_HEADING, PLAYS_MARK, RESTS_MARK, RHYTHM_CHECK, SAME_DISTANCE, SAME_MARK,
    SECTIONS_HEADING, SECTION_COLUMNS, SONG_HEADING, SONG_LINE, VERSE_AND_CHORUS, WIDER_SPAN,
};
use crate::pitch::note_name;
use crate::report::table::{table, table_with_legend};
use crate::roles::Role;

/// Whether each section's table of parts is printed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Detail {
    Sections,
    Parts,
}

/// The whole report of one song.
pub(crate) fn report(song: &HeardSong, measure: &SongMeasure, detail: Detail) -> Vec<String> {
    let mut lines = vec![
        named(SONG_HEADING, &[(fill::NAME, song.name.as_str().into())]),
        song_line(song, measure),
    ];
    lines.push(SECTIONS_HEADING.to_string());
    lines.extend(table_with_legend(
        &SECTION_COLUMNS,
        &section_rows(song, measure),
    ));
    lines.push(contrast_line(measure.contrast(song)));
    lines.push(PLAYERS_HEADING.to_string());
    lines.extend(players_grid(song, measure));
    lines.extend(hook_lines(measure.hook.as_ref()));
    lines.push(DISTANCES_HEADING.to_string());
    lines.extend(table_with_legend(
        &DISTANCE_COLUMNS,
        &distance_rows(song, &measure.distances),
    ));
    if detail == Detail::Parts {
        lines.extend(parts_lines(song, measure));
    }
    lines
}

fn song_line(song: &HeardSong, measure: &SongMeasure) -> String {
    named(
        SONG_LINE,
        &[
            (fill::TEMPO, one_place(song.tempo).into()),
            (fill::KIND, measure.feel.text().into()),
            (
                fill::KEY,
                format!("{} {}", measure.key.root, measure.key.kind).into(),
            ),
            (fill::COUNT, song.parts.len().into()),
            (fill::FIRST, role_name(song, measure.roles.tune).into()),
            (fill::LAST, role_name(song, measure.roles.bass).into()),
        ],
    )
}

fn role_name(song: &HeardSong, role: Option<Role>) -> String {
    let Some(role) = role else {
        return NO_PART.to_string();
    };
    let name = song.parts[role.place].name.clone();
    if role.guessed {
        return named(GUESSED, &[(fill::NAME, name.into())]);
    }
    name
}

fn section_rows(song: &HeardSong, measure: &SongMeasure) -> Vec<Vec<String>> {
    song.sections
        .iter()
        .zip(&measure.sections)
        .enumerate()
        .map(|(place, (section, section_measure))| {
            section_row(song, place, section, section_measure)
        })
        .collect()
}

fn section_row(
    song: &HeardSong,
    place: usize,
    section: &Section,
    measure: &SectionMeasure,
) -> Vec<String> {
    vec![
        section.name.clone(),
        section.kind.clone().unwrap_or_else(|| NO_VALUE.to_string()),
        one_place(song.bars_in(section)),
        planned_energy(song, place),
        one_place(measure.starts_a_bar),
        one_place(measure.mean_velocity),
        measure.players.to_string(),
        measure.band.low_notes.to_string(),
        maybe_percent(measure.band.crowding),
        maybe_percent(measure.band.bass_with_kick),
        one_place(measure.harmony.changes_a_bar),
        percent(measure.harmony.seventh_share),
        tune_cell(measure),
    ]
}

fn planned_energy(song: &HeardSong, place: usize) -> String {
    song.planned_energy
        .as_ref()
        .and_then(|energies| energies.get(place))
        .map_or(NO_VALUE.to_string(), i64::to_string)
}

fn tune_cell(measure: &SectionMeasure) -> String {
    let Some(peak) = measure.tune_peak else {
        return NO_VALUE.to_string();
    };
    let blue = measure.blue_share.map_or(0.0, |share| share * PERCENT);
    named(
        BLUE_NOTES,
        &[
            (fill::VALUE, note_name(peak).into()),
            (fill::PERCENT, one_place(blue).into()),
        ],
    )
}

/// A row for each track, a column for each section in the order of the sections table, marked where the track plays.
fn players_grid(song: &HeardSong, measure: &SongMeasure) -> Vec<String> {
    let mut headings = vec![PART_COLUMNS[0].0.to_string()];
    headings.extend((1..=song.sections.len()).map(|number| number.to_string()));
    let rows: Vec<Vec<String>> = song
        .parts
        .iter()
        .enumerate()
        .map(|(place, part)| player_row(&part.name, place, measure))
        .collect();
    table(&headings, &rows)
}

fn player_row(name: &str, place: usize, measure: &SongMeasure) -> Vec<String> {
    let mut row = vec![name.to_string()];
    row.extend(
        measure
            .sections
            .iter()
            .map(|section| plays_mark(section, place)),
    );
    row
}

fn plays_mark(section: &SectionMeasure, place: usize) -> String {
    let plays = section.parts.iter().any(|(found, _)| *found == place);
    if plays { PLAYS_MARK } else { RESTS_MARK }.to_string()
}

fn hook_lines(hook: Option<&HookMeasure>) -> Vec<String> {
    let Some(hook) = hook else {
        return vec![NO_HOOK.to_string()];
    };
    let mut row = vec![hook.note_count.to_string(), hook.pitch_count.to_string()];
    row.extend(hook.scores.iter().map(|score| two_places(*score)));
    row.push(hook.syncopation.map_or(NO_VALUE.to_string(), one_place));
    row.push(one_place(hook.over_accompaniment));
    row.push(hook_checks(hook));
    let mut lines = vec![HOOK_HEADING.to_string()];
    lines.extend(table_with_legend(&HOOK_COLUMNS, &[row]));
    lines
}

fn hook_checks(hook: &HookMeasure) -> String {
    let rhythm = hook
        .rhythm_unlike_verse
        .map_or(NO_VALUE.to_string(), |passed| {
            count_text(RHYTHM_CHECK, passed)
        });
    [rhythm, count_text(PEAK_CHECK, hook.peak_above_before)].join(LIST_JOIN)
}

fn distance_rows(song: &HeardSong, distances: &[Option<Distance>]) -> Vec<Vec<String>> {
    song.sections
        .iter()
        .zip(distances)
        .filter_map(|(section, distance)| {
            distance.as_ref().map(|found| distance_row(section, found))
        })
        .collect()
}

fn distance_row(section: &Section, distance: &Distance) -> Vec<String> {
    vec![
        section.name.clone(),
        distance.melody.map_or(NO_VALUE.to_string(), distance_cell),
        distance_cell(distance.harmony),
        distance_cell(distance.groove),
    ]
}

/// A distance, marked as the same when under the threshold of WIZ-60.22.
fn distance_cell(distance: f64) -> String {
    if distance < SAME_DISTANCE {
        return named(SAME_MARK, &[(fill::VALUE, two_places(distance).into())]);
    }
    two_places(distance)
}

fn parts_lines(song: &HeardSong, measure: &SongMeasure) -> Vec<String> {
    let mut lines = Vec::new();
    for (section, section_measure) in song.sections.iter().zip(&measure.sections) {
        lines.push(named(
            PARTS_HEADING,
            &[(fill::NAME, section.name.as_str().into())],
        ));
        let rows: Vec<Vec<String>> = section_measure
            .parts
            .iter()
            .map(|(place, part)| part_row(&song.parts[*place].name, part))
            .collect();
        let headings: Vec<String> = PART_COLUMNS
            .iter()
            .map(|(heading, _)| heading.to_string())
            .collect();
        lines.extend(table(&headings, &rows));
    }
    lines.extend(table_with_legend(&PART_COLUMNS, &[]).into_iter().skip(1));
    lines
}

fn part_row(name: &str, part: &PartMeasure) -> Vec<String> {
    vec![
        name.to_string(),
        one_place(part.notes_a_bar),
        one_place(part.mean_velocity),
        part.velocity_spread.to_string(),
        note_name(part.lowest),
        note_name(part.highest),
        one_place(part.beats_long),
        part.most_at_once.to_string(),
        part.onset_shares.map(percent).join(ONSET_JOIN),
        part.syncopation.map_or(NO_VALUE.to_string(), one_place),
        part.pitch_count.to_string(),
        part.rhythm_count.to_string(),
        percent(part.same_bar_share),
        percent(part.rest_share),
    ]
}

fn contrast_line(contrast: Option<Contrast>) -> String {
    let Some(contrast) = contrast else {
        return NO_VERSE_AND_CHORUS.to_string();
    };
    let counts = [
        (MORE_PLAYERS, contrast.more_players),
        (WIDER_SPAN, contrast.wider_span),
        (LONGER_CHORDS, contrast.chord_lengths_change),
        (BUSIER, contrast.busier),
    ];
    let shown: Vec<String> = counts
        .iter()
        .map(|(name, passed)| count_text(name, *passed))
        .collect();
    named(
        VERSE_AND_CHORUS,
        &[(fill::VALUE, shown.join(LIST_JOIN).into())],
    )
}

fn count_text(name: &str, passed: bool) -> String {
    let template = if passed { COUNT_PASSED } else { COUNT_FAILED };
    named(template, &[(fill::NAME, name.into())])
}

fn one_place(value: f64) -> String {
    format!("{value:.1}")
}

fn two_places(value: f64) -> String {
    format!("{value:.2}")
}

fn percent(share: f64) -> String {
    format!("{:.0}", share * PERCENT)
}

fn maybe_percent(share: Option<f64>) -> String {
    share.map_or(NO_VALUE.to_string(), percent)
}
