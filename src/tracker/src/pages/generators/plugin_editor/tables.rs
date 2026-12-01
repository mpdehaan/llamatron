// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tables among a generator's fields: the musician's own settings, a drift's rows, a section's table of steps and
//! a shape's fields.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{SHAPE_PARTS, SHAPE_THENS};
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_names::{file_format, fill, words};
use llamatron_strings::{labels, legends, marks, named};

use super::made::Made;
use super::writing::{data_text, plain_text};
use super::{LEAST_SHAPE_PERCENT, MOST_DENSITY_PERCENT, MOST_SHAPE_PERCENT, MOST_SWELL_PERCENT};
use crate::fields::field::{ChoiceField, Field, NumberField};
use crate::settings::named_in;
use crate::widgets::panels::table::{widths, TableColumn};

/// A musician's table of the song's kinds of section as its view describes it: its caption, the setting saying whether
/// it plays in a kind and its label, the setting saying how much and its label, and the choices of how much.
#[derive(Clone, Copy)]
pub(super) struct SectionTable<'a> {
    pub(super) caption: &'a str,
    pub(super) plays: (&'a str, &'a str),
    pub(super) played: (&'a str, &'a str),
    pub(super) choices: &'a [Plain],
}

impl<'a> Made<'a> {
    /// The musician's kind, which plays the instrument named: whether it plays pitches, and how it gives way and holds its notes.
    pub(super) fn musician_kind(&self) -> (&'static str, bool, &'static str, &'static str) {
        use crate::tables::choices::MUSICIAN_KINDS;
        let instrument = self
            .written(file_format::TrackSetting::INSTRUMENT)
            .map_or("rhythm guitarist".to_string(), data_text);
        *MUSICIAN_KINDS
            .iter()
            .find(|(name, ..)| *name == instrument)
            .unwrap_or(&MUSICIAN_KINDS[0])
    }

    /// One of the musician's settings, or what the musician does with it left out.
    pub(super) fn musician_own(&self, setting: &str) -> String {
        if let Some(written) = self.written(setting) {
            return data_text(written);
        }
        let (_, _, gives_way, notes) = self.musician_kind();
        match setting {
            words::GIVES_WAY => gives_way.to_string(),
            file_format::SetlistSetting::NOTES => notes.to_string(),
            _ => crate::tables::choices::MUSICIAN_DEFAULTS
                .iter()
                .find(|(name, _)| *name == setting)
                .map_or(String::new(), |(_, value)| plain_text(value)),
        }
    }

    /// A drift's rows, a value each, with a cell for each of its two versions.
    pub(super) fn drift_rows(&mut self) -> Vec<Field> {
        let order = [
            file_format::TrackSetting::VELOCITY,
            file_format::Row::PROBABILITY,
            file_format::Row::DEGREE,
            file_format::DriftValue::DEGREE_RANDOM,
            file_format::SongSetting::SCALE,
            file_format::DriftValue::SCALE_PROBABILITY,
            file_format::ScaleSetting::ROOT,
            file_format::DriftValue::ROOT_PROBABILITY,
        ];
        let mut rows = Vec::new();
        for value in order {
            let label = named_in(labels::MSG_DRIFT_VALUE_LABELS, value);
            let mut cells = Vec::new();
            for version in [file_format::DriftVersion::A, file_format::Accidental::FLAT] {
                let setting = format!("{version}_{value}");
                let cell = if value == file_format::SongSetting::SCALE
                    || value == file_format::ScaleSetting::ROOT
                {
                    let current = self
                        .written(&setting)
                        .map_or(marks::MSG_NONE_SHOWN.to_string(), data_text);
                    Field::custom(&label, &current)
                        .with_adjust()
                        .with_enter(legends::What::CHOOSE)
                        .with_clear(legends::What::CLEAR)
                        .writing(&setting)
                } else {
                    let number = self.written(&setting).and_then(Data::as_whole).unwrap_or(0);
                    Field::custom(&label, &number.to_string())
                        .with_adjust()
                        .with_enter(legends::What::EDIT)
                        .with_clear(legends::What::CLEAR)
                        .writing(&setting)
                };
                cells.push(cell);
            }
            rows.push(Field::cells(&label, cells).stepped());
        }
        rows
    }

