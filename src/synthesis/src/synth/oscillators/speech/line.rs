// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A typed line of Words read as speech sounds: its words looked up in the pronouncing dictionary, else spelled by the
//! letter rules, its digits
//! one at a time, a letter alone as its name, its sounds between slashes as typed, each word's stress, and a pause at
//! each comma, full stop, question mark or exclamation mark within it (`../llamatron_designs/notes/synthesis/SPEECH.md` 2).

use llamatron_core::editing::value_error::ValueError;

use super::constants::words::{DIGIT_WORDS, LETTER_NAMES};
use super::dictionary::{pronunciation, Pronunciation};
use super::letter_rules::sound_names_of;
use super::sounds::{refusal_at, sounds_of_names, SpeechSound, PAUSE_NAME};
use super::stress::{is_function_word, stressed_vowel, Stress};
use super::text::{MSG_STRESS_NOT_ON_VOWEL, MSG_UNCLOSED_SLASH};

const SLASH: char = '/';
/// Sounds typed in a line stand between two slashes.
const SLASHES: usize = 2;
/// Digits are read in tens.
const DECIMAL: u32 = 10;
const APOSTROPHE: char = '\'';
/// The mark before a vowel typed between slashes that stresses it.
const STRESS_MARK: char = '\'';
const SPACE: char = ' ';
/// The marks that make a pause within a line.
const PAUSING_MARKS: [char; 4] = [',', '.', '?', '!'];
/// The fewest letters of a word typed in capitals that stress it more.
const FEWEST_EMPHASIZED_LETTERS: usize = 2;

/// Whether a word was typed in capitals, which lengthens it (Klatt's emphasis).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emphasis {
    Plain,
    Emphasized,
}

/// One sound of a line: the sound, its stress, the place of its word among the line's words, and its word's
/// emphasis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpokenSound {
    pub sound: SpeechSound,
    pub stress: Stress,
    pub word: usize,
    pub emphasis: Emphasis,
}

/// A typed line's sounds, in order: one phrase, as a line of Words is.
#[derive(Clone, Debug, PartialEq)]
pub struct Phrase {
    sounds: Vec<SpokenSound>,
}

