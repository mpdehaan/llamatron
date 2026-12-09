// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every text llamatron shows or raises, in `texts/`, a module for each way a text is used, and `fill`, which fills a
//! text's blanks by name.

pub mod characters;
pub mod generator_texts;
pub mod shown;
pub mod spoken;
pub mod template;
pub mod texts;
pub mod utils;

pub use template::{fill, named, out_of_line, Value};
pub use texts::*;