    /// A musician's table of the song's kinds of section: whether it plays in each, and how much of it.
    pub(super) fn section_table(&mut self, table: SectionTable<'_>) -> Vec<Field> {
        use llamatron_model::schema::tables::file_format::{SceneSetting, SECTION_KINDS};
        let SectionTable {
            caption,
            plays,
            played,
            choices,
        } = table;
        let song = self.app.document.song();
        let used: Vec<String> = song
            .scenes()
            .iter()
            .filter_map(|scene| {
                scene
                    .get_written(SceneSetting::SECTION)
                    .and_then(Data::as_str)
                    .map(str::to_string)
            })
            .collect();
        let by_section = self.written(words::BY_SECTION);
        let own = |kind: &str, name: &str| {
            by_section
                .and_then(|sections| sections.get(kind))
                .and_then(|section| section.get(name))
                .filter(|value| !value.is_null())
                .cloned()
        };
        let kinds: Vec<&str> = SECTION_KINDS
            .iter()
            .filter(|kind| {
                used.iter().any(|each| each == *kind)
                    || own(kind, plays.0).is_some()
                    || own(kind, played.0).is_some()
            })
            .copied()
            .collect();
        let toggle_marks = [marks::MSG_TOGGLE_ON, marks::MSG_FIELD_TOGGLE_OFF];
        let (toggle_picks, played_picks) = (false, true);
        let toggle_values = toggle_marks.map(str::to_string).to_vec();
        let played_values: Vec<String> = choices.iter().map(plain_text).collect();
        let widths = widths(&[
            TableColumn::fitting(plays.1, &toggle_values, toggle_picks),
            TableColumn::fitting(played.1, &played_values, played_picks),
        ]);
        let mut rows = Vec::new();
        for (place, kind) in kinds.iter().enumerate() {
            let on = own(kind, plays.0).is_none_or(|value| value.is_true());
            let mut cells = vec![Field::toggle(plays.1, on)];
            if on {
                let current =
                    own(kind, played.0).map_or(words::WHOLE.to_string(), |value| data_text(&value));
                cells.push(
                    Field::custom(played.1, &current)
                        .with_adjust()
                        .with_enter(legends::What::CHOOSE),
                );
            } else {
                cells.push(Field::custom(played.1, marks::MSG_SITS_OUT_SHOWN));
            }
            let caption = (place == 0).then(|| {
                (
                    caption.to_string(),
                    vec![plays.1.to_string(), played.1.to_string()],
                )
            });
            rows.push(Field::cells(kind, cells).table_row(widths.clone(), caption));
        }
        rows
    }

