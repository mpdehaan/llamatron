// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A text as typed, such as a scene's name.

use crate::data::Data;
use crate::editing::allowed::Offered;
use crate::editing::control::Control;
use crate::editing::kind::Kind;
use crate::editing::kinds::not_text;
use crate::editing::plain::{AsPlain, Plain};
use crate::editing::refusal::Refused;
use crate::editing::setting_declaration::Wording;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text;

impl Kind for Text {
    type Value = String;
    type Start = &'static str;

    fn started(&self, start: &'static str) -> String {
        start.to_string()
    }

    fn unset(&self) -> String {
        String::new()
    }

    fn taken(&self, wording: &Wording, data: &Data) -> Result<String, Refused> {
        data.as_str().map(str::to_string).ok_or_else(|| not_text(wording, data))
    }

    fn written(&self, value: &String) -> Data {
        Data::text(value)
    }

    fn to_plain(&self, value: &String) -> Plain {
        value.to_plain()
    }

    fn value_of(&self, plain: &Plain) -> Option<String> {
        String::from_plain(plain)
    }

    fn offered(&self) -> Offered {
        Offered::Text
    }

    fn control(&self) -> Control {
        Control::Typed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "Name";

    #[test]
    fn text_is_taken_and_anything_else_refused() {
        let wording = Wording { name: NAME, text: None };
        assert_eq!(Text.taken(&wording, &Data::text(NAME)).ok(), Some(NAME.to_string()));
        assert!(Text.taken(&wording, &Data::whole(1)).is_err());
    }
}
