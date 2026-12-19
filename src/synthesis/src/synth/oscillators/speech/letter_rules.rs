// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The NRL letter-to-sound rules at work: a word's spelling becomes the names of its speech sounds, the first rule
//! whose letters and both contexts match at each place writing its sounds.
//!
//! Source: NRL Report 7948 (Elovitz, Johnson, McHugh and Shore, 1976; public domain) as John A. Wasser's PHONEME.C
//! matches its rules (1985, public domain). Wasser's left context never reads its first symbol, so that " :" there
//! matched any letters before; here every symbol of a context is read, as the report means.

use super::constants::letter_rules::LETTER_RULES;

/// The letters that are vowels to the rules (Y is not).
const VOWELS: &[u8] = b"AEIOU";
/// The voiced consonants a `.` matches.
const VOICED_CONSONANTS: &[u8] = b"BDVGJLMNRWZ";
/// The front vowels a `+` matches.
const FRONT_VOWELS: &[u8] = b"EIY";
/// What stands at each edge of a word as the rules read it.
const EDGE: u8 = b' ';
/// A word has an edge on either side.
const EDGES: usize = 2;
const ONE_OR_MORE_VOWELS: u8 = b'#';
const ANY_CONSONANTS: u8 = b':';
const ONE_CONSONANT: u8 = b'^';
const VOICED_CONSONANT: u8 = b'.';
const FRONT_VOWEL: u8 = b'+';
const SUFFIX: u8 = b'%';
/// The endings a `%` matches, the longest of each start first, as Wasser's reading tries them.
const SUFFIXES: [&[u8]; 6] = [b"ELY", b"ER", b"ES", b"ED", b"E", b"ING"];

/// One rule: the letters it matches, the contexts on either side, and the names of the sounds it writes.
pub(crate) struct LetterRule {
    left: &'static str,
    letters: &'static str,
    right: &'static str,
    sounds: &'static str,
}

impl LetterRule {
    pub(crate) const fn new(
        left: &'static str,
        letters: &'static str,
        right: &'static str,
        sounds: &'static str,
    ) -> LetterRule {
        LetterRule { left, letters, right, sounds }
    }

    /// Where the rule's letters end, when they and both contexts match at a place of a word.
    fn matched_end(&self, word: &[u8], at: usize) -> Option<usize> {
        let end = at + self.letters.len();
        let matches = word.get(at..end) == Some(self.letters.as_bytes())
            && is_left_match(self.left.as_bytes(), &word[..at])
            && is_right_match(self.right.as_bytes(), &word[end..]);
        matches.then_some(end)
    }
}

/// The names of a word's sounds, its letters upper case with apostrophes among them, each run of names as a rule
/// writes it.
pub(crate) fn sound_names_of(word: &str) -> Vec<&'static str> {
    let mut padded = Vec::with_capacity(word.len() + EDGES);
    padded.push(EDGE);
    padded.extend(word.bytes());
    padded.push(EDGE);
    let mut names = Vec::new();
    let mut at = 1;
    while at < padded.len() - 1 {
        match LETTER_RULES.iter().find_map(|rule| Some((rule, rule.matched_end(&padded, at)?))) {
            Some((rule, end)) => {
                names.push(rule.sounds);
                at = end;
            }
            None => at += 1,
        }
    }
    names
}

fn is_vowel(letter: u8) -> bool {
    VOWELS.contains(&letter)
}

fn is_consonant(letter: u8) -> bool {
    letter.is_ascii_uppercase() && !is_vowel(letter)
}

/// Whether a left context matches the letters before a place, read from its last symbol leftward.
fn is_left_match(context: &[u8], before: &[u8]) -> bool {
    let mut left = before.iter().rev().copied().peekable();
    for &symbol in context.iter().rev() {
        let taken = match symbol {
            ONE_OR_MORE_VOWELS => left
                .next_if(|&letter| is_vowel(letter))
                .map(|_| while left.next_if(|&letter| is_vowel(letter)).is_some() {}),
            ANY_CONSONANTS => {
                while left.next_if(|&letter| is_consonant(letter)).is_some() {}
                Some(())
            }
            _ => left.next_if(|&letter| is_one_match(symbol, letter)).map(|_| ()),
        };
        if taken.is_none() {
            return false;
        }
    }
    true
}

