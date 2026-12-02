// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pickers of a scale's root and kind: the roots laid out as a keyboard, and the kinds on pages of grouped columns
//! with the notes of the kind under the cursor said underneath.

use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::{FLAT_NAMES, ROOT_NAMES, SHARP_NAMES};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, messages, named};

use crate::dialogs::grouped_grid;
use crate::fields::question::Question;
use crate::music::scales::{scale_label, scale_notes};
use crate::page_core::app::App;
use crate::widgets::panels::grid_picker::{GridCell, GridPage};

/// A scale's root and kind as the file names them, both empty where no scale has the name.
pub(crate) fn root_and_kind(app: &App, scale: &str) -> (String, String) {
    match app.document.get_setlist().get_named_scale(scale) {
        Some(found) => (
            found.get_root().as_str().unwrap_or("").to_string(),
            found.get_kind().as_str().unwrap_or("").to_string(),
        ),
        None => (String::new(), String::new()),
    }
}

/// The kinds of scale in two pages of grouped columns, as the Kind picker lays them out: each page's name, and its columns,
/// each a list of groups, a heading and the kinds under it by the names the file writes.
type KindColumn = &'static [(&'static str, &'static [&'static str])];
const KIND_PAGES: &[(&str, &[KindColumn])] = &[
    (
        labels::MSG_SCALE_PAGE_COMMON,
        &[
            &[(
                labels::MSG_SCALE_GROUP_MODES,
                &[
                    file_format::Quality::MAJOR,
                    file_format::ScaleKind::IONIAN,
                    file_format::ScaleKind::DORIAN,
                    file_format::ScaleKind::PHRYGIAN,
                    file_format::ScaleKind::LYDIAN,
                    file_format::ScaleKind::MIXOLYDIAN,
                    file_format::NamedProgression::MINOR,
                    file_format::ScaleKind::AEOLIAN,
                    file_format::ScaleKind::NATURAL_MINOR,
                    file_format::ScaleKind::LOCRIAN,
                ],
            )],
            &[
                (
                    labels::MSG_SCALE_GROUP_MINOR_AND_MAJOR,
                    &[
                        file_format::ScaleKind::HARMONIC_MINOR,
                        file_format::ScaleKind::MELODIC_MINOR,
                        file_format::ScaleKind::HARMONIC_MAJOR,
                    ],
                ),
                (
                    labels::MSG_SCALE_GROUP_SYMMETRIC,
                    &[
                        file_format::ScaleKind::CHROMATIC,
                        file_format::ScaleKind::WHOLE_TONE,
                        file_format::ScaleKind::WHOLE_HALF_DIMINISHED,
                        file_format::ScaleKind::HALF_WHOLE_DIMINISHED,
                        file_format::Quality::AUGMENTED,
                    ],
                ),
            ],
            &[(
                labels::MSG_SCALE_GROUP_PENTATONIC_AND_BLUES,
                &[
                    file_format::ScaleKind::MAJOR_PENTATONIC,
                    file_format::ScaleKind::MINOR_PENTATONIC,
                    file_format::ScaleKind::BLUES,
                    file_format::ScaleKind::MAJOR_BLUES,
                    file_format::ScaleKind::EGYPTIAN,
                ],
            )],
        ],
    ),
    (
        labels::MSG_SCALE_PAGE_JAZZ_AND_WORLD,
        &[
            &[
                (
                    labels::MSG_SCALE_GROUP_MELODIC_MINOR,
                    &[
                        file_format::ScaleKind::MELODIC_MINOR,
                        file_format::ScaleKind::DORIAN_FLAT2,
                        file_format::ScaleKind::LYDIAN_AUGMENTED,
                        file_format::ScaleKind::LYDIAN_DOMINANT,
                        file_format::ScaleKind::MIXOLYDIAN_FLAT6,
                        file_format::ScaleKind::LOCRIAN_NATURAL2,
                        file_format::ScaleKind::ALTERED,
                    ],
                ),
                (
                    labels::MSG_SCALE_GROUP_JAZZ,
                    &[
                        file_format::ScaleKind::BEBOP_DOMINANT,
                        file_format::ScaleKind::BEBOP_MAJOR,
                        file_format::ScaleKind::PROMETHEUS,
                    ],
                ),
            ],
            &[(
                labels::MSG_SCALE_GROUP_MIDDLE_EAST_AND_EUROPE,
                &[
                    file_format::ScaleKind::PHRYGIAN_DOMINANT,
                    file_format::ScaleKind::DOUBLE_HARMONIC,
                    file_format::ScaleKind::HUNGARIAN_MINOR,
                    file_format::ScaleKind::HUNGARIAN_MAJOR,
                    file_format::ScaleKind::UKRAINIAN_DORIAN,
                    file_format::ScaleKind::PERSIAN,
                    file_format::ScaleKind::NEAPOLITAN_MINOR,
                    file_format::ScaleKind::NEAPOLITAN_MAJOR,
                    file_format::ScaleKind::ENIGMATIC,
                ],
            )],
            &[
                (
                    labels::MSG_SCALE_GROUP_EAST_ASIA,
                    &[
                        file_format::ScaleKind::HIRAJOSHI,
                        file_format::ScaleKind::IN_SEN,
                        file_format::ScaleKind::IWATO,
                        file_format::ScaleKind::KUMOI,
                        file_format::ScaleKind::YO,
                        file_format::ScaleKind::RYUKYU,
                    ],
                ),
                (
                    labels::MSG_SCALE_GROUP_INDIA,
                    &[
                        file_format::ScaleKind::TODI,
                        file_format::ScaleKind::MARWA,
                        file_format::ScaleKind::PURVI,
                    ],
                ),
            ],
        ],
    ),
];

