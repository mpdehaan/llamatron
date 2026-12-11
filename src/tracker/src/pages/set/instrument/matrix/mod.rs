// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix tab.

mod choices;
pub(super) mod sources;
mod table;

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_midi::MAX_CC_NUMBER;
use llamatron_model::schema::tables::limits::MATRIX_SLOTS;
use llamatron_strings::{messages, synths};
use llamatron_synthesis::constants::file_format::BIPOLAR_SOURCES;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::matrix;
use llamatron_synthesis::synth::matrix::text::{
    MSG_MATRIX_DESTINATION_NAMES, MSG_MATRIX_SOURCE_NAMES,
};

pub(super) use self::choices::MatrixChoices;
use self::sources::{control_number, DEFAULT_CC, SOURCES_ONLY};
use self::table::{matrix_columns, MatrixColumn, RouteRow};
use crate::constants::pages;
use crate::constants::spec::{SOURCE_CC, VIA_CC};
use crate::document::settings::named_in;
use crate::fields::controls::table_row::TableRowControl;
use crate::fields::field::{Clearing, Field, NumberField};
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::pages::set::instrument::reset::ResetTarget;
use crate::pages::set::instrument::values::{named_choice, names_in};
use crate::pages::set::instrument::wiring::{Wiring, Write};
use crate::pages::set::instrument::InstrumentEditor;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

pub(super) struct SourceCell<'a> {
    pub label: &'a str,
    pub current: &'a str,
    pub via: bool,
}

impl InstrumentEditor {
    pub(super) fn source_field(cell: &SourceCell<'_>, matrix_choices: &MatrixChoices) -> Field {
        let SourceCell { label, current, via } = *cell;
        let (mut choices, source_names): (Vec<&str>, Vec<&str>) = MSG_MATRIX_SOURCE_NAMES
            .iter()
            .copied()
            .filter(|(source, _)| *source == current || matrix_choices.slots.allows(source))
            .filter(|(source, _)| matrix_choices.oscillators.allows(source))
            .filter(|(source, _)| !via || !SOURCES_ONLY.contains(source))
            .unzip();
        let mut names: Vec<String> = source_names.into_iter().map(String::from).collect();
        let cc_choice = if control_number(current).is_some() { current } else { pages::MIDI_CC };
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
        let destinations: Vec<&str> = MSG_MATRIX_DESTINATION_NAMES
            .iter()
            .map(|(word, _)| *word)
            .filter(|destination| {
                *destination == current || matrix_choices.slots.allows(destination)
            })
            .filter(|destination| {
                *destination == current || matrix_choices.oscillators.allows(destination)
            })
            .collect();
        let names = names_in(MSG_MATRIX_DESTINATION_NAMES, &destinations);
        let listed = matrix_choices.picker_names(&destinations, &names);
        let mut destination = named_choice(label, &destinations, &names, current);
        destination.names = Some(listed);
        Field::choice(destination)
    }

    pub(super) fn cc_text(number: i64) -> String {
        named(matrix::text::MSG_CC_SHOWN, &[(fill::NUMBER, number.into())])
    }

    pub(super) fn amount_range(amount: i64, source: &str, polarity: &str) -> String {
        let both_ways = polarity != spec::UNIPOLAR && BIPOLAR_SOURCES.contains(&source);
        let low = if both_ways { -amount } else { 0 };
        let (low, high) = (Self::amount_text(low), Self::amount_text(amount));
        named(
            synths::MSG_PERCENT_RANGE_SHOWN,
            &[(fill::LOW, low.as_str().into()), (fill::HIGH, high.as_str().into())],
        )
    }

    pub(super) fn matrix_tab(sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let matrix_choices = MatrixChoices::of(sound);
        let widths = MatrixColumn::widths();
        let columns = matrix_columns();
        let mut rows = Vec::new();
        for number in 1..=MATRIX_SLOTS as usize {
            let lane = RouteRow { sound, number, choices: &matrix_choices };
            let cells = columns.iter().map(|column| (column.cell)(&lane, wiring)).collect();
            let remark = Self::lane_remark(sound, number);
            let caption = (number == 1).then(MatrixColumn::caption);
            let label = named(matrix::text::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
            let lane = TableRowControl {
                cells,
                widths: widths.clone(),
                caption,
                remark: Some(remark.clone()),
            };
            let slot = Some(ResetTarget::Slot(spec::MATRIX, number));
            let row = Field::row_of_cells(&label, lane);
            rows.push(wiring.with_reset(slot, row));
            if let Some(cells) = Self::cc_cells(sound, number, wiring) {
                let cc_row = TableRowControl {
                    cells,
                    widths: widths.clone(),
                    caption: None,
                    remark: Some(remark),
                };
                let row = Field::row_of_cells("", cc_row);
                rows.push(wiring.with_reset(slot, row));
            }
        }
        FieldTab::new(synths::MSG_MATRIX_TAB, vec![TabColumn::new(None, rows)])
    }

    pub(super) fn amount_text(amount: i64) -> String {
        let template =
            if amount == 0 { marks::MSG_PERCENT_SHOWN } else { synths::MSG_SIGNED_PERCENT_SHOWN };
        let fill_name = if amount == 0 { fill::PERCENT } else { fill::NUMBER };
        named(template, &[(fill_name, amount.into())])
    }

    fn lane_remark(sound: &Sound, number: usize) -> String {
        let route = sound.matrix_route(number);
        let source = route.get(&matrix::SOURCE);
        let source_shown = match control_number(&source) {
            Some(control) => Self::cc_text(control),
            None => named_in(MSG_MATRIX_SOURCE_NAMES, &source),
        };
        let destination = named_in(MSG_MATRIX_DESTINATION_NAMES, route.get(&matrix::DESTINATION));
        let polarity = route.get(&matrix::POLARITY).word();
        let range = Self::amount_range(route.get(&matrix::AMOUNT), &source, polarity);
        named(
            matrix::text::MSG_ROUTE_REMARK,
            &[
                (fill::SOURCE, source_shown.as_str().into()),
                (fill::DESTINATION, destination.as_str().into()),
                (fill::RANGE, range.as_str().into()),
            ],
        )
    }

    fn cc_cells(sound: &Sound, number: usize, wiring: &mut Wiring) -> Option<Vec<Field>> {
        let route = sound.matrix_route(number);
        let (source, via) =
            (control_number(&route.get(&matrix::SOURCE)), control_number(&route.get(&matrix::VIA)));
        if source.is_none() && via.is_none() {
            return None;
        }
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let source_label = numbered(synths::MSG_SLOT_SOURCE_CC_LABEL);
        let source_cell = match source {
            Some(control) => wiring.connected(
                Write::Item(spec::MATRIX, number, SOURCE_CC),
                Self::cc_cell(&source_label, control),
            ),
            None => Field::fixed(&source_label, ""),
        };
        let mut cells = vec![source_cell];
        if let Some(control) = via {
            cells.push(wiring.connected(
                Write::Item(spec::MATRIX, number, VIA_CC),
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
        .with_clear(Clearing::Reset)
    }
}
