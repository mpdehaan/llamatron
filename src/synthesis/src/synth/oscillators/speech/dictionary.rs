// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pronouncing dictionary at work: a typed word's sounds and stresses as the dictionary lists them, read once when
//! the program starts (3553 A).
//!
//! Source: the CMU Pronouncing Dictionary (Carnegie Mellon University, BSD-2-Clause, its notice in
//! `cmudict_license.txt` beside it), `cmudict.dict` as its project published it, unchanged.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::constants::words::{DICTIONARY_SOUNDS, DICTIONARY_WEAK_VOWEL};
use super::sounds::SpeechSound;

/// The dictionary: a word a line in small letters, then its sounds, each vowel followed by its stress; a word's
/// further pronunciations follow it, each named with its number in parentheses; a remark follows a `#`.
const ENTRIES: &str = include_str!("cmudict.dict");
const REMARK: char = '#';
const VARIANT: char = '(';
const BETWEEN: char = ' ';
/// The stress marks after a vowel: the word's main stress, and none (a secondary stress is `2`).
const MAIN_STRESS: char = '1';
const NO_STRESS: char = '0';

/// Each word the dictionary lists, in small letters, with its first pronunciation's sounds as the dictionary writes
/// them.
static DICTIONARY: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(read_entries);

/// A word's sounds as the dictionary lists them, and the places among them of the vowels taking its main stress.
pub(super) struct Pronunciation {
    pub(super) sounds: Vec<SpeechSound>,
    pub(super) stressed: Vec<usize>,
}

/// Reads the pronouncing dictionary, as the program does when it starts, so that no line of words waits on it.
pub fn read_pronouncing_dictionary() {
    LazyLock::force(&DICTIONARY);
}

/// The first pronunciation the dictionary lists for a word, its letters in either case; None where it lists none.
pub(super) fn pronunciation(word: &str) -> Option<Pronunciation> {
    let symbols = DICTIONARY.get(word.to_ascii_lowercase().as_str())?;
    let mut sounds = Vec::new();
    let mut stressed = Vec::new();
    for symbol in symbols.split_whitespace() {
        if symbol.ends_with(MAIN_STRESS) {
            stressed.push(sounds.len());
        }
        sounds.push(sound_of(symbol)?);
    }
    Some(Pronunciation { sounds, stressed })
}

/// The sound a dictionary's symbol writes, its stress mark read off; None for a symbol no sound has.
fn sound_of(symbol: &str) -> Option<SpeechSound> {
    let written = symbol.trim_end_matches(|character: char| character.is_ascii_digit());
    let (weak_written, weak_name) = DICTIONARY_WEAK_VOWEL;
    let name = if written == weak_written && symbol.ends_with(NO_STRESS) {
        weak_name
    } else {
        DICTIONARY_SOUNDS.iter().find(|(listed, _)| *listed == written)?.1
    };
    SpeechSound::from_name(name)
}

/// Every word's first pronunciation; a word's further ones and every remark are left out.
fn read_entries() -> HashMap<&'static str, &'static str> {
    let entry = |line: &'static str| {
        let (word, symbols) = line.split(REMARK).next()?.split_once(BETWEEN)?;
        (!word.contains(VARIANT)).then_some((word, symbols.trim()))
    };
    ENTRIES.lines().filter_map(entry).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(pronounced: &Pronunciation) -> String {
        pronounced.sounds.iter().map(|sound| sound.row().name).collect()
    }

    #[test]
    fn every_word_of_the_dictionary_is_said_in_speech_sounds() {
        let unsaid: Vec<&&str> =
            DICTIONARY.keys().filter(|word| pronunciation(word).is_none()).collect();
        assert!(unsaid.is_empty(), "{unsaid:?}");
    }

    #[test]
    fn a_word_is_its_first_pronunciation_its_unstressed_ah_the_weak_vowel() {
        let read = pronunciation("Together").expect("the dictionary lists it");
        assert_eq!(names(&read), "tAXgEHDHER");
        let stressed_eh = 3;
        assert_eq!(read.stressed, [stressed_eh]);
        let the = "the";
        let first_of_three = pronunciation(the).expect("the dictionary lists it");
        assert_eq!(names(&first_of_three), "DHAX", "not its second, DH AH1");
    }

    #[test]
    fn a_word_the_dictionary_does_not_list_has_no_pronunciation() {
        let made_up = "zorblatt";
        assert!(pronunciation(made_up).is_none());
    }
}
