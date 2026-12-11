// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's keyswitch map: a keyswitch for each of its slots, written as a list of a slot each, an empty slot
//! written as nothing. The Keyswitch Map dialog edits it whole, so it has no plain value.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::RefusalWithNearest;
use llamatron_core::editing::setting_declaration::Wording;

use super::refused_by;
use crate::objects::named_keyswitch::NamedKeyswitch;
use crate::schema::tables::settings::Check;
use crate::schema::validation::checked;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyswitchSlotsKind;

impl ValueKind for KeyswitchSlotsKind {
    type Value = Vec<NamedKeyswitch>;
    type Default = ();

    fn default_value(&self, _default: ()) -> Vec<NamedKeyswitch> {
        Vec::new()
    }

    fn kind_default(&self) -> Vec<NamedKeyswitch> {
        Vec::new()
    }

    /// A list of a slot each, every slot a keyswitch read leniently, any other slot empty; a list of another length
    /// refused in the check's words.
    fn taken(
        &self,
        _wording: &Wording,
        data: &Data,
    ) -> Result<Vec<NamedKeyswitch>, RefusalWithNearest> {
        checked(Check::Keyswitches, &[], data, None).map_err(refused_by)?;
        let slots = data.as_list().unwrap_or_default();
        Ok(slots.iter().map(NamedKeyswitch::from_data).collect())
    }

    fn written(&self, value: &Vec<NamedKeyswitch>) -> Data {
        Data::List(value.iter().map(NamedKeyswitch::slot_data).collect())
    }

    fn to_plain(&self, _value: &Vec<NamedKeyswitch>) -> PlainValue {
        PlainValue::Nothing
    }

    fn value_of(&self, _plain: &PlainValue) -> Option<Vec<NamedKeyswitch>> {
        None
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }
}
