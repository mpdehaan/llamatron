// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix tab: a lane for each route, its cells drawn from the route's rows, a row under it holding the number
//! of the MIDI CC its Source or Via reads, and a line saying what the cursor's lane does.

mod table;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::limits::MATRIX_SLOTS;
use llamatron_strings::synths;
use llamatron_synthesis::constants::file_format::BIPOLAR_SOURCES;
use llamatron_synthesis::constants::spec::MATRIX;
use llamatron_synthesis::synth::matrix;
use llamatron_synthesis::synth::matrix::offered::destination_names;
use llamatron_synthesis::synth::matrix::settings::{MatrixRoute, Polarity};
use llamatron_synthesis::synth::matrix::text::MSG_MATRIX_SOURCE_NAMES;
use llamatron_synthesis::synth::matrix::{AMOUNT, DESTINATION, POLARITY, SOURCE, VIA};
use llamatron_synthesis::synth::sound::list_item::SoundListItem as _;

use self::table::{matrix_columns, MatrixColumn};
use crate::document::settings::named_in;
use crate::fields::controls::table_row::TableRowControl;
use crate::fields::field::Field;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::number_format::shown_number;
use crate::fields::settings_target::SettingsTarget as _;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::pages::set::instrument::reset::ResetTarget;
use crate::pages::set::instrument::voice_part_settings::{SoundItemRef, SoundOwner};
use crate::pages::set::instrument::wiring::Wiring;
use crate::pages::set::instrument::InstrumentEditor;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

/// A lane's route as its cells edit it, on the page drawing it.
type RouteCells<'a> = TargetContext<'a, SoundItemRef<MatrixRoute>>;

impl InstrumentEditor {
    pub(super) fn matrix_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let setlist = app.document.setlist();
        let widths = MatrixColumn::widths(setlist);
        let columns = matrix_columns();
        let mut rows = Vec::new();
        for number in 1..=MATRIX_SLOTS as usize {
            let owner = SoundOwner::Instrument(self.name.clone());
            let route = SoundItemRef::<MatrixRoute>::new(owner, number, sound);
            let lane = TargetContext { app, target: &route };
            let slot = Some(ResetTarget::Slot(MATRIX, number));
            let cell = |setting: SettingId| wiring.with_reset(slot, setting_field(setting, &lane));
            let cells = columns.iter().map(|column| cell(column.setting)).collect();
            let remark = lane_remark(&sound.synth().list_item(number), setlist);
            let caption = (number == 1).then(MatrixColumn::caption);
            let label = named(matrix::text::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
            let lane_row = TableRowControl {
                cells,
                widths: widths.clone(),
                caption,
                remark: Some(remark.clone()),
            };
            let control_cells = control_cells(&lane, cell);
            rows.push(wiring.with_reset(slot, Field::row_of_cells(&label, lane_row)));
            if let Some(cells) = control_cells {
                let cc_row = TableRowControl {
                    cells,
                    widths: widths.clone(),
                    caption: None,
                    remark: Some(remark),
                };
                rows.push(wiring.with_reset(slot, Field::row_of_cells("", cc_row)));
            }
        }
        FieldTab::new(synths::MSG_MATRIX_TAB, vec![TabColumn::new(None, rows)])
    }
}

/// The cells of the row under a lane, where its Source or Via reads a MIDI CC: the number of each CC read, under its
/// Source or its Via, the Source's cell left blank where only the Via reads one.
fn control_cells(lane: &RouteCells<'_>, cell: impl Fn(SettingId) -> Field) -> Option<Vec<Field>> {
    let shown = |setting: SettingId| {
        let facts = lane.target.row_facts(&lane.app.document, setting)?;
        Some(facts).filter(|facts| facts.is_shown).map(|_| cell(setting))
    };
    let (source, via) = (SOURCE.id().again(), VIA.id().again());
    let (source_cell, via_cell) = (shown(source), shown(via));
    if source_cell.is_none() && via_cell.is_none() {
        return None;
    }
    let blank = || {
        let facts = lane.target.row_facts(&lane.app.document, source);
        let labels = facts.and_then(|facts| lane.target.field_labels(&facts));
        Field::fixed(&labels.map(|labels| labels.full).unwrap_or_default(), "")
    };
    let mut cells = vec![source_cell.unwrap_or_else(blank)];
    cells.extend(via_cell);
    Some(cells)
}

/// A route's Amount as its cell shows it.
pub(super) fn amount_text(amount: i64, setlist: &Setlist) -> String {
    shown_number(&AMOUNT.format(), amount, setlist)
}

/// A CC a route reads, as the line under the table names it.
pub(super) fn control_text(number: i64) -> String {
    named(matrix::text::MSG_CC_SHOWN, &[(fill::NUMBER, number.into())])
}

/// The range a route moves its destination over: both ways where it reads a source swinging both ways and is not
/// Unipolar, else from none.
fn amount_range(route: &MatrixRoute, setlist: &Setlist) -> String {
    let amount = route.get(&AMOUNT);
    let both_ways = route.get(&POLARITY) != Polarity::Unipolar
        && BIPOLAR_SOURCES.contains(&route.get(&SOURCE).as_str());
    let low = if both_ways { -amount } else { 0 };
    let (low, high) = (amount_text(low, setlist), amount_text(amount, setlist));
    named(
        synths::MSG_PERCENT_RANGE_SHOWN,
        &[(fill::LOW, low.as_str().into()), (fill::HIGH, high.as_str().into())],
    )
}

/// The line saying what a lane does: what it reads, what it moves, and over what range.
fn lane_remark(route: &MatrixRoute, setlist: &Setlist) -> String {
    let control = MatrixRoute::row(SOURCE.id().again()).map(|row| row.value.own(route));
    let source_shown = match control {
        Some(PlainValue::Whole(control)) => control_text(control),
        _ => named_in(MSG_MATRIX_SOURCE_NAMES, &route.get(&SOURCE)),
    };
    let destination = named_in(destination_names(), route.get(&DESTINATION));
    let range = amount_range(route, setlist);
    named(
        matrix::text::MSG_ROUTE_REMARK,
        &[
            (fill::SOURCE, source_shown.as_str().into()),
            (fill::DESTINATION, destination.as_str().into()),
            (fill::RANGE, range.as_str().into()),
        ],
    )
}