/// A piece of a line as it is read: a spelled word as typed, sounds between slashes, a digit, or the names of a
/// table's sounds (a letter's name, a pause).
enum Piece<'a> {
    Spelled(String),
    Slashed { names: &'a [char], place: usize },
    Digit(usize),
    Named(&'static str),
}

/// A word's sounds, with the place of the vowel each stress falls on and whether it was typed in capitals.
struct Word {
    sounds: Vec<SpeechSound>,
    stressed: Vec<usize>,
    emphasis: Emphasis,
}

/// A typed line's words in order, as typed: the runs between spaces, sounds between slashes kept whole with the spaces
/// among them, so that "say /h@l'ow/ now" is "say", "/h@l'ow/" and "now" (Note trigger, SYN-37.17).
pub fn words_of(line: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let (mut start, mut is_slashed) = (None, false);
    for (at, character) in line.char_indices() {
        if character.is_whitespace() && !is_slashed {
            words.extend(start.take().map(|from| &line[from..at]));
            continue;
        }
        start.get_or_insert(at);
        if character == SLASH {
            is_slashed = !is_slashed;
        }
    }
    words.extend(start.map(|from| &line[from..]));
    words
}

impl Phrase {
    /// The phrase a typed line says, refused where a sound between slashes is not a speech sound's name, a slash is
    /// not closed or a stress mark stands before no vowel, with the character's place.
    pub fn from_line(line: &str) -> Result<Phrase, ValueError> {
        let characters: Vec<char> = line.chars().collect();
        let pieces = pieces_of(&characters)?;
        let mut words = Vec::with_capacity(pieces.len());
        for piece in letter_alone(&pieces).map_or(pieces, |letter| vec![letter]) {
            words.push(word_of(piece)?);
        }
        Ok(Phrase::from_words(words))
    }

    pub fn sounds(&self) -> &[SpokenSound] {
        &self.sounds
    }

    /// The phrase with every syllable alike, none stressed, as a talking machine says it.
    pub fn evened(mut self) -> Phrase {
        for spoken in &mut self.sounds {
            spoken.stress = Stress::Unstressed;
        }
        self
    }

    /// The phrase of words in order, each word's place counted among those that sound, with no pause at either end
    /// and one pause where several stand together.
    fn from_words(words: Vec<Word>) -> Phrase {
        let mut sounds: Vec<SpokenSound> = Vec::new();
        for (place, word) in words.into_iter().filter(|word| !word.sounds.is_empty()).enumerate() {
            let is_pause = word.sounds.iter().all(|sound| sound.row().name == PAUSE_NAME);
            let after_pause = sounds.last().is_none_or(|last| last.sound.row().name == PAUSE_NAME);
            if !(is_pause && after_pause) {
                sounds.extend(word.spoken(place));
            }
        }
        while sounds.last().is_some_and(|last| last.sound.row().name == PAUSE_NAME) {
            sounds.pop();
        }
        Phrase { sounds }
    }
}

impl Word {
    /// A word's sounds, the stress where the rule puts it.
    fn by_rule(sounds: Vec<SpeechSound>, spelling: Option<&str>, emphasis: Emphasis) -> Word {
        let stressed = stressed_vowel(&sounds, spelling).into_iter().collect();
        Word { sounds, stressed, emphasis }
    }

    /// The word's sounds as the line's sounds, at its place among the line's words.
    fn spoken(self, place: usize) -> impl Iterator<Item = SpokenSound> {
        let Word { sounds, stressed, emphasis } = self;
        sounds.into_iter().enumerate().map(move |(at, sound)| {
            let stress = if stressed.contains(&at) { Stress::Stressed } else { Stress::Unstressed };
            SpokenSound { sound, stress, word: place, emphasis }
        })
    }
}

/// The pieces of a line, in order; anything that is no letter, apostrophe, digit, slash or pausing mark only
/// separates them.
fn pieces_of(characters: &[char]) -> Result<Vec<Piece<'_>>, ValueError> {
    let mut pieces = Vec::new();
    let mut at = 0;
    while let Some(&character) = characters.get(at) {
        let (piece, length) = match character {
            SLASH => slashed_at(characters, at)?,
            _ if is_spelled(character) => spelled_at(characters, at),
            _ if character.is_ascii_digit() => {
                (character.to_digit(DECIMAL).map(|digit| Piece::Digit(digit as usize)), 1)
            }
            _ if PAUSING_MARKS.contains(&character) => (Some(Piece::Named(PAUSE_NAME)), 1),
            _ => (None, 1),
        };
        pieces.extend(piece);
        at += length;
    }
    Ok(pieces)
}

fn is_spelled(character: char) -> bool {
    character.is_ascii_alphabetic() || character == APOSTROPHE
}

/// The spelled word that starts at a place, and its length.
fn spelled_at(characters: &[char], at: usize) -> (Option<Piece<'_>>, usize) {
    let length = characters[at..].iter().take_while(|&&character| is_spelled(character)).count();
    (Some(Piece::Spelled(characters[at..at + length].iter().collect())), length)
}

/// The sounds between the slash at a place and the next, and the length they take with both slashes; refused where
/// no slash closes them.
fn slashed_at(characters: &[char], at: usize) -> Result<(Option<Piece<'_>>, usize), ValueError> {
    let first = at + 1;
    let Some(count) = characters[first..].iter().position(|&character| character == SLASH) else {
        return Err(refusal_at(MSG_UNCLOSED_SLASH, first, String::new()));
    };
    let names = &characters[first..first + count];
    Ok((Some(Piece::Slashed { names, place: first + 1 }), count + SLASHES))
}

