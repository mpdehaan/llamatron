// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object of its own as a setting's value, such as a song's master mixer or one of an instrument's keyswitches:
//! a mapping of its settings, read as the object reads them.

use std::marker::PhantomData;

use llamatron_strings::errors;

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::edited::SavedObject;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::kind_error;
use crate::editing::plain::PlainValue;
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

pub struct ObjectKind<O> {
    object: PhantomData<fn() -> O>,
}

impl<O> ObjectKind<O> {
    pub const fn new() -> ObjectKind<O> {
        ObjectKind { object: PhantomData }
    }
}

impl<O> Default for ObjectKind<O> {
    fn default() -> ObjectKind<O> {
        ObjectKind::new()
    }
}

impl<O> Clone for ObjectKind<O> {
    fn clone(&self) -> ObjectKind<O> {
        *self
    }
}

impl<O> Copy for ObjectKind<O> {}

/// An object read is always whole, each setting it holds taken or left out.
impl<O: SavedObject + PartialEq> TakesEveryValue for ObjectKind<O> {}

impl<O: SavedObject + PartialEq> ValueKind for ObjectKind<O> {
    type Value = O;
    type Default = ();

    fn default_value(&self, _default: ()) -> O {
        self.kind_default()
    }

    fn kind_default(&self) -> O {
        O::from_data(&Data::Null)
    }

    /// A mapping read as the object; anything else refused.
    fn taken(&self, wording: &Wording, data: &Data) -> Result<O, NearestValueError> {
        match data {
            Data::Map(_) => Ok(O::from_data(data)),
            _ => Err(kind_error(wording, errors::ERR_NOT_SETTINGS, data, &[])),
        }
    }

    fn written(&self, value: &O) -> Data {
        value.to_data()
    }

    fn to_plain(&self, _value: &O) -> PlainValue {
        PlainValue::Nothing
    }

    fn value_of(&self, _plain: &PlainValue) -> Option<O> {
        None
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }
}