/// A root's place in the list of every root, which the Root field's picker chooses from.
fn root_place(name: &str) -> Option<usize> {
    ROOT_NAMES.iter().position(|each| *each == name)
}

/// The roots as a keyboard: the sharps' names in a row, and under each the flat it shares a key with, a gap where the
/// key has no flat.
fn root_keyboard() -> Vec<Vec<GridCell>> {
    let mut sharps = Vec::new();
    let mut flats = Vec::new();
    for (sharp, flat) in SHARP_NAMES.iter().zip(FLAT_NAMES) {
        sharps.push(root_place(sharp).map_or(GridCell::Gap, GridCell::Choice));
        let own_flat = if flat == sharp {
            None
        } else {
            root_place(flat)
        };
        flats.push(own_flat.map_or(GridCell::Gap, GridCell::Choice));
    }
    vec![sharps, flats]
}

/// The Root field's picker: the roots laid out as a keyboard, opening on the scale's root.
pub(crate) fn root_picker(root: &str) -> Question {
    let names: Vec<String> = ROOT_NAMES.iter().map(|name| name.to_string()).collect();
    let grid = root_keyboard();
    Question::Grid {
        title: messages::MSG_ROOT_TITLE.to_string(),
        options: names.clone(),
        current: root_place(root).unwrap_or(0),
        choices: names,
        pages: vec![GridPage::unnamed(grid)],
        details: None,
    }
}

/// A kind's place in the list of every kind, the first where the list has none of the name.
fn kind_place(kinds: &[String], name: &str) -> usize {
    let found = kinds.iter().position(|each| each == name);
    found.unwrap_or(0)
}

/// A column of the Kind picker: its groups, each a heading and the places of its kinds in the list of every kind.
fn placed_column(groups: KindColumn, kinds: &[String]) -> Vec<(String, Vec<usize>)> {
    let mut column = Vec::new();
    for (heading, names) in groups {
        let mut places = Vec::new();
        for name in *names {
            places.push(kind_place(kinds, name));
        }
        column.push((heading.to_string(), places));
    }
    column
}

/// The notes of a kind of scale on a root, as the Kind picker says them under its choices.
fn notes_detail(root: &str, kind: &str) -> String {
    let label = scale_label(kind);
    let notes = scale_notes(root, kind);
    let words = [
        (fill::ROOT, root.into()),
        (fill::KIND, label.as_str().into()),
        (fill::NOTES, notes.as_str().into()),
    ];
    named(messages::MSG_SCALE_NOTES_DETAIL, &words)
}

/// The Kind field's picker: the kinds on their pages, with the notes of the one under the cursor said underneath.
pub(crate) fn kind_picker(root: &str, kind: &str) -> Question {
    let kinds = ScaleType::file_names();
    let mut shown = Vec::new();
    let mut details = Vec::new();
    for each in &kinds {
        shown.push(scale_label(each));
        details.push(notes_detail(root, each));
    }
    let mut pages = Vec::new();
    for (page, columns) in KIND_PAGES {
        let mut placed = Vec::new();
        for groups in *columns {
            placed.push(placed_column(groups, &kinds));
        }
        pages.push(GridPage::named(page, grouped_grid(&placed)));
    }
    Question::Grid {
        title: named(messages::MSG_KIND_TITLE, &[(fill::ROOT, root.into())]),
        options: shown,
        current: kind_place(&kinds, kind),
        choices: kinds,
        pages,
        details: Some(details),
    }
}
