// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech's reading of known lines: their words, their sounds, their stresses and their refusals.

use super::constants::words::LETTER_NAMES;
use super::line::{words_of, Emphasis, Phrase, SpokenSound};
use super::sounds::sounds_of_names;
use super::stress::Stress;
use super::SpeechCue;

const ONE_TWO_THREE: &str = "one two three";
/// The mark the tests write after a stressed sound's name.
const STRESSED: &str = "'";
const READ: &str = "the line is read";

/// A line's sounds' names written together, each stressed one followed by a stress mark, as a person would type them
/// between slashes.
fn names_of(line: &str) -> String {
    let phrase = Phrase::from_line(line).expect(READ);
    let name = |spoken: &SpokenSound| {
        let mark = if spoken.stress == Stress::Stressed { STRESSED } else { "" };
        format!("{}{mark}", spoken.sound.row().name)
    };
    phrase.sounds().iter().map(name).collect()
}

#[test]
fn note_triggers_words_are_the_runs_between_spaces_sounds_between_slashes_kept_whole() {
    let line = "  3, 2,  say /h@ l'ow/ now ";
    let words = ["3,", "2,", "say", "/h@ l'ow/", "now"];
    assert_eq!(words_of(line), words);
    assert!(words_of(" ").is_empty(), "a line of spaces has no word");
}

#[test]
fn note_trigger_says_every_lines_words_one_after_another() {
    let lines = ["Then two", "", "Then one"];
    let words = ["Then", "two", "Then", "one"];
    assert_eq!(SpeechCue::EachNote.pieces(&lines), words);
    assert_eq!(
        SpeechCue::EachPass.pieces(&lines),
        lines,
        "each pass says a line, an empty one too"
    );
}

#[test]
fn hello_is_said_as_the_dictionary_lists_it_stressed_on_its_second_syllable() {
    let hello = "hello";
    assert_eq!(names_of(hello), "hAXlOW'");
}

#[test]
fn a_word_the_dictionary_lacks_is_spelled_by_the_letter_rules_and_stressed_by_the_rule() {
    let made_up = "blorf";
    assert_eq!(names_of(made_up), "blAO'rf");
}

#[test]
fn a_function_word_takes_no_stress_though_the_dictionary_stresses_it() {
    let of = "of";
    assert_eq!(names_of(of), "AHv");
}

#[test]
fn go_is_its_plosive_and_its_stressed_vowel() {
    let go = "go";
    assert_eq!(names_of(go), "gOW'");
}

#[test]
fn one_two_three_is_three_words_each_stressed() {
    assert_eq!(names_of(ONE_TWO_THREE), "wAH'ntUW'THrIY'");
    let phrase = Phrase::from_line(ONE_TWO_THREE).expect(READ);
    let words: Vec<usize> = phrase.sounds().iter().map(|spoken| spoken.word).collect();
    let each_sound_s_word = [0, 0, 0, 1, 1, 2, 2, 2];
    assert_eq!(words, each_sound_s_word);
}

#[test]
fn digits_are_read_one_at_a_time_as_their_words() {
    let (counted_down, twenty_one) = ([3, 2, 1], 21);
    let spaced = counted_down.map(|digit: i64| digit.to_string()).join(" ");
    assert_eq!(names_of(&spaced), names_of("three two one"));
    assert_eq!(names_of(&twenty_one.to_string()), names_of("two one"));
}

#[test]
fn a_letter_alone_on_a_line_is_read_as_its_name() {
    let letter = "b";
    assert_eq!(names_of(letter), "bIY'");
    assert_eq!(names_of("A"), "EY'");
}

#[test]
fn a_word_the_letter_rules_say_wrongly_is_said_as_the_dictionary_lists_it() {
    let seven = "seven";
    assert_eq!(names_of(seven), "sEH'vAXn");
}

#[test]
fn sounds_between_slashes_are_said_as_typed_a_mark_stressing_its_vowel() {
    assert_eq!(names_of("/hEHl'OW/"), "hEHlOW'");
    assert_eq!(names_of("/hEH lOW/"), "hEH'lOW", "unmarked, the rule stresses");
    assert_eq!(names_of("say /gOW/ now"), "sEY'gOW'nAW'");
}

#[test]
fn an_unknown_sound_between_slashes_is_refused_with_its_place() {
    let error = Phrase::from_line("go /hEHQQ/").expect_err("QQ is no sound");
    let said = "character 8: a sound between slashes must be a speech sound's name, got (QQ)";
    assert_eq!(error.to_string(), said);
}

#[test]
fn a_slash_left_open_is_refused_with_its_place() {
    let open = Phrase::from_line("go /gOW").expect_err("no slash closes it");
    let said = "character 4: sounds between slashes must end with a slash, got the line's end";
    assert_eq!(open.to_string(), said);
}

#[test]
fn a_stress_mark_before_a_consonant_is_refused_with_its_place() {
    let marked = Phrase::from_line("/'gOW/").expect_err("g is no vowel");
    let said = "character 3: a stress mark must stand before a vowel, got (g)";
    assert_eq!(marked.to_string(), said);
}

#[test]
fn an_empty_line_says_nothing() {
    let phrase = Phrase::from_line("").expect("an empty line is read");
    assert!(phrase.sounds().is_empty());
    let marks = Phrase::from_line("  , . ").expect(READ);
    assert!(marks.sounds().is_empty(), "marks alone say nothing");
}

#[test]
fn a_comma_pauses_within_a_line_and_not_at_its_end() {
    assert_eq!(names_of("go, go."), "gOW',gOW'");
    assert_eq!(names_of("go /,/ go"), names_of("go, go"));
}

#[test]
fn a_digit_is_said_as_plainly_as_its_word_in_small_letters() {
    let (digit, word) = (3, "three");
    let said = Phrase::from_line(&digit.to_string()).expect(READ);
    assert_eq!(said, Phrase::from_line(word).expect(READ));
}

#[test]
fn a_word_typed_in_capitals_is_emphasized_and_one_in_small_letters_is_not() {
    let shouted = Phrase::from_line("GO").expect(READ);
    assert!(shouted.sounds().iter().all(|spoken| spoken.emphasis == Emphasis::Emphasized));
    let go = "go";
    let plain = Phrase::from_line(go).expect(READ);
    assert!(plain.sounds().iter().all(|spoken| spoken.emphasis == Emphasis::Plain));
}

#[test]
fn every_letter_s_name_is_speech_sounds() {
    let place = 1;
    for (_, names) in LETTER_NAMES {
        assert!(sounds_of_names(names, place).is_ok(), "{names}");
    }
}
