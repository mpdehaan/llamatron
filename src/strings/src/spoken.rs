// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A name the program keeps, such as `harmonic_minor`, as a person reads it: its words apart, and as a title.

use llamatron_names::characters;

use crate::texts::marks::MSG_NAME_WORDS_GAP;

/// A name's words with a space between each, in place of the underscores that join them: `harmonic minor`.
pub fn as_words(name: &str) -> String {
    name.replace(characters::WORD_JOINER, MSG_NAME_WORDS_GAP)
}

/// A text's words, split at its spaces, each with a capital first letter and the rest small: `Harmonic Minor`.
pub fn as_title(text: &str) -> String {
    let words: Vec<String> = text.split(characters::SPACE).map(capitalized).collect();
    words.join(MSG_NAME_WORDS_GAP)
}

/// A text with a capital first letter and the rest small: `Harmonic minor`.
pub fn capitalized(word: &str) -> String {
    let mut characters = word.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };
    first.to_uppercase().collect::<String>() + &characters.as_str().to_lowercase()
}
