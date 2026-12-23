// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes a style's measures as a table a musician can read: each measure's name, its number and the number to reach.

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::growth::unreached_states;
use super::heard::StyleSongs;
use super::measure::{Goal, Measure, MeasureGroup, NumberFormat};
use super::registry::{groups, NOTE_GROUPS};
use super::text::{
    MSG_AT_LEAST, MSG_AT_MOST, MSG_BETWEEN, MSG_COLUMNS, MSG_DECIBELS, MSG_LIST_ENTRY, MSG_MISSED,
    MSG_NONE_READ, MSG_NO_GOAL, MSG_STYLE, MSG_UNREACHED,
};

/// The widths of the columns of a measure's name and its number.
const NAME_WIDTH: usize = 50;
const NUMBER_WIDTH: usize = 7;
const IN_A_HUNDRED: f64 = 100.0;

/// The whole report of a style.
pub(super) fn style_report(style: &StyleSongs) -> String {
    let title = [
        (fill::NAME, style.name.into()),
        (fill::KIND, style.genre.into()),
        (fill::COUNT, style.songs.len().into()),
    ];
    let mut lines = vec![named(MSG_STYLE, &title), MSG_COLUMNS.to_string()];
    for group in NOTE_GROUPS {
        lines.extend(group_rows(group, style));
    }
    lines.push(String::new());
    for (player, state) in unreached_states(style) {
        let state = [
            (fill::NAME, player.as_str().into()),
            (fill::NUMBER, state.into()),
        ];
        lines.push(named(MSG_UNREACHED, &state));
    }
    lines.join("\n")
}

/// A text with its blanks filled.
pub(super) fn filled(text: &str, values: &[(&'static str, String)]) -> String {
    let values: Vec<_> = values
        .iter()
        .map(|(name, value)| (*name, value.as_str().into()))
        .collect();
    named(text, &values)
}

/// A change of level with its unit.
pub(super) fn in_decibels(number: f64) -> String {
    let change = shown(number, NumberFormat::Decibels);
    filled(MSG_DECIBELS, &[(fill::VALUE, change)])
}

/// A velocity to the whole number, or that there is none.
pub(super) fn velocity_text(velocity: Option<f64>) -> String {
    velocity.map_or(MSG_NONE_READ.to_string(), |velocity| {
        format!("{velocity:.0}")
    })
}

/// Every measure by subject: its name, what it counts and the number to reach.
pub(super) fn measure_list() -> String {
    let entries = |group: &MeasureGroup| {
        let entries = group.measures.iter().map(list_entry);
        std::iter::once(group.heading.to_string())
            .chain(entries)
            .collect::<Vec<_>>()
            .join("\n")
    };
    groups().map(entries).collect::<Vec<_>>().join("\n\n")
}

fn list_entry(measure: &Measure) -> String {
    let goal = shown_goal(measure.goal, measure.format);
    let entry = [
        (fill::NAME, measure.name.into()),
        (fill::TEXT, measure.counts.into()),
        (fill::VALUE, goal.as_str().into()),
    ];
    named(MSG_LIST_ENTRY, &entry)
}

/// A group's heading and its rows, after an empty line; nothing where none of its measures is of the style.
pub(super) fn group_rows(group: &MeasureGroup, style: &StyleSongs) -> Vec<String> {
    let read = group.measures.iter().filter(|measure| measure.is_of(style));
    let rows: Vec<String> = read.map(|measure| row(measure, style)).collect();
    if rows.is_empty() {
        return rows;
    }
    [vec![String::new(), group.heading.to_string()], rows].concat()
}

fn row(measure: &Measure, style: &StyleSongs) -> String {
    let number = measure.read(style);
    let shown = number.map_or(MSG_NONE_READ.to_string(), |number| {
        shown(number, measure.format)
    });
    let missed = number.and_then(|number| measure.goal.is_reached_by(number)) == Some(false);
    let mark = if missed { MSG_MISSED } else { "" };
    let goal = shown_goal(measure.goal, measure.format);
    format!(
        "  {:<name_width$}{shown:>number_width$}    {goal}{mark}",
        measure.name,
        name_width = NAME_WIDTH,
        number_width = NUMBER_WIDTH,
    )
}

/// A measure's number as it is written.
pub(super) fn shown(number: f64, format: NumberFormat) -> String {
    match format {
        NumberFormat::InAHundred => format!("{:.0}%", number * IN_A_HUNDRED),
        NumberFormat::Amount => format!("{number:.1}"),
        NumberFormat::Times => format!("{number:.2}"),
        NumberFormat::Decibels => format!("{number:+.1}"),
    }
}

fn shown_goal(goal: Goal, format: NumberFormat) -> String {
    let filled = |template: &str, value: f64| {
        named(
            template,
            &[(fill::VALUE, shown(value, format).as_str().into())],
        )
    };
    match goal {
        Goal::AtLeast(least) => filled(MSG_AT_LEAST, least),
        Goal::AtMost(most) => filled(MSG_AT_MOST, most),
        Goal::Between(lowest, highest) => named(
            MSG_BETWEEN,
            &[
                (fill::LOWEST, shown(lowest, format).as_str().into()),
                (fill::HIGHEST, shown(highest, format).as_str().into()),
            ],
        ),
        Goal::Unset => MSG_NO_GOAL.to_string(),
    }
}
