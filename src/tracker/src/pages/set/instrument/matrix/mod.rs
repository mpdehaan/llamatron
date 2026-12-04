// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix tab.

mod choices;
pub(super) mod sources;
mod table;

use llamatron_backend::parts::synth::matrix;
use llamatron_model::schema::tables::limits::MATRIX_SLOTS;
use llamatron_names::file_format::{BIPOLAR_SOURCES, MATRIX_DESTINATIONS, MATRIX_SOURCES};
use llamatron_names::midi::MAX_CC_NUMBER;
use llamatron_names::{fill, page_names, spec};
use llamatron_strings::{labels, marks, messages, named, synths};

pub(super) use self::choices::MatrixChoices;
use self::sources::{control_number, DEFAULT_CC, SOURCES_ONLY};
use self::table::{matrix_columns, Lane, MatrixColumn};
use crate::document::settings::named_in;
use crate::fields::controls::table_row::TableRowControl;
use crate::fields::field::{Field, NumberField};
use crate::fields::tab_box::{Tab, TabColumn};
use crate::pages::set::instrument::values::{named_choice, names_in, text};
use crate::pages::set::instrument::wiring::{Wiring, Write};
use crate::pages::set::instrument::InstrumentEditor;
use crate::playback::instrument_sound::Sound;

pub(super) struct SourceCell<'a> {
    pub label: &'a str,
    pub current: &'a str,
    pub via: bool,
}

impl InstrumentEditor {
    pub(super) fn source_field(cell: &SourceCell<'_>, matrix_choices: &MatrixChoices) -> Field {
        let SourceCell {
            label,
            current,
            via,
        } = *cell;
        let sources: Vec<&str> = MATRIX_SOURCES
            .iter()
            .copied()
            .filter(|source| *source == current || matrix_choices.slots.allows(source))
            .filter(|source| matrix_choices.oscillators.allows(source))
            .filter(|source| !via || !SOURCES_ONLY.contains(source))
            .collect();
        let mut choices: Vec<&str> = sources.clone();
        let mut names = names_in(labels::MSG_MATRIX_SOURCE_NAMES, &sources);
        let cc_choice = if control_number(current).is_some() {
            current
        } else {
            page_names::MIDI_CC
        };
        choices.push(cc_choice);
        names.push(synths::MSG_MIDI_CC_CHOICE.to_string());
        let listed = matrix_choices.picker_names(&choices, &names);
        let mut source = named_choice(label, &choices, &names, current);
        source.names = Some(listed);
        Field::choice(source)
    }

    pub(super) fn destination_field(
        label: &str,
        current: &str,
        matrix_choices: &MatrixChoices,
    ) -> Field {
        let destinations: Vec<&str> = MATRIX_DESTINATIONS
            .iter()
            .copied()
            .filter(|destination| {
                *destination == current || matrix_choices.slots.allows(destination)
            })
            .filter(|destination| {
                *destination == current || matrix_choices.oscillators.allows(destination)
            })
            .collect();
        let names = names_in(labels::MSG_MATRIX_DESTINATION_NAMES, &destinations);
        let listed = matrix_choices.picker_names(&destinations, &names);
        let mut destination = named_choice(label, &destinations, &names, current);
        destination.names = Some(listed);
        Field::choice(destination)
    }

    pub(super) fn cc_text(number: i64) -> String {
        named(
            matrix::texts::MSG_CC_SHOWN,
            &[(fill::NUMBER, number.into())],
        )
    }

    pub(super) fn amount_range(amount: i64, source: &str, polarity: &str) -> String {
        let both_ways = polarity != spec::UNIPOLAR && BIPOLAR_SOURCES.contains(&source);
        let low = if both_ways { -amount } else { 0 };
        let (low, high) = (Self::amount_text(low), Self::amount_text(amount));
        named(
            synths::MSG_PERCENT_RANGE_SHOWN,
            &[
                (fill::LOW, low.as_str().into()),
                (fill::HIGH, high.as_str().into()),
            ],
        )
    }

