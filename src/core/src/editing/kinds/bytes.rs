// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A block of bytes in a format of its own, such as a plugin's saved state, written in the set file as base64 text.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;

use crate::data::Data;
use crate::editing::allowed::KindValues;
use crate::editing::control::ControlKind;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::{not_base64, not_text};
use crate::editing::plain::PlainValue;
use crate::editing::setting::Wording;
use crate::editing::value_error::NearestValueError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BytesKind;

impl TakesEveryValue for BytesKind {}

impl ValueKind for BytesKind {
    type Value = Vec<u8>;
    type Default = &'static [u8];

    fn default_value(&self, default: &'static [u8]) -> Vec<u8> {
        default.to_vec()
    }

    fn kind_default(&self) -> Vec<u8> {
        Vec::new()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<Vec<u8>, NearestValueError> {
        let text = data.as_str().ok_or_else(|| not_text(wording, data))?;
        STANDARD.decode(text).map_err(|_| not_base64(wording, data))
    }

    fn written(&self, value: &Vec<u8>) -> Data {
        Data::text(&STANDARD.encode(value))
    }

    fn to_plain(&self, value: &Vec<u8>) -> PlainValue {
        PlainValue::Text(STANDARD.encode(value))
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Vec<u8>> {
        let PlainValue::Text(text) = plain else {
            return None;
        };
        STANDARD.decode(text).ok()
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "State";

    /// A block of bytes is written as base64 and reads back as the same bytes; text that is not base64, or no text,
    /// is refused.
    #[test]
    fn bytes_read_back_as_written_and_anything_else_is_refused() {
        let wording = Wording { name: NAME, text: None };
        let bytes = [0, 1, 2, 254, 255];
        let written = BytesKind.written(&bytes.to_vec());
        assert_eq!(BytesKind.taken(&wording, &written).ok(), Some(bytes.to_vec()));
        let not_base64 = "not base64!";
        assert!(BytesKind.taken(&wording, &Data::text(not_base64)).is_err());
        assert!(BytesKind.taken(&wording, &Data::whole(1)).is_err());
    }
}
