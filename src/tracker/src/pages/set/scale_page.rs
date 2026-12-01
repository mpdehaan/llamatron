// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One scale's page: its name, root and kind, and under them its
//! notes, what uses it, and a keyboard with the scale's keys filled and the root bracketed.

use llamatron_model::schema::tables::file_format::Section;
use llamatron_model::values::note::Note;
use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::{FLAT_NAMES, ROOT_NAMES, SHARP_NAMES};
use llamatron_names::{file_format, fill};
use llamatron_strings::marks;
use llamatron_strings::spoken::as_words;
use llamatron_strings::{labels, legends, messages, named};

use crate::dialogs::grouped_grid;
use crate::dialogs::rename::ask_rename;
use crate::forms::handlers::Change;
use crate::forms::nodes::{Edit, Field, GridCell};
use crate::keybindings::{KeyClass, ScalePage as Keys};
use crate::pages::field_page::{Form, Node};
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::{Style, INDENT};
use crate::ui::page::Identity;
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::uses::{clip_slots_naming, counted, in_a_sentence, scenes_naming, songs_naming};
use crate::widgets::grids::keyboard::{Keyboard, KeyboardView};
use crate::widgets::map::Map;
use crate::widgets::Widget;

const NAME: usize = 0;
const ROOT: usize = 1;
const KIND: usize = 2;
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

impl Identity for ScalePage {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::SCALES;
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, Section::SCALES, &self.name)
    }

    fn name(&self) -> &'static str {
        "ScalePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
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

impl Form for ScalePage {
    /// ENTER on the Name field and F2 ask for a new name, refusing an empty one or one already taken.
    fn rename(&self, app: &mut App) -> Option<()> {
        ask_rename(
            app,
            Section::SCALES,
            &self.name,
            messages::MSG_RENAME_SCALE_PROMPT,
        );
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let (root, kind) = self.root_and_kind(app);
        let fields = vec![
            Field::name(NAME, &self.name),
            root_field(&self.name, &root),
            kind_field(&self.name, &kind),
        ];
        fields
            .into_iter()
            .map(|field| Node::Field(Box::new(field)))
            .collect()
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
fn root_and_kind(app: &App, scale: &str) -> (String, String) {
    match app.document.get_setlist().get_named_scale(scale) {
        Some(found) => (
            found.get_root().as_str().unwrap_or("").to_string(),
            found.get_kind().as_str().unwrap_or("").to_string(),
        ),
        None => (String::new(), String::new()),
    }
}

/// The scale's Root: stepped a half step, chosen from a picker of the roots.
fn root_field(scale: &str, root: &str) -> Field {
    let changed = scale.to_string();
    let opened = scale.to_string();
    Field::custom(ROOT, labels::MSG_ROOT_LABEL, root)
        .with_adjust()
        .with_enter(legends::What::CHOOSE)
        .on_change(move |app, change| change_root(app, &changed, change))
        .asks(move |app| root_asked(app, &opened))
}

/// The scale's Kind: stepped along every kind, chosen from a picker of them in groups.
fn kind_field(scale: &str, kind: &str) -> Field {
    let changed = scale.to_string();
    let opened = scale.to_string();
    Field::custom(KIND, labels::MSG_KIND_LABEL, &as_words(kind))
        .with_adjust()
        .with_enter(legends::What::CHOOSE)
        .on_change(move |app, change| change_kind(app, &changed, change))
        .asks(move |app| kind_asked(app, &opened))
}

/// ENTER on the Root: a picker of the roots, on the scale's.
fn root_asked(app: &App, scale: &str) -> Edit {
    let (root, _) = root_and_kind(app, scale);
    root_picker(&root)
}

/// ENTER on the Kind: a picker of the kinds in groups, on the scale's.
fn kind_asked(app: &App, scale: &str) -> Edit {
    let (root, kind) = root_and_kind(app, scale);
    kind_picker(&root, &kind)
}

/// The Root stepped a half step, flats kept flat and anything else sharp, or chosen. A scale named for its notes is not
/// renamed to follow them.
fn change_root(app: &mut App, scale: &str, change: &Change) {
    let root = match change {
        Change::Stepped(offset) => {
            let (current, _) = root_and_kind(app, scale);
            stepped_root(&current, *offset)
        }
        Change::Chosen(chosen) => chosen.clone(),
        Change::Number(_) | Change::Typed(_) | Change::Picked(_) => return,
    };
    app.document.change_set(|setlist| {
        if let Some(found) = setlist.get_named_scale_mut(scale) {
            found.set_root(&root);
        }
    });
}

/// A root a half step on, among the flat names for a flat root and the sharp names for any other.
fn stepped_root(root: &str, offset: i64) -> String {
    let flat = FLAT_NAMES.contains(&root) && !SHARP_NAMES.contains(&root);
    let spelled = if flat { FLAT_NAMES } else { SHARP_NAMES };
    let names: Vec<String> = spelled.iter().map(|name| name.to_string()).collect();
    crate::forms::nodes::stepped(&names, root, offset)
}

/// The Kind stepped along every kind, or chosen.
fn change_kind(app: &mut App, scale: &str, change: &Change) {
    let kind = match change {
        Change::Stepped(offset) => {
            let (_, current) = root_and_kind(app, scale);
            crate::forms::nodes::stepped(&ScaleType::file_names(), &current, *offset)
        }
        Change::Chosen(chosen) => chosen.clone(),
        Change::Number(_) | Change::Typed(_) | Change::Picked(_) => return,
    };
    app.document.change_set(|setlist| {
        if let Some(found) = setlist.get_named_scale_mut(scale) {
            found.set_kind(&kind);
        }
    });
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
fn root_picker(root: &str) -> Edit {
    let names: Vec<String> = ROOT_NAMES.iter().map(|name| name.to_string()).collect();
    let grid = root_keyboard();
    Edit::AskGrid {
        title: messages::MSG_ROOT_TITLE.to_string(),
        options: names.clone(),
        current: root_place(root).unwrap_or(0),
        choices: names,
        pages: vec![(None, grid)],
        details: None,
    }
}

/// The Kind field's picker: the kinds on their pages, with the notes of the one under the cursor said underneath.
fn kind_picker(root: &str, kind: &str) -> Edit {
    let kinds = ScaleType::file_names();
    let shown: Vec<String> = kinds.iter().map(|each| scale_label(each)).collect();
    let place_of = |name: &str| kinds.iter().position(|each| each == name).unwrap_or(0);
    let pages = KIND_PAGES
        .iter()
        .map(|(page, columns)| {
            let columns: Vec<Vec<(String, Vec<usize>)>> = columns
                .iter()
                .map(|groups| {
                    groups
                        .iter()
                        .map(|(heading, names)| {
                            (
                                heading.to_string(),
                                names.iter().map(|name| place_of(name)).collect(),
                            )
                        })
                        .collect()
                })
                .collect();
            (Some(page.to_string()), grouped_grid(&columns))
        })
        .collect();
    let details = kinds
        .iter()
        .zip(&shown)
        .map(|(each, label)| {
            let notes = scale_notes(root, each);
            named(
                messages::MSG_SCALE_NOTES_DETAIL,
                &[
                    (fill::ROOT, root.into()),
                    (fill::KIND, label.as_str().into()),
                    (fill::NOTES, notes.as_str().into()),
                ],
            )
        })
        .collect();
    Edit::AskGrid {
        title: named(messages::MSG_KIND_TITLE, &[(fill::ROOT, root.into())]),
        options: shown,
        current: place_of(kind),
        choices: kinds,
        pages,
        details: Some(details),
    }
}
