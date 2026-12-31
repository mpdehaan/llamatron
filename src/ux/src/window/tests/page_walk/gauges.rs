// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The gauges of the tab shown as `[` and `]` step them: from each value, `]` and then `[` gives that value again, and
//! so do `[` and then `]`.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_document::Document;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_session::editing::GaugeField;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::gesture::GestureOwner;
use llamatron_session::set_session::SetSession;

use crate::testing::UiDescriptionReader;
use crate::window::UiWindow;

/// A step of each key, and then of the other.
const THERE_AND_BACK: [(&str, i64, i64); 2] = [("] and then [", 1, -1), ("[ and then ]", -1, 1)];

/// What is wrong with each gauge of the tab shown that no tab met before shows, tried on a copy of the set, so that the
/// one walked is not edited.
pub(super) fn faults(reader: &UiDescriptionReader, met: &mut BTreeSet<String>) -> Vec<String> {
    let mut gauges = UiTriedGauge::on_tab(reader.window());
    gauges.retain(|gauge| met.insert(gauge.kind()));
    if gauges.is_empty() {
        return Vec::new();
    }
    let mut session = copied_session(reader.window());
    gauges.iter().flat_map(|gauge| gauge.faults(&mut session)).collect()
}

/// Another session on the same set, the same page on top.
fn copied_session(window: &UiWindow) -> SetSession {
    let walked = &window.session;
    let mut document = Document::new(walked.document.setlist().clone(), None);
    document.select_song(walked.document.current_song_name());
    let mut session = SetSession::new(document);
    *session.navigation.trail_mut().top_mut() = walked.navigation.trail().top().clone();
    session
}

/// A gauge of the page, its row as the page opened, and whose its steps are.
struct UiTriedGauge {
    rows: SharedRows,
    setting: SettingId,
    row: ResolvedRow,
    owner: GestureOwner,
}

impl UiTriedGauge {
    /// The gauges of the tab a window shows.
    fn on_tab(window: &UiWindow) -> Vec<UiTriedGauge> {
        let Some(page) = window.live_page() else { return Vec::new() };
        let subjects = page.fields().filter_map(|field| field.subject.as_ref());
        let of_settings = subjects.filter(|subject| matches!(subject.id, FieldId::Setting { .. }));
        let tried = of_settings.filter_map(|subject| {
            let row = window.field_row(subject)?;
            let (rows, setting) = subject.row()?;
            let owner = window.steps_owner(Focus::Field(subject.id.clone()));
            Some(UiTriedGauge { rows: rows.clone(), setting, row, owner })
        });
        tried.filter(|gauge| gauge.row.gauge().is_some() && gauge.row.locked.is_none()).collect()
    }

    /// What tells it from a gauge of another setting, or of the same one with other steps or another range.
    fn kind(&self) -> String {
        format!("{:?} {:?} {:?}", self.setting, self.row.gauge(), self.row.range)
    }

    /// What is wrong with it stepped from each of the values it is tried at. It gets its own value back at the end, since
    /// the range of another gauge can depend on it.
    fn faults(&self, session: &mut SetSession) -> Vec<String> {
        let mut faults = Vec::new();
        for value in self.tried_values() {
            faults.extend(THERE_AND_BACK.iter().filter_map(|(keys, there, back)| {
                self.store(session, value.clone());
                let change = self.change_there_and_back(session, *there, *back)?;
                Some(format!("{keys} on {:?}: {change}", self.setting))
            }));
        }
        self.store(session, self.row.own.clone().into_data());
        faults
    }

    /// The value a step and one back leave in place of the one it had; none where they leave that one, and none where
    /// the step is one out from an end of the gauge, which changes nothing, so that the next is not one back.
    fn change_there_and_back(
        &self,
        session: &mut SetSession,
        there: i64,
        back: i64,
    ) -> Option<String> {
        let first = self.own_value(session);
        self.step(session, there);
        if self.own_value(session) == first {
            return None;
        }
        self.step(session, back);
        let last = self.own_value(session);
        (last != first).then(|| format!("{last:?}, not {first:?}"))
    }

    /// The values it is tried at: its own; its lowest and its highest and the numbers beside them, which are between two
    /// of its steps where those are longer than one, or its first and last choices; and where its steps get longer.
    fn tried_values(&self) -> Vec<Option<Data>> {
        let mut values = vec![self.row.own.clone().into_data()];
        if let Some(choices) = &self.row.choices {
            let ends = [choices.first(), choices.last()].into_iter().flatten();
            values.extend(ends.map(|choice| choice.value.clone().into_data()));
            return values;
        }
        let Some((lowest, highest)) = self.row.range else { return values };
        let bounds = self.row.gauge().map_or(&[][..], |gauge| gauge.strides.bounds);
        let mut numbers = vec![lowest, lowest + 1, highest - 1, highest];
        numbers.extend(bounds.iter().flat_map(|(bound, _)| [*bound, bound + 1]));
        numbers.retain(|number| (lowest..=highest).contains(number));
        values.extend(numbers.into_iter().map(|number| Some(Data::whole(number))));
        values
    }

    /// Store a value in its setting, as an edit of its own.
    fn store(&self, session: &mut SetSession, value: Option<Data>) {
        let stored = session.edit(|scope, _| self.rows.write(scope, self.setting, value));
        stored.expect("the gauge takes the value");
    }

    /// Step it as a key does.
    fn step(&self, session: &mut SetSession, direction: i64) {
        let gauge = GaugeField { rows: &self.rows, setting: self.setting };
        session.step_gauge(self.owner.clone(), &gauge, direction);
    }

    /// The value of its own that its setting has.
    fn own_value(&self, session: &SetSession) -> PlainValue {
        let row = self.rows.row(session.document.scope(), self.setting);
        row.expect("the gauge has a row").own
    }
}
