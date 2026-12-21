// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The stress rule, which the letter rules lack (`../llamatron_designs/notes/synthesis/SPEECH.md` 2.2, decision 7006): which vowel
//! of a word takes the stress.

use super::constants::words::{FUNCTION_WORDS, UNSTRESSED_PREFIXES};
use super::sounds::SpeechSound;

/// Whether a vowel takes the word's stress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stress {
    Stressed,
    Unstressed,
}

/// The place among a word's sounds of the vowel that takes its stress, None where none does. A word of more than one
/// syllable stresses its first, past an unstressed prefix of its spelling; a word of one syllable is stressed unless
/// it is a function word; the weak vowel AX never is. A word typed in sounds has no spelling, and so no prefix and no
/// function word.
pub(super) fn stressed_vowel(sounds: &[SpeechSound], spelling: Option<&str>) -> Option<usize> {
    let vowels: Vec<usize> = (0..sounds.len()).filter(|&at| sounds[at].is_vowel()).collect();
    let passed_over = match (vowels.len(), spelling) {
        (1, Some(word)) if is_function_word(word) => return None,
        (count, Some(word)) if count > 1 && has_unstressed_prefix(word) => 1,
        _ => 0,
    };
    vowels.into_iter().skip(passed_over).find(|&at| !sounds[at].is_weak())
}

/// Whether a word, spelled in capitals, is one of the words of one syllable that take no stress, however the
/// pronouncing dictionary stresses it.
pub(super) fn is_function_word(word: &str) -> bool {
    FUNCTION_WORDS.contains(&word)
}

/// Whether a spelling begins with a prefix the stress passes over, with more letters after it.
fn has_unstressed_prefix(word: &str) -> bool {
    UNSTRESSED_PREFIXES.iter().any(|prefix| word.len() > prefix.len() && word.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::oscillators::speech::sounds::sounds_of_names;

    const PLACE: usize = 1;

    fn stressed_name(names: &str, spelling: Option<&str>) -> Option<&'static str> {
        let sounds = sounds_of_names(names, PLACE).expect("every name is a sound's");
        stressed_vowel(&sounds, spelling).map(|at| sounds[at].row().name)
    }

    #[test]
    fn a_word_of_several_syllables_stresses_its_first_past_a_prefix() {
        assert_eq!(stressed_name("hEHlOW", Some("HELLO")), Some("EH"));
        assert_eq!(stressed_name("bIHgIHn", Some("BEGIN")), Some("IH"));
        assert_eq!(stressed_name("AXbAWt", Some("ABOUT")), Some("AW"));
    }

    #[test]
    fn a_word_of_one_syllable_is_stressed_unless_it_is_a_function_word() {
        assert_eq!(stressed_name("gOW", Some("GO")), Some("OW"));
        assert_eq!(stressed_name("DHAX", Some("THE")), None);
    }

    #[test]
    fn the_weak_vowel_is_never_stressed() {
        assert_eq!(stressed_name("AX", None), None);
        assert_eq!(stressed_name("AXgEHn", None), Some("EH"));
    }
}
