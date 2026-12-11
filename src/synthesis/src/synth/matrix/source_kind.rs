// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a Mod Matrix route reads, as its Source and its Via hold it: one of the matrix's sources, each shown by its name,
//! or a MIDI CC by its number, such as `cc74`, which no list holds.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::RefusalWithNearest;
use llamatron_core::editing::setting_declaration::Wording;

use super::control_named;
use super::text::MSG_MATRIX_SOURCE_NAMES;

/// The matrix's own sources, each shown by its name, none first.
const LISTED: WordListKind = WordListKind::named(MSG_MATRIX_SOURCE_NAMES);

/// One of the matrix's sources, or a MIDI CC by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteSourceKind;

impl ValueKind for RouteSourceKind {
    type Value = String;
    type Default = &'static str;

    fn default_value(&self, default: &'static str) -> String {
        default.to_string()
    }

    fn kind_default(&self) -> String {
        LISTED.kind_default().to_string()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<String, RefusalWithNearest> {
        match data.as_str().filter(|name| control_named(name).is_some()) {
            Some(control) => Ok(control.to_string()),
            None => LISTED.taken(wording, data).map(str::to_string),
        }
    }

    fn written(&self, value: &String) -> Data {
        Data::text(value)
    }

    fn to_plain(&self, value: &String) -> PlainValue {
        PlainValue::Text(value.clone())
    }

    /// Any text, which the setting then takes or refuses as it takes data.
    fn value_of(&self, plain: &PlainValue) -> Option<String> {
        match plain {
            PlainValue::Text(name) => Some(name.clone()),
            _ => None,
        }
    }

    fn offered(&self) -> KindValues {
        LISTED.offered()
    }

    fn control(&self) -> ControlKind {
        ControlKind::Chosen
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::described::HasSettings;
    use llamatron_core::editing::edited::SavedObject;

    use super::super::settings::MatrixRoute;
    use super::super::SOURCE;
    use crate::constants::spec;
    use crate::synth::testing::part_of;

    #[test]
    fn a_route_reads_a_midi_cc_by_its_number_and_refuses_a_source_the_matrix_does_not_read() {
        let mut route = MatrixRoute::from_data(&part_of(spec::MATRIX, &[]));
        let (no_such_source, a_cc, past_every_cc) = ("lfo9", "cc74", "cc128");
        assert!(route.set(&SOURCE, Some(no_such_source.to_string())).is_err());
        assert!(route.set(&SOURCE, Some(past_every_cc.to_string())).is_err());
        assert!(route.set(&SOURCE, Some(a_cc.to_string())).is_ok());
        assert_eq!(route.get(&SOURCE), a_cc);
        let read =
            MatrixRoute::from_data(&part_of(spec::MATRIX, &[(spec::SOURCE, Data::text(a_cc))]));
        assert_eq!(read.get(&SOURCE), a_cc);
    }
}
