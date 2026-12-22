// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A name of the set made part of a file's name.

use llamatron_model::constants::characters;

use crate::constants::name_templates::ANY_PART;

/// The marks a file's name cannot hold beside spaces and control characters: those that part a path's folders, and the
/// one that stands for any part in the files a kind of export is shown by.
const UNSAFE_MARKS: [char; 3] = ['/', '\\', ANY_PART];

/// A name with an underscore in place of each character a file's name cannot safely hold.
pub(crate) fn safe_file_name(name: &str) -> String {
    name.replace(is_unsafe, &characters::WORD_JOINER.to_string())
}

/// Whether a character cannot safely stand in a file's name.
fn is_unsafe(character: char) -> bool {
    character.is_whitespace() || character.is_control() || UNSAFE_MARKS.contains(&character)
}