    pub(super) fn matrix_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let matrix_choices = MatrixChoices::of(sound);
        let widths = MatrixColumn::widths();
        let columns = matrix_columns();
        let mut rows = Vec::new();
        for number in 1..=MATRIX_SLOTS as usize {
            let lane = Lane {
                sound,
                number,
                choices: &matrix_choices,
            };
            let cells = columns
                .iter()
                .map(|column| (column.cell)(&lane, wiring))
                .collect();
            let remark = Self::lane_remark(sound, number);
            let caption = (number == 1).then(MatrixColumn::caption);
            let label = named(
                matrix::texts::MSG_LANE_LABEL,
                &[(fill::NUMBER, number.into())],
            );
            let lane = TableRowControl {
                cells,
                widths: widths.clone(),
                caption,
                remark: Some(remark.clone()),
            };
            let source = Write::Item(spec::MATRIX, number, spec::SOURCE);
            let row = Field::row_of_cells(&label, lane);
            rows.push(wiring.with_reset(source, row));
            if let Some(cells) = Self::cc_cells(sound, number, wiring) {
                let cc_row = TableRowControl {
                    cells,
                    widths: widths.clone(),
                    caption: None,
                    remark: Some(remark),
                };
                let row = Field::row_of_cells("", cc_row);
                rows.push(wiring.with_reset(source, row));
            }
        }
        Tab::new(synths::MSG_MATRIX_TAB, vec![TabColumn::new(None, rows)])
    }

    pub(super) fn amount_text(amount: i64) -> String {
        let template = if amount == 0 {
            marks::MSG_PERCENT_SHOWN
        } else {
            synths::MSG_SIGNED_PERCENT_SHOWN
        };
        let fill_name = if amount == 0 {
            fill::PERCENT
        } else {
            fill::NUMBER
        };
        named(template, &[(fill_name, amount.into())])
    }

    fn lane_remark(sound: &Sound, number: usize) -> String {
        let slot_text = |name: &str| text(&sound.matrix_setting(number, name));
        let source = slot_text(spec::SOURCE);
        let source_shown = match control_number(&source) {
            Some(control) => Self::cc_text(control),
            None => named_in(labels::MSG_MATRIX_SOURCE_NAMES, &source),
        };
        let destination = named_in(
            labels::MSG_MATRIX_DESTINATION_NAMES,
            &slot_text(spec::DESTINATION),
        );
        let range = Self::amount_range(
            sound
                .matrix_setting(number, spec::AMOUNT)
                .as_i64()
                .unwrap_or(0),
            &source,
            &slot_text(spec::POLARITY),
        );
        named(
            matrix::texts::MSG_ROUTE_REMARK,
            &[
                (fill::SOURCE, source_shown.as_str().into()),
                (fill::DESTINATION, destination.as_str().into()),
                (fill::RANGE, range.as_str().into()),
            ],
        )
    }

    fn cc_cells(sound: &Sound, number: usize, wiring: &mut Wiring) -> Option<Vec<Field>> {
        let read = |name: &str| control_number(&text(&sound.matrix_setting(number, name)));
        let (source, via) = (read(spec::SOURCE), read(spec::VIA));
        if source.is_none() && via.is_none() {
            return None;
        }
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let source_label = numbered(synths::MSG_SLOT_SOURCE_CC_LABEL);
        let source_cell = match source {
            Some(control) => wiring.connected(
                Write::Item(spec::MATRIX, number, spec::SOURCE_CC),
                Self::cc_cell(&source_label, control),
            ),
            None => Field::fixed(&source_label, ""),
        };
        let mut cells = vec![source_cell];
        if let Some(control) = via {
            cells.push(wiring.connected(
                Write::Item(spec::MATRIX, number, spec::VIA_CC),
                Self::cc_cell(&numbered(synths::MSG_SLOT_VIA_CC_LABEL), control),
            ));
        }
        Some(cells)
    }

    fn cc_cell(label: &str, control: i64) -> Field {
        Field::number(NumberField {
            label,
            number: Some(control),
            lowest: Some(0),
            highest: Some(MAX_CC_NUMBER),
            start: DEFAULT_CC,
            shown: Some(Self::cc_text(control)),
            prompt: Some(messages::MSG_MIDI_CC_TITLE.to_string()),
            ..NumberField::default()
        })
        .with_clear(&Self::cc_text(DEFAULT_CC))
    }
}
