// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Settings tab.

use llamatron_model::objects::instrument::{Instrument, ACCENT, DEFAULT_VELOCITY, VELOCITY};
use llamatron_strings::synths;

use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

impl InstrumentEditor {
    /// The Settings tab: the Engine above two columns, the settings every instrument has and beside them what the
    /// Engine adds. An instrument used from another track has only its Engine and its Track.
    pub(super) fn settings_tab(
        &self,
        app: &App,
        instrument: &Instrument,
        engine: EngineFields,
    ) -> FieldTab {
        let mut columns = Vec::new();
        if instrument.other_track().is_none() {
            let settings = [DEFAULT_VELOCITY.id(), ACCENT.id(), VELOCITY.id()];
            let fields = settings.map(|setting| self.declared_field(app, setting));
            columns.push(TabColumn::new(None, fields.to_vec()));
        }
        columns.push(engine.column);
        let mut tab = FieldTab::new(synths::MSG_INSTRUMENT_SETTINGS_TAB, columns);
        tab.top = vec![engine.field];
        tab
    }
}

/// The Engine field and the column of what the Engine adds, which the Settings tab holds.
pub(super) struct EngineFields {
    pub(super) field: Field,
    pub(super) column: TabColumn,
}
