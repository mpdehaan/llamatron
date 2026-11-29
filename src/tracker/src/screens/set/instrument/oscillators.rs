// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Oscillators tab: the oscillators' type and Voices, a column for each item of a type laid out as a list, any
//! type's own columns, and a column of the rest.

use super::*;

impl InstrumentEditor {
    pub(super) fn oscillators_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let mut top = vec![Self::type_field(sound, spec::OSCILLATORS, ids)];
        top.extend(Self::voices_field(sound, ids));
        // A type laid out as a list, such as Basic's oscillators, stands each item in a column of its own.
        let mut columns = Self::list_columns(sound, spec::OSCILLATORS, ids);
        // A type laid out in columns, such as Asheville's oscillators and its panel, stands them in the one row the
        // box scrolls along.
        if let Some(laid_out) = Self::described_columns(sound, spec::OSCILLATORS, ids) {
            columns.extend(laid_out);
            let mut tab = Tab::new(synths::MSG_OSCILLATORS_TAB, columns);
            tab.top = top;
            tab.not_ready = not_ready;
            return tab;
        }
        let own = Self::setting_fields(sound, spec::OSCILLATORS, ids);
        // A type of no settings of its own, such as Basic, whose one oscillator has its column, shows no empty column.
        if !own.is_empty() {
            columns.push(TabColumn::new(
                Some(&named_in(labels::MSG_PART_HEADINGS, spec::OSCILLATORS)),
                own,
            ));
        }
        let mut tab = Tab::new(synths::MSG_OSCILLATORS_TAB, columns);
        tab.top = top;
        tab.not_ready = not_ready;
        tab
    }
}
