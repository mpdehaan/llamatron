// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Filter tab.

use super::{spec, synths, Ids, InstrumentEditor, Sound, Tab, TabColumn};

impl InstrumentEditor {
    pub(super) fn filter_tab(sound: &Sound, ids: &mut Ids) -> Tab {
        let top = vec![Self::type_field(sound, spec::FILTER, ids)];
        let mut tab = Tab::new(
            synths::MSG_FILTER_TAB,
            vec![TabColumn::new(
                None,
                Self::setting_fields(sound, spec::FILTER, ids),
            )],
        );
        tab.top = top;
        tab
    }
}
