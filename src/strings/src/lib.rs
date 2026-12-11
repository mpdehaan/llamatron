// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every message llamatron shows or raises, in `src/strings/src/text/`, a module for each way a message is used; `template`, which
//! fills a message's blanks by name; and `utils`, the few lookups no other crate owns.

pub mod characters;
pub mod generator_texts;
pub mod shown;
pub mod spoken;
pub mod template;
pub mod text;
pub mod utils;

pub use template::{fill, named, out_of_line, TemplateValue};
pub use text::*;