/// The letter's name where a line is one letter alone.
fn letter_alone<'a>(pieces: &[Piece<'a>]) -> Option<Piece<'a>> {
    let [Piece::Spelled(word)] = pieces else {
        return None;
    };
    let letter = word.chars().next()?.to_ascii_uppercase();
    let (_, names) = LETTER_NAMES.iter().find(|(named, _)| word.len() == 1 && *named == letter)?;
    Some(Piece::Named(names))
}

/// A piece's word.
fn word_of(piece: Piece<'_>) -> Result<Word, ValueError> {
    match piece {
        Piece::Spelled(typed) => Ok(spelled_word(&typed)),
        Piece::Slashed { names, place } => slashed_word(names, place),
        // A digit's word is written in capitals, but a digit is not typed in them.
        Piece::Digit(digit) => {
            Ok(Word { emphasis: Emphasis::Plain, ..spelled_word(DIGIT_WORDS[digit]) })
        }
        Piece::Named(names) => Ok(Word::by_rule(names_to_sounds(&[names]), None, Emphasis::Plain)),
    }
}

/// A spelled word's sounds and stresses: the pronouncing dictionary's where it lists the word, a function word taking
/// no stress, else the letter rules' and the stress rule's.
fn spelled_word(typed: &str) -> Word {
    let spelling = typed.to_ascii_uppercase();
    let emphasis = emphasis_of(typed);
    match pronunciation(&spelling) {
        Some(Pronunciation { sounds, stressed }) => {
            let stressed = if is_function_word(&spelling) { Vec::new() } else { stressed };
            Word { sounds, stressed, emphasis }
        }
        None => {
            let sounds = names_to_sounds(&sound_names_of(&spelling));
            Word::by_rule(sounds, Some(&spelling), emphasis)
        }
    }
}

/// The sounds of names a table writes, each of which is a sound's (a test holds every table to it).
fn names_to_sounds(names: &[&str]) -> Vec<SpeechSound> {
    names.iter().flat_map(|run| sounds_of_names(run, 1).unwrap_or_default()).collect()
}

fn emphasis_of(typed: &str) -> Emphasis {
    let letters: Vec<char> = typed.chars().filter(char::is_ascii_alphabetic).collect();
    let is_capitals =
        letters.len() >= FEWEST_EMPHASIZED_LETTERS && letters.iter().all(char::is_ascii_uppercase);
    if is_capitals {
        Emphasis::Emphasized
    } else {
        Emphasis::Plain
    }
}

/// A word typed between slashes: its names, apart where spaces or stress marks stand; a stress mark stresses the vowel
/// after it, and where there is none the stress falls by the rule.
fn slashed_word(names: &[char], place: usize) -> Result<Word, ValueError> {
    let mut sounds = Vec::new();
    let mut stressed = Vec::new();
    let mut at = 0;
    while at < names.len() {
        let is_marked = names[at] == STRESS_MARK;
        let start = at + usize::from(is_marked);
        let length = names[start..].iter().take_while(|&&name| !is_apart(name)).count();
        let run: String = names[start..start + length].iter().collect();
        let read = sounds_of_names(&run, place + start)?;
        if is_marked {
            stressed.push(marked_vowel(&read, place + start)? + sounds.len());
        }
        sounds.extend(read);
        at = start + length.max(1);
    }
    if stressed.is_empty() {
        return Ok(Word::by_rule(sounds, None, Emphasis::Plain));
    }
    Ok(Word { sounds, stressed, emphasis: Emphasis::Plain })
}

/// Whether a character between slashes stands between names rather than in one.
fn is_apart(character: char) -> bool {
    character == SPACE || character == STRESS_MARK
}

/// The first of a run's sounds, which a stress mark before it stresses; refused where it is no vowel.
fn marked_vowel(sounds: &[SpeechSound], place: usize) -> Result<usize, ValueError> {
    match sounds.first() {
        Some(sound) if sound.is_vowel() => Ok(0),
        found => {
            let shown = found.map_or_else(String::new, |sound| sound.row().name.to_string());
            Err(refusal_at(MSG_STRESS_NOT_ON_VOWEL, place, shown))
        }
    }
}
