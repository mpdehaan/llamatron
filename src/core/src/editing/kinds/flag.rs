// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A switch, on or off.

use crate::data::Data;
use crate::editing::allowed::Offered;
use crate::editing::control::Control;
use crate::editing::kind::Kind;
use crate::editing::kinds::not_a_flag;
use crate::editing::plain::{AsPlain, Plain};
use crate::editing::refusal::Refused;
use crate::editing::setting_declaration::Wording;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flag;

impl Kind for Flag {
    type Value = bool;
    type Start = bool;

    fn started(&self, start: bool) -> bool {
        start
    }

    fn unset(&self) -> bool {
        false
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<bool, Refused> {
        data.as_bool().ok_or_else(|| not_a_flag(wording, data))
    }

    fn written(&self, value: &bool) -> Data {
        Data::Bool(*value)
    }

    fn to_plain(&self, value: &bool) -> Plain {
        value.to_plain()
    }

    fn value_of(&self, plain: &Plain) -> Option<bool> {
        bool::from_plain(plain)
    }

    fn offered(&self) -> Offered {
        Offered::YesOrNo
    }

    fn control(&self) -> Control {
        Control::Toggle
    }
}
