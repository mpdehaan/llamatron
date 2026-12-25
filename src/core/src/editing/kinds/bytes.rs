// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A block of bytes in a format of its own, such as a plugin's saved state, stored as one block every copy of the set
//! shares (3957 A) and written in the set file as base64 text.

use std::sync::Arc;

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
    type Value = Arc<[u8]>;
    type Default = &'static [u8];

    fn default_value(&self, default: &'static [u8]) -> Arc<[u8]> {
        Arc::from(default)
    }

    fn kind_default(&self) -> Arc<[u8]> {
        Arc::from([])
    }

    /// The block itself, shared, where the data is one; else read from base64 text, as a file gives it.
    fn taken(&self, wording: &Wording, data: &Data) -> Result<Arc<[u8]>, NearestValueError> {
        if let Data::Bytes(bytes) = data {
            return Ok(Arc::clone(bytes));
        }
        let text = data.as_str().ok_or_else(|| not_text(wording, data))?;
        STANDARD.decode(text).map(Arc::from).map_err(|_| not_base64(wording, data))
    }

    fn written(&self, value: &Arc<[u8]>) -> Data {
        Data::Bytes(Arc::clone(value))
    }

    fn to_plain(&self, value: &Arc<[u8]>) -> PlainValue {
        PlainValue::Text(STANDARD.encode(value))
    }

    fn value_of(&self, plain: &PlainValue) -> Option<Arc<[u8]>> {
        let PlainValue::Text(text) = plain else {
            return None;
        };
        STANDARD.decode(text).ok().map(Arc::from)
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

    /// A block of bytes is stored shared, read back as the very block, and read from base64 text as a file gives it;
    /// text that is not base64, or no text, is refused.
    #[test]
    fn bytes_read_back_as_written_and_anything_else_is_refused() {
        let wording = Wording { name: NAME, text: None };
        let block = [0, 1, 2, 254, 255];
        let bytes: Arc<[u8]> = Arc::from(block);
        let written = BytesKind.written(&bytes);
        let taken = BytesKind.taken(&wording, &written).ok();
        assert!(taken.is_some_and(|taken| Arc::ptr_eq(&taken, &bytes)), "one block, shared");
        let as_text = Data::text(&Data::bytes_text(&bytes));
        assert_eq!(BytesKind.taken(&wording, &as_text).ok(), Some(bytes));
        let not_base64 = "not base64!";
        assert!(BytesKind.taken(&wording, &Data::text(not_base64)).is_err());
        assert!(BytesKind.taken(&wording, &Data::whole(1)).is_err());
    }
}