    /// A Guitarify's bar as its field shows it: the ready-made bar it is, or custom, with its cells and their length.
    pub(super) fn bar_shown(&self) -> String {
        use crate::tables::choices::{DEFAULT_READY_BAR, READY_BARS};
        let (_, default_cell, default_strokes, default_accents) = DEFAULT_READY_BAR;
        let texts = |value: Option<&Data>| {
            value
                .and_then(Data::as_list)
                .map(|items| items.iter().map(data_text).collect::<Vec<_>>())
        };
        let bar = texts(self.written(file_format::GuitarifySetting::BAR)).unwrap_or_else(|| {
            default_strokes
                .iter()
                .map(|stroke| stroke.to_string())
                .collect()
        });
        let accents: Vec<bool> = if self.written(file_format::GuitarifySetting::BAR).is_none()
            && self
                .written(file_format::GuitarifySetting::ACCENTS)
                .is_none()
        {
            default_accents.to_vec()
        } else {
            let written: Vec<bool> = self
                .written(file_format::GuitarifySetting::ACCENTS)
                .and_then(Data::as_list)
                .map_or(Vec::new(), |items| {
                    items.iter().map(|item| item.is_true()).collect()
                });
            let unaccented = false;
            (0..bar.len())
                .map(|place| written.get(place).copied().unwrap_or(unaccented))
                .collect()
        };
        let cell = self
            .written(file_format::GuitarifySetting::CELL)
            .map_or(default_cell.to_string(), data_text);
        let ready = READY_BARS
            .iter()
            .find(|(_, ready_cell, strokes, ready_accents)| {
                *ready_cell == cell
                    && strokes
                        .iter()
                        .map(|stroke| stroke.to_string())
                        .collect::<Vec<_>>()
                        == bar
                    && ready_accents.to_vec() == accents
            });
        let name = ready.map_or(labels::MSG_OWN_BAR.to_string(), |(name, ..)| {
            named_in(labels::MSG_READY_BAR_NAMES, name)
        });
        named(
            marks::MSG_GUITAR_BAR_SHOWN,
            &[
                (fill::NAME, name.as_str().into()),
                (fill::COUNT, bar.len().into()),
                (fill::CELL, cell.as_str().into()),
            ],
        )
    }

    /// A shape's section: its heading, then its start and end, each a percentage, how long it takes, and what it does then.
    pub(super) fn shape_fields(&mut self, shape: &str) -> Vec<Field> {
        let (lowest, highest) = match shape {
            file_format::Shape::DENSITY => (0, MOST_DENSITY_PERCENT),
            file_format::Shape::SWELL => (0, MOST_SWELL_PERCENT),
            _ => (LEAST_SHAPE_PERCENT, MOST_SHAPE_PERCENT),
        };
        let name = named_in(labels::MSG_SHAPE_NAMES, shape);
        let setting = |part: &str| format!("{shape}_{part}");
        let label = |part: &str| {
            named(
                &named_in(labels::MSG_SHAPE_FIELD_LABELS, part),
                &[(fill::SHAPE, name.as_str().into())],
            )
        };
        let part_label = |part: &str| named_in(labels::MSG_SHAPE_PART_LABELS, part);
        let is_set = SHAPE_PARTS
            .iter()
            .any(|part| self.written(&setting(part)).is_some());
        let mut fields = vec![Field::heading(&name, is_set)];
        for part in [file_format::RampPart::START, file_format::RampPart::END] {
            let written = self.written(&setting(part)).and_then(Data::as_i64);
            let shown = written.map_or(marks::MSG_NONE_SHOWN.to_string(), |percent| {
                named(
                    marks::MSG_SHAPE_PERCENT_SHOWN,
                    &[(fill::PERCENT, percent.into())],
                )
            });
            fields.push(
                Field::number(NumberField {
                    label: &label(part),
                    number: written,
                    lowest: Some(lowest),
                    highest: Some(highest),
                    start: UNCHANGED_PERCENT,
                    shown: Some(shown),
                })
                .with_clear(legends::What::CLEAR)
                .with_shown_label(&part_label(part))
                .writing(&setting(part)),
            );
        }
        let over = self.time_field(
            &label(file_format::RampPart::OVER),
            &setting(file_format::RampPart::OVER),
            labels::MSG_WHOLE_SPAN,
        );
        fields.push(
            over.with_shown_label(&part_label(file_format::RampPart::OVER))
                .writing(&setting(file_format::RampPart::OVER)),
        );
        let then = self
            .written(&setting(file_format::ShapePart::THEN))
            .map_or(SHAPE_THENS[0].to_string(), data_text);
        fields.push(
            Field::choice(ChoiceField {
                label: &label(file_format::ShapePart::THEN),
                choices: SHAPE_THENS.iter().map(|each| each.to_string()).collect(),
                current: &then,
                ..ChoiceField::default()
            })
            .with_shown_label(&part_label(file_format::ShapePart::THEN))
            .writing(&setting(file_format::ShapePart::THEN)),
        );
        fields
    }
}
