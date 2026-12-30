// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every message llamatron shows or raises, in `src/strings/src/text/`, a module for each way a message is used; `template`, which
//! fills a message's blanks by name; `value_text`, a value's text as its number and its unit; `file_text`, a file's facts
//! as text; and `utils`, the few lookups no other crate owns.

pub mod characters;
pub mod file_text;
pub mod shown;
pub mod spoken;
pub mod template;
pub mod text;
pub mod utils;
pub mod value_text;

pub use template::{fill, named, out_of_line, TemplateValue};
pub use text::*;
pub use value_text::ValueText;
