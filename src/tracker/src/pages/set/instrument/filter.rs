// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Filter tab.

use super::{spec, synths, InstrumentEditor, Sound, Tab, TabColumn, Wiring};

impl InstrumentEditor {
    pub(super) fn filter_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let top = vec![Self::type_field(sound, spec::FILTER, wiring)];
        let mut tab = Tab::new(
            synths::MSG_FILTER_TAB,
            vec![TabColumn::new(
                None,
                Self::setting_fields(sound, spec::FILTER, wiring),
            )],
        );
        tab.top = top;
        tab
    }
}