/// Whether a right context matches the letters after a place, read from its first symbol rightward.
fn is_right_match(context: &[u8], after: &[u8]) -> bool {
    let mut at = 0;
    for &symbol in context {
        let taken = match symbol {
            ONE_OR_MORE_VOWELS => {
                let vowels = after[at..].iter().take_while(|&&letter| is_vowel(letter)).count();
                (vowels > 0).then_some(vowels)
            }
            ANY_CONSONANTS => {
                Some(after[at..].iter().take_while(|&&letter| is_consonant(letter)).count())
            }
            SUFFIX => suffix_length(&after[at..]),
            _ => after.get(at).filter(|&&letter| is_one_match(symbol, letter)).map(|_| 1),
        };
        match taken {
            Some(length) => at += length,
            None => return false,
        }
    }
    true
}

/// Whether a symbol that stands for one letter matches it: a literal letter, an apostrophe or the edge, `^`, `.` or
/// `+`.
fn is_one_match(symbol: u8, letter: u8) -> bool {
    match symbol {
        ONE_CONSONANT => is_consonant(letter),
        VOICED_CONSONANT => VOICED_CONSONANTS.contains(&letter),
        FRONT_VOWEL => FRONT_VOWELS.contains(&letter),
        _ => symbol == letter,
    }
}

/// How many letters a suffix the letters begin with takes: ELY, ER, ES, ED or E, or ING.
fn suffix_length(letters: &[u8]) -> Option<usize> {
    SUFFIXES.iter().find(|suffix| letters.starts_with(suffix)).map(|suffix| suffix.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::oscillators::speech::sounds::sounds_of_names;

    #[test]
    fn a_word_s_letters_become_the_names_its_rules_write() {
        assert_eq!(sound_names_of("THREE").concat(), "THrIY");
        assert_eq!(sound_names_of("GO").concat(), "gOW");
    }

    /// A y ending a word after a vowel and a consonant is IY, as General American says it (3462 A): "body" is bAAdIY,
    /// where the rule's context, written in the wrong order, never matched and the y fell through to IH; "cry", after
    /// consonants alone, is still AY.
    #[test]
    fn a_final_y_after_a_vowel_and_a_consonant_reads_as_iy() {
        assert_eq!(sound_names_of("BODY").concat(), "bAAdIY");
        assert!(sound_names_of("CRY").concat().ends_with("AY"));
    }

    /// An ending after a vowel and two consonants, or a vowel and a consonant, reads as the report means (7131): "-ed"
    /// after a voiceless consonant is t ("jumped"), and the s of "-es" after one is s ("hopes"), where the contexts,
    /// written in the wrong order, never matched.
    #[test]
    fn an_ending_after_a_vowel_and_consonants_reads_as_the_report_means() {
        let (jumped, ending_in_t) = ("JUMPED", "mpt");
        let (hopes, ending_in_s) = ("HOPES", "OWps");
        assert!(sound_names_of(jumped).concat().ends_with(ending_in_t));
        assert!(sound_names_of(hopes).concat().ends_with(ending_in_s));
    }

    #[test]
    fn a_left_context_reads_every_symbol_so_an_edge_before_consonants_holds() {
        let many = sound_names_of("MANY").concat();
        let company = sound_names_of("COMPANY").concat();
        assert!(many.contains("EHnIY"), "{many}");
        assert!(!company.contains("EHnIY"), "{company}");
    }

    #[test]
    fn every_rule_writes_only_speech_sounds_names() {
        let place = 1;
        for rule in &LETTER_RULES {
            let read = sounds_of_names(rule.sounds, place);
            assert!(read.is_ok(), "{} writes {}", rule.letters, rule.sounds);
        }
    }

    #[test]
    fn a_suffix_matches_each_ending_and_nothing_else() {
        let three = 3;
        assert_eq!(suffix_length(b"ELY "), Some(three));
        assert_eq!(suffix_length(b"EL "), Some(1));
        assert_eq!(suffix_length(b"ING "), Some(three));
        assert_eq!(suffix_length(b"IN "), None);
    }
}
