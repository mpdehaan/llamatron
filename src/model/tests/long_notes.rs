// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A long note moves whole: Insert step, Remove step and every manipulation that moves a pattern's steps, each on a
//! pattern with a note four steps long.
//!
//! A pattern is written here as a person reads it, one character a step: a digit is a note of that degree, `-` a tie
//! and `.` a rest, so that `3---` is a third four steps long.

use llamatron_core::data::Data;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::commands::outcome::{FocusAfter, Outcome};
use llamatron_model::file::constants::file_format::{PatternRowWords, SetSectionWords};
use llamatron_model::objects::pattern::manipulation_table::MANIPULATE;
use llamatron_model::objects::pattern::whole_pattern::WholePattern;
use llamatron_model::objects::pattern::{Pattern, INSERT_STEP, REMOVE_STEP};
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::labels::ManipulationLabel;

use crate::list_operations::add_pattern;
use crate::operations::{apply, one_song_set, GLOBAL, RIFF, SECOND_RIFF, SONG};

const TIE: char = '-';
const REST: char = '.';
const MADE: &str = "the edit is made";
/// Two notes and one four steps long before a last note and a rest; and that long note.
const TUNE: &str = "123---4.";
const LONG_NOTE: &str = "3---";
/// A tie of the long note.
const INSIDE: usize = 4;
/// A tune whose last note lasts through the two ties on the first steps, on each repeat after the first.
const TIED_AROUND: &str = "--1234";
/// The pattern that is interleaved and spliced with the tune.
const OTHER: [char; 2] = ['5', '6'];

/// Writes the notes, ties and rests in place of what the pattern has; none where it cannot have them.
fn write(pattern: &mut Pattern, written: &str) -> Option<()> {
    pattern.set_steps(written.len() as i128).ok()?;
    for (step, mark) in written.chars().enumerate() {
        pattern.clear_sound(step).ok()?;
        let (row, value) = match mark {
            REST => continue,
            TIE => (PatternRowWords::TIE, Data::Bool(true)),
            digit => (PatternRowWords::DEGREE, Data::whole(digit.to_string().parse().ok()?)),
        };
        pattern.set_value(row, step, Some(value)).ok()?;
    }
    Some(())
}

/// The pattern's notes, ties and rests, one character a step.
fn read(pattern: &Pattern) -> String {
    let at = |row: &str, step: usize| pattern.row(row).and_then(|values| values.get(step).cloned());
    let mark = |step: usize| match at(PatternRowWords::DEGREE, step) {
        Some(Data::Whole(degree)) => degree.to_string(),
        _ if at(PatternRowWords::TIE, step) == Some(Data::Bool(true)) => TIE.to_string(),
        _ => REST.to_string(),
    };
    (0..pattern.step_count() as usize).map(mark).collect()
}

/// A set with the tune written, and the other pattern.
fn set_of(tune: &str) -> Option<Setlist> {
    let mut set = one_song_set()?;
    let other = String::from_iter(OTHER);
    for (name, written) in [(RIFF, tune), (SECOND_RIFF, &other)] {
        add_pattern(&mut set, name)?;
        write(set.pattern_mut(name)?, written)?;
    }
    Some(set)
}

/// An operation applied to the tune with the cursor on a step: the set after it, and what came of it; none where it is
/// refused.
fn edited(
    tune: &str,
    step: usize,
    operation: &Operation,
    answers: Vec<Answer>,
) -> Option<(Setlist, Outcome)> {
    let mut set = set_of(tune)?;
    let scope = ReadScope::new(&set, &GLOBAL, SONG)?;
    let target = Target::Pattern(WholePattern::new(scope, RIFF, step)?);
    let outcome = apply(&mut set, operation, target, answers).ok()?;
    Some((set, outcome))
}

/// The tune after a manipulation with the cursor on a step, and the step the cursor is moved to, where it is; none where
/// the manipulation is refused.
fn manipulated(
    tune: &str,
    step: usize,
    label: &'static str,
    answer: Option<Answer>,
) -> Option<(String, Option<usize>)> {
    let answers = std::iter::once(Answer::Word(label)).chain(answer).collect();
    let (set, outcome) = edited(tune, step, &MANIPULATE, answers)?;
    let moved_to = match outcome.focus_after {
        Some(FocusAfter::Step(step)) => Some(step),
        _ => None,
    };
    Some((read(set.pattern(RIFF)?), moved_to))
}

/// The other pattern's name as an answer.
fn other() -> Option<Answer> {
    Some(Answer::Name(SECOND_RIFF.to_string()))
}

