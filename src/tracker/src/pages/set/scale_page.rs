// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One scale's page: its name, root and kind, and under them its
//! notes, what uses it, and a keyboard with the scale's keys filled and the root bracketed.

use llamatron_model::schema::tables::file_format::{ScaleSetting, Section};
use llamatron_model::values::note::Note;
use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::{FLAT_NAMES, ROOT_NAMES, SHARP_NAMES};
use llamatron_names::{file_format, fill};
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, marks, messages, named};

use crate::dialogs::grouped_grid;
use crate::fields::field::GridCell;
use crate::fields::owner::ScaleRef;
use crate::fields::question::Question;
use crate::fields::{layout, Layout, Name, SettingsPage};
use crate::keybindings::{KeyClass, ScalePage as Keys};
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::{Style, INDENT};
use crate::ui::page::{Identity, Named};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::uses::{clip_slots_naming, counted, in_a_sentence, scenes_naming, songs_naming};
use crate::widgets::grids::keyboard::{Keyboard, KeyboardView};
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// The octave a scale's notes are spelled in.
pub(crate) const SPELLING_OCTAVE: i64 = 4;

/// The kind of scale a file names.
pub fn scale_kind_name(kind: &str) -> Option<ScaleType> {
    ScaleType::named(kind)
}

/// A kind of scale as the picker shows it, shortened where the long name wouldn't fit.
pub fn scale_label(kind: &str) -> String {
    let short = named_in(labels::MSG_SHORT_SCALE_NAMES, kind);
    if short == kind {
        as_words(kind)
    } else {
        short
    }
}

/// A scale's notes as one line, like D E F G A B C.
pub fn scale_notes(root: &str, kind: &str) -> String {
    let Some(kind) = scale_kind_name(kind) else {
        return String::new();
    };
    let Ok(start) = Note::new(root, SPELLING_OCTAVE, None, None, false) else {
        return String::new();
    };
    kind.get_shape()
        .iter()
        .filter_map(|step| start.half_step(*step).ok())
        .map(|note| note.get_name())
        .collect::<Vec<_>>()
        .join(marks::MSG_SCALE_NOTES_GAP)
}

pub struct ScalePage {
    pub name: String,
}

impl ScalePage {
    fn root_and_kind(&self, app: &App) -> (String, String) {
        root_and_kind(app, &self.name)
    }

    fn uses_line(&self, app: &App) -> String {
        let setlist = app.document.get_setlist();
        let counts = [
            (
                songs_naming(setlist, Section::SCALES, &self.name).len(),
                messages::MSG_SONGS_COUNTED,
            ),
            (
                scenes_naming(setlist, Section::SCALES, &self.name).len(),
                messages::MSG_SCENES_COUNTED,
            ),
            (
                clip_slots_naming(setlist, Section::SCALES, &self.name).len(),
                messages::MSG_CLIPS_COUNTED,
            ),
        ];
        let parts: Vec<String> = counts
            .iter()
            .filter(|(count, _)| *count > 0)
            .map(|(count, words)| counted(*count, words))
            .collect();
        if parts.is_empty() {
            return messages::MSG_SCALE_UNUSED_NOTE.to_string();
        }
        named(
            messages::MSG_SCALE_USES_NOTE,
            &[(fill::USES, in_a_sentence(&parts).as_str().into())],
        )
    }
}

impl Named for ScalePage {
    fn name(&self) -> &'static str {
        "ScalePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for ScalePage {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::SCALES;
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, Section::SCALES, &self.name)
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::SCALES.to_string(),
            named(
                labels::MSG_ITEM_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::SCALES).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SCALES)
    }
}

impl SettingsPage for ScalePage {
    type Owner = ScaleRef;

    fn owner(&self) -> ScaleRef {
        ScaleRef {
            name: self.name.clone(),
        }
    }

    fn layout(&self, _app: &App) -> Layout<ScaleRef> {
        let name = Name::Listed {
            section: Section::SCALES,
            name: self.name.clone(),
            prompt: messages::MSG_RENAME_SCALE_PROMPT,
        };
        Layout {
            name: Some(name),
            fields: vec![
                layout::Field::of(ScaleSetting::ROOT),
                layout::Field::of(ScaleSetting::TYPE),
            ],
            ..Layout::default()
        }
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let (root, kind) = self.root_and_kind(app);
        let notes = named(
            messages::MSG_SCALE_NOTES_DETAIL,
            &[
                (fill::ROOT, root.as_str().into()),
                (fill::KIND, scale_label(&kind).as_str().into()),
                (fill::NOTES, scale_notes(&root, &kind).as_str().into()),
            ],
        );
        let half_steps =
            scale_kind_name(&kind).map_or(Vec::new(), |kind| kind.get_shape().to_vec());
        let mut lines = vec![
            Text::styled(&format!("{INDENT}{notes}"), Style::DIM),
            Text::styled(&self.uses_line(app), Style::DIM),
            Text::default(),
        ];
        let keyboard = Keyboard {
            root,
            half_steps,
            chord: Vec::new(),
        };
        let view = KeyboardView {
            rows: keyboard.plain_rows(),
        };
        lines.extend(view.draw(width, &mut Map::default()));
        lines
    }
}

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
        pages: vec![(None, grid)],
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
        pages.push((Some(page.to_string()), grouped_grid(&placed)));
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
