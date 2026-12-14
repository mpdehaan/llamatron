// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix tab: a lane for each route, its cells drawn from the route's rows, a row under it holding the number
//! of the MIDI CC its Source or Via reads, and a line saying what the cursor's lane does.

mod table;

use llamatron_core::editing::setting::SettingId;
use llamatron_session::document::matrix_columns::{matrix_columns, matrix_lanes};
use llamatron_session::document::sound_addresses::{SoundItemRef, SoundOwner};
use llamatron_session::document::sound_resets::ResetTarget;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec::MATRIX;
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;

use self::table::{matrix_caption, matrix_widths};
use crate::fields::controls::table_row::TableRowControl;
use crate::fields::field::Field;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::settings_target::SettingsTarget as _;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::pages::set::instrument::wiring::Wiring;
use crate::pages::set::instrument::InstrumentEditor;
use crate::prelude::*;

/// A lane's route as its cells edit it, on the page drawing it.
type RouteCells<'a> = TargetContext<'a, SoundItemRef<MatrixRoute>>;

impl InstrumentEditor {
    pub(super) fn matrix_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let document = &app.session.document;
        let widths = matrix_widths(document.setlist());
        let owner = SoundOwner::Instrument(self.name.clone());
        let mut rows = Vec::new();
        for lane in matrix_lanes(document, &owner, sound) {
            let route = SoundItemRef::<MatrixRoute>::new(owner.clone(), lane.number, sound);
            let cells = TargetContext { app, target: &route };
            let slot = Some(ResetTarget::Slot(MATRIX, lane.number));
            let cell = |setting: SettingId| wiring.with_reset(slot, setting_field(setting, &cells));
            for (place, settings) in lane.rows.iter().enumerate() {
                let is_lane_row = place == 0;
                let shown = row_cells(settings, &cells, cell);
                let caption = (is_lane_row && lane.number == 1).then(matrix_caption);
                let label = if is_lane_row { lane.label.clone() } else { String::new() };
                let control = TableRowControl {
                    cells: shown,
                    widths: widths.clone(),
                    caption,
                    remark: Some(lane.remark.clone()),
                };
                rows.push(wiring.with_reset(slot, Field::row_of_cells(&label, control)));
            }
        }
        FieldTab::new(synths::MSG_MATRIX_TAB, vec![TabColumn::new(None, rows)])
    }
}

/// A row's cells: a field under each column the row has a setting in, a blank one under a column before the row's last
/// setting, as under a Source where only the Via reads a CC.
fn row_cells(
    settings: &[Option<SettingId>],
    cells: &RouteCells<'_>,
    cell: impl Fn(SettingId) -> Field,
) -> Vec<Field> {
    let last = settings.iter().rposition(Option::is_some).map_or(0, |at| at + 1);
    let blank = |column: usize| {
        let setting = matrix_columns().get(column).map(|each| each.setting.again());
        let facts = setting.and_then(|id| cells.target.row_facts(&cells.app.session.document, id));
        let labels = facts.and_then(|facts| cells.target.field_labels(&facts));
        Field::fixed(&labels.map(|labels| labels.full).unwrap_or_default(), "")
    };
    settings[..last]
        .iter()
        .enumerate()
        .map(|(column, setting)| setting.map_or_else(|| blank(column), &cell))
        .collect()
}