#[test]
fn a_manipulation_that_moves_the_steps_moves_a_long_note_whole() {
    let cases = [
        (ManipulationLabel::REVERSE, INSIDE, ".43---21"),
        (ManipulationLabel::MIRROR, INSIDE, "123---4..43---21"),
        (ManipulationLabel::PIVOT, INSIDE, "4.3---12"),
        (ManipulationLabel::REVERSE_AFTER, 0, "1.43---2"),
        (ManipulationLabel::REVERSE_AFTER, INSIDE, "123---.4"),
        (ManipulationLabel::REVERSE_BEFORE, 6, "3---214."),
        (ManipulationLabel::REVERSE_BEFORE, INSIDE, "213---4."),
        (ManipulationLabel::COPY_AFTER_TO_END, INSIDE, "123---4.3---4."),
        (ManipulationLabel::COPY_BEFORE_TO_END, INSIDE, "123---4.123---"),
        (ManipulationLabel::COPY_AFTER_TO_START, INSIDE, "3---4.123---4."),
        (ManipulationLabel::COPY_BEFORE_TO_START, INSIDE, "123---123---4."),
        (ManipulationLabel::ROLL_LEFT_AT_CURSOR, INSIDE, "23---14."),
        (ManipulationLabel::ROLL_RIGHT_AT_CURSOR, INSIDE, "12.3---4"),
    ];
    for (label, step, expected) in cases {
        let (made, _) = manipulated(TUNE, step, label, None).expect(MADE);
        assert_eq!(made, expected, "{label} with the cursor on step {step}");
    }
}

/// The cursor on a tie of the long note stays on that tie.
#[test]
fn the_cursor_stays_on_its_step_where_a_manipulation_moves_the_note() {
    let cases = [
        (ManipulationLabel::PIVOT, None, "4.3---12"),
        (ManipulationLabel::COPY_BEFORE_TO_START, None, "123---123---4."),
        (ManipulationLabel::INTERLEAVE, other(), "15263---565645.6"),
        (ManipulationLabel::SPLICE_AT_CURSOR, other(), "12563---4."),
    ];
    for (label, answer, expected) in cases {
        let (made, moved_to) = manipulated(TUNE, INSIDE, label, answer).expect(MADE);
        assert_eq!(made, expected, "{label}");
        let ties_before = |step: usize| made[..step].chars().rev().take_while(|mark| *mark == TIE);
        let step = moved_to.expect("the cursor moves");
        let is_on_second_tie = made[step..].starts_with(TIE) && ties_before(step).count() == 1;
        assert!(is_on_second_tie, "{label}: the cursor is on step {step} of {made}");
    }
}

#[test]
fn a_shuffle_of_the_steps_or_of_the_rhythm_moves_a_long_note_whole() {
    let cases = [
        (ManipulationLabel::RANDOMIZE, 0),
        (ManipulationLabel::RANDOMIZE_AFTER, 1),
        (ManipulationLabel::RANDOMIZE_BEFORE, 6),
        (ManipulationLabel::RANDOMIZE_RHYTHM, 0),
    ];
    let sorted = |text: &str| {
        let mut marks: Vec<char> = text.chars().collect();
        marks.sort_unstable();
        marks
    };
    for (label, step) in cases {
        let (made, _) = manipulated(TUNE, step, label, None).expect(MADE);
        assert!(made.contains(LONG_NOTE), "{label}: {made}");
        assert_eq!(sorted(&made), sorted(TUNE), "{label}: every step is still there");
    }
}

/// A last note that lasts into the pattern's first steps moves with those ties too, and a pattern put after it does not
/// have its ties.
#[test]
fn a_note_tied_from_the_last_step_to_the_first_moves_with_all_its_ties() {
    let cases = [
        (ManipulationLabel::REVERSE, None, "4--321"),
        (ManipulationLabel::SPLICE, other(), "1234--56"),
        (ManipulationLabel::SPLICE_BEFORE, other(), "--561234"),
        (ManipulationLabel::REVERSE_BEFORE, None, "--3214"),
        (ManipulationLabel::ROLL_RIGHT, Some(Answer::Number(1)), "4--123"),
    ];
    let last = TIED_AROUND.len() - 1;
    for (label, answer, expected) in cases {
        let (made, _) = manipulated(TIED_AROUND, last, label, answer).expect(MADE);
        assert_eq!(made, expected, "{label}");
    }
}

#[test]
fn a_tie_after_a_rest_lengthens_no_note_where_the_steps_move() {
    let (made, _) = manipulated("1.-2", 0, ManipulationLabel::REVERSE, None).expect(MADE);
    assert_eq!(made, "2..1");
}

#[test]
fn a_split_inside_a_long_note_starts_the_next_pattern_with_the_note() {
    let half = TUNE.len() / 2;
    let answers = vec![Answer::Word(ManipulationLabel::SPLIT), Answer::Number(half as i64)];
    let (set, _) = edited(TUNE, 0, &MANIPULATE, answers).expect(MADE);
    let parts = set.names_of(SetSectionWords::PATTERNS);
    let made = parts.iter().filter(|name| ![RIFF, SECOND_RIFF].contains(&name.as_str()));
    let made: Vec<String> = made.filter_map(|name| set.pattern(name)).map(read).collect();
    assert_eq!(made, ["123-", "3-4."]);
}

#[test]
fn a_step_removed_or_inserted_in_a_long_note_makes_it_a_step_shorter_or_longer() {
    let cases = [
        (&REMOVE_STEP, 2, "123--4."),
        (&REMOVE_STEP, INSIDE, "123--4."),
        (&INSERT_STEP, 2, "12.3---4."),
        (&INSERT_STEP, INSIDE, "123----4."),
        (&INSERT_STEP, 6, "123---.4."),
    ];
    for (operation, step, expected) in cases {
        let (set, _) = edited(TUNE, step, operation, Vec::new()).expect(MADE);
        let made = set.pattern(RIFF).map(read);
        assert_eq!(made.as_deref(), Some(expected), "{:?} on step {step}", operation.title);
    }
}
