// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A text as typed, such as a scene's name.

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::not_text;
use crate::editing::plain::{AsPlain, PlainValue};
use crate::editing::setting::Wording;
use crate::editing::value_error::{NearestValueError, ValueError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypedTextKind;

impl TakesEveryValue for TypedTextKind {}

impl ValueKind for TypedTextKind {
    type Value = String;
    type Default = &'static str;

    fn default_value(&self, default: &'static str) -> String {
        default.to_string()
    }

    fn kind_default(&self) -> String {
        String::new()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<String, NearestValueError> {
        data.as_str().map(str::to_string).ok_or_else(|| not_text(wording, data))
    }

    fn written(&self, value: &String) -> Data {
        Data::text(value)
    }

    fn to_plain(&self, value: &String) -> PlainValue {
        value.to_plain()
    }

    fn value_of(&self, plain: &PlainValue) -> Option<String> {
        String::from_plain(plain)
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }

    fn typed(&self, text: &str) -> Result<String, ValueError> {
        String::typed(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "Name";

    #[test]
    fn text_is_taken_and_anything_else_refused() {
        let wording = Wording { name: NAME, text: None };
        assert_eq!(TypedTextKind.taken(&wording, &Data::text(NAME)).ok(), Some(NAME.to_string()));
        assert!(TypedTextKind.taken(&wording, &Data::whole(1)).is_err());
    }
}
