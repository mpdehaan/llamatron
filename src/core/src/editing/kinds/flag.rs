// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A switch, on or off.

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::not_a_flag;
use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlagKind;

impl TakesEveryValue for FlagKind {}

impl ValueKind for FlagKind {
    type Value = bool;
    type Default = bool;

    fn default_value(&self, default: bool) -> bool {
        default
    }

    fn kind_default(&self) -> bool {
        false
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<bool, NearestValueError> {
        data.as_bool().ok_or_else(|| not_a_flag(wording, data))
    }

    fn written(&self, value: &bool) -> Data {
        Data::Bool(*value)
    }

    fn to_plain(&self, value: &bool) -> PlainValue {
        value.to_plain()
    }

    fn value_of(&self, plain: &PlainValue) -> Option<bool> {
        bool::from_plain(plain)
    }

    fn offered(&self) -> KindValues {
        KindValues::YesOrNo
    }

    fn control(&self) -> ControlKind {
        ControlKind::Toggle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_typed_into_a_switch_is_refused() {
        let word = "on";
        assert!(FlagKind.typed(word).is_err());
    }
}
