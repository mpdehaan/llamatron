// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern's step may hold on each row, checked as a file opens: a Degree a scale degree, or a note letter in a
//! drum pattern; a Gate a length; a number row a whole number within its limits; a choice row one of its choices; a
//! chosen-set row a few of its choices, each once; an on or off row true or false, never blank; a draw's row 1, -1 or 0;
//! a statement's row one of its parts' choices, or a number or a draw's name. A row that means nothing without a chord or
//! a scale, such as Chord, Tension or a draw's Note row, is refused on a drum pattern. A blank step is never asked about,
//! except on an on or off row.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, named};

use crate::constants::problem_keys;
use crate::file::constants::file_format;
use crate::file::constants::file_format::{
    PatternRowWords, BASS_NOTES, CC_ROWS, CHORD_SYMBOLS, DRAW_NOTE_ROWS, DRAW_RESET_ROWS,
    DRAW_VELOCITY_ROWS, KEYSWITCH_SLOTS, NOTE_LETTERS, OMISSIONS, STATEMENT_OF_ROW, TENSIONS,
    VALUE_NAMES,
};
use crate::objects::choices::note_doubling::NoteDoubling;
use crate::objects::pattern::rows::{
    described, plain_data, INVERSIONS, MAX_GATE, MAX_STATEMENT_NUMBER, MIN_DEGREE,
};
use crate::schema::validation::{positive_length, written_length};
use crate::values::scale::ScaleType;

/// The part of a statement a row holds that is a number or a draw's name, rather than a choice.
const STATEMENT_VALUE_PARTS: [&str; 2] =
    [file_format::StatementPart::VALUE, file_format::StatementPart::AGAINST];
/// What a draw's row adds of the draw: the draw, its negative, or nothing.
const DRAW_USES: [i128; 3] = [1, -1, 0];

/// How a row's steps are checked.
enum StepCheck {
    Degree,
    Gate,
    Octave,
    /// A whole number within the row's limits.
    Number,
    /// One of the row's choices, refused in these words, and on a drum pattern in those, where it means nothing there.
    Choice {
        problem: String,
        on_drums: Option<&'static str>,
    },
    /// The Chord row, whose symbols a file may write as a bare number.
    Chord,
    /// A few of the row's choices, each once.
    ChosenSet {
        problem: String,
        on_drums: Option<&'static str>,
    },
    Toggle,
    /// A draw's row: 1, -1 or 0, or true or false from an older file; a Note row moves notes, which a drum pattern has none
    /// to move.
    DrawUse {
        moves_notes: bool,
    },
    StatementValue,
}

/// The check of a row, by its name.
fn check_of(row: &str) -> StepCheck {
    let choices = |items: &[&str]| listed(items);
    let numbers = |items: &[i64]| listed(&items.iter().map(i64::to_string).collect::<Vec<_>>());
    let named_choices =
        |template: &str, list: String| named(template, &[(fill::CHOICES, list.into())]);
    match row {
        PatternRowWords::DEGREE => StepCheck::Degree,
        PatternRowWords::GATE => StepCheck::Gate,
        PatternRowWords::OCTAVE => StepCheck::Octave,
        PatternRowWords::DOT => {
            StepCheck::Choice { problem: errors::ERR_NOT_GATE_MODIFIER.to_string(), on_drums: None }
        }
        PatternRowWords::ACCIDENTAL => {
            StepCheck::Choice { problem: errors::ERR_NOT_ACCIDENTAL.to_string(), on_drums: None }
        }
        PatternRowWords::CHORD => StepCheck::Chord,
        PatternRowWords::INVERSION => StepCheck::Choice {
            problem: named_choices(errors::ERR_NOT_INVERSION, numbers(INVERSIONS)),
            on_drums: Some(errors::ERR_INVERSION_ON_DRUMS),
        },
        PatternRowWords::DOUBLE => StepCheck::Choice {
            problem: named_choices(errors::ERR_NOT_DOUBLING, choices(NoteDoubling::WORDS)),
            on_drums: Some(errors::ERR_DOUBLING_ON_DRUMS),
        },
        PatternRowWords::OMIT => StepCheck::Choice {
            problem: named_choices(errors::ERR_NOT_OMISSION, choices(OMISSIONS)),
            on_drums: Some(errors::ERR_OMISSION_ON_DRUMS),
        },
        PatternRowWords::BASS => StepCheck::Choice {
            problem: named_choices(
                errors::ERR_NOT_BASS_NOTE,
                choices(&BASS_NOTES.iter().map(|(name, _)| *name).collect::<Vec<_>>()),
            ),
            on_drums: Some(errors::ERR_BASS_NOTE_ON_DRUMS),
        },
        PatternRowWords::CHORD_SCALE => StepCheck::Choice {
            problem: named_choices(errors::ERR_NOT_CHORD_SCALE, listed(&ScaleType::file_names())),
            on_drums: Some(errors::ERR_CHORD_SCALE_ON_DRUMS),
        },
        PatternRowWords::TENSION => StepCheck::ChosenSet {
            problem: named_choices(
                errors::ERR_NOT_TENSIONS,
                choices(&TENSIONS.iter().map(|(name, _)| *name).collect::<Vec<_>>()),
            ),
            on_drums: Some(errors::ERR_TENSION_ON_DRUMS),
        },
        PatternRowWords::KEYSWITCH => StepCheck::ChosenSet {
            problem: named_choices(errors::ERR_NOT_KEYSWITCHES, numbers(KEYSWITCH_SLOTS)),
            on_drums: None,
        },
        row if DRAW_NOTE_ROWS.iter().any(|(_, name)| *name == row) => {
            StepCheck::DrawUse { moves_notes: true }
        }
        row if DRAW_VELOCITY_ROWS.iter().any(|(_, name)| *name == row) => {
            StepCheck::DrawUse { moves_notes: false }
        }
        row if DRAW_RESET_ROWS.iter().any(|(_, name)| *name == row) => StepCheck::Toggle,
        row if CC_ROWS.contains(&row) => StepCheck::Number,
        row => match lookup(STATEMENT_OF_ROW, &row) {
            Some(parts) if STATEMENT_VALUE_PARTS.contains(&parts[1]) => StepCheck::StatementValue,
            Some(_) => StepCheck::Choice { problem: String::new(), on_drums: None },
            None if described(row).is_some_and(|description| description.lowest.is_some()) => {
                StepCheck::Number
            }
            None => StepCheck::Toggle,
        },
    }
}

/// Whether a value is one of a row's choices as its description lists them.
fn is_a_choice(row: &str, value: &Data) -> bool {
    described(row).is_some_and(|description| {
        description.choices.iter().any(|choice| plain_data(choice) == *value)
    })
}

/// Refuse a value a step of a row cannot hold, saying which row and what the value has to be; a blank step is refused
/// only on an on or off row, which a file never leaves blank.
pub(crate) fn check_step(row: &str, value: &Data, drum: bool) -> Result<(), NearestValueError> {
    let check = check_of(row);
    if value.is_null() {
        if matches!(check, StepCheck::Toggle) {
            return Err(NearestValueError::new(named(
                errors::ERR_TOGGLE_IS_NULL,
                &[(fill::ROW, row.into())],
            )));
        }
        return Ok(());
    }
    if let StepCheck::Gate = check {
        return written_length(value, Rational::whole(MAX_GATE as i128)).map(|_| ());
    }
    if let StepCheck::Octave = check {
        return octave(value, row_bounds(row));
    }
    match problem_of(check, row, value, drum) {
        Some(problem) => Err(NearestValueError::new(named(
            errors::ERR_BAD_STEP_VALUE,
            &[
                (problem_keys::ROW, row.into()),
                (problem_keys::PROBLEM, problem.into()),
                (file_format::StatementPart::VALUE, value.into()),
            ],
        ))),
        None => Ok(()),
    }
}

/// An octave within the bounds its row has.
fn octave(value: &Data, (lowest, highest): (i64, i64)) -> Result<(), NearestValueError> {
    let fits =
        value.as_whole().is_some_and(|octave| (lowest as i128..=highest as i128).contains(&octave));
    if fits {
        return Ok(());
    }
    let message = named(
        errors::ERR_NOTE_BAD_OCTAVE,
        &[
            (fill::LOWEST, lowest.into()),
            (fill::HIGHEST, highest.into()),
            (file_format::StatementPart::VALUE, value.into()),
        ],
    );
    Err(NearestValueError::new(message))
}

/// A row's lowest and highest number, as its description gives them.
fn row_bounds(row: &str) -> (i64, i64) {
    let description = described(row);
    let lowest = description.and_then(|description| description.lowest).unwrap_or(0);
    let highest = description.and_then(|description| description.highest).unwrap_or(0);
    (lowest, highest)
}

/// What is wrong with a step's value for its row, as the refusal says it, or None where nothing is.
fn problem_of(check: StepCheck, row: &str, value: &Data, drum: bool) -> Option<String> {
    match check {
        StepCheck::Degree if drum => {
            unless(is_note_letter(value), errors::ERR_NOT_NOTE_LETTER.to_string())
        }
        StepCheck::Degree => {
            let degree = value.as_whole().is_some_and(|degree| degree >= MIN_DEGREE as i128);
            unless(degree, named(errors::ERR_NOT_DEGREE, &[(fill::LOWEST, MIN_DEGREE.into())]))
        }
        StepCheck::Number => {
            let (lowest, highest) = row_bounds(row);
            let within = value
                .as_whole()
                .is_some_and(|number| (lowest as i128..=highest as i128).contains(&number));
            unless(
                within,
                named(
                    errors::ERR_NOT_IN_RANGE,
                    &[(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())],
                ),
            )
        }
        StepCheck::Chord if drum => Some(errors::ERR_CHORD_ON_DRUMS.to_string()),
        StepCheck::Chord => {
            let symbol = CHORD_SYMBOLS.contains(&value.as_written().as_str());
            unless(
                symbol,
                named(errors::ERR_NOT_CHORD, &[(fill::SYMBOLS, listed(CHORD_SYMBOLS).into())]),
            )
        }
        StepCheck::Choice { on_drums: Some(on_drums), .. } if drum => Some(on_drums.to_string()),
        StepCheck::Choice { problem, .. } if problem.is_empty() => choice_problem(row, value),
        StepCheck::Choice { problem, .. } => unless(is_a_choice(row, value), problem),
        StepCheck::ChosenSet { on_drums: Some(on_drums), .. } if drum => Some(on_drums.to_string()),
        StepCheck::ChosenSet { problem, .. } => unless(is_chosen_set(row, value), problem),
        StepCheck::Toggle => unless(
            matches!(value, Data::Bool(_)),
            errors::ERR_PATTERN_NOT_TRUE_OR_FALSE.to_string(),
        ),
        StepCheck::DrawUse { moves_notes } => draw_use_problem(value, moves_notes && drum),
        StepCheck::StatementValue => statement_value_problem(value),
        StepCheck::Gate | StepCheck::Octave => None,
    }
}

/// What is wrong with a value of a row of choices whose problem is the row's choices themselves.
fn choice_problem(row: &str, value: &Data) -> Option<String> {
    let choices: Vec<String> = described(row).map_or(Vec::new(), |description| {
        description.choices.iter().map(|choice| plain_data(choice).as_written()).collect()
    });
    unless(
        is_a_choice(row, value),
        named(errors::ERR_NOT_STATEMENT_CHOICE, &[(fill::CHOICES, listed(&choices).into())]),
    )
}

/// What is wrong with a step's use of a draw: not a use at all, or a use that moves a note where notes cannot move, on a
/// drum pattern.
fn draw_use_problem(value: &Data, notes_cannot_move: bool) -> Option<String> {
    let used = match value {
        Data::Bool(on) => Some(i128::from(*on)),
        Data::Whole(whole) if DRAW_USES.contains(whole) => Some(*whole),
        _ => None,
    };
    match used {
        None => Some(errors::ERR_NOT_REGISTER_USE.to_string()),
        Some(used) if notes_cannot_move && used != 0 => {
            Some(errors::ERR_REGISTER_NOTE_ON_DRUMS.to_string())
        }
        Some(_) => None,
    }
}

/// What is wrong with a statement's value: neither a draw's name nor a number within its bounds.
fn statement_value_problem(value: &Data) -> Option<String> {
    let named_draw = value.as_str().is_some_and(|name| VALUE_NAMES.contains(&name));
    let number =
        value.as_whole().is_some_and(|number| number.abs() <= MAX_STATEMENT_NUMBER as i128);
    let choices = listed(VALUE_NAMES);
    let bounds = [
        (fill::LOWEST, (-MAX_STATEMENT_NUMBER).into()),
        (fill::HIGHEST, MAX_STATEMENT_NUMBER.into()),
        (problem_keys::CHOICES, choices.into()),
    ];
    unless(named_draw || number, named(errors::ERR_NOT_STATEMENT_VALUE, &bounds))
}

/// A step's value as a pattern takes it: as written where its row takes it, else the nearest value its row allows, else
/// blank, which an on-or-off row reads as off.
pub(crate) fn taken_step(row: &str, value: &Data, drum: bool) -> Data {
    if check_step(row, value, drum).is_ok() {
        return value.clone();
    }
    nearest_step(row, value, drum).unwrap_or_else(|| match check_of(row) {
        StepCheck::Toggle => Data::Bool(false),
        _ => Data::Null,
    })
}

/// A step of a row as a file writes it, taken as a pattern takes it; blank past the row's end, as where a file writes a
/// row shorter than its pattern.
pub(crate) fn taken_step_at(row: &str, values: &[Data], step: usize, drum: bool) -> Data {
    taken_step(row, values.get(step).unwrap_or(&Data::Null), drum)
}

/// The allowed value nearest a step's value that cannot be used, or None where it has none: a number brought to the
/// nearer end of its row's limits, a degree below the lowest raised to it, and a gate too long cut to the longest.
pub(crate) fn nearest_step(row: &str, value: &Data, drum: bool) -> Option<Data> {
    let description = described(row);
    let lowest = description.and_then(|description| description.lowest);
    let highest = description.and_then(|description| description.highest);
    let clamped = |whole: i128| {
        let mut nearest = whole;
        if let Some(lowest) = lowest {
            nearest = nearest.max(lowest as i128);
        }
        if let Some(highest) = highest {
            nearest = nearest.min(highest as i128);
        }
        Data::Whole(nearest)
    };
    match check_of(row) {
        StepCheck::Number | StepCheck::Octave => value.as_whole().map(clamped),
        StepCheck::Degree if !drum => {
            value.as_whole().map(|degree| Data::Whole(degree.max(MIN_DEGREE as i128)))
        }
        // An on or off step left empty is off.
        StepCheck::Toggle => value.is_null().then_some(Data::Bool(false)),
        StepCheck::Gate => {
            let longest = Rational::whole(MAX_GATE as i128);
            positive_length(value)
                .ok()
                .filter(|length| *length > longest)
                .map(|_| Data::whole(MAX_GATE))
        }
        _ => None,
    }
}

/// Whether a value is one note letter, A to G, as a drum pattern's Degree row holds.
fn is_note_letter(value: &Data) -> bool {
    value
        .as_str()
        .is_some_and(|letter| letter.chars().count() == 1 && NOTE_LETTERS.contains(letter))
}

/// Whether a value is a list of some of a row's choices, each once.
fn is_chosen_set(row: &str, value: &Data) -> bool {
    let Some(items) = value.as_list() else {
        return false;
    };
    let each_once = items.iter().enumerate().all(|(place, item)| !items[..place].contains(item));
    !items.is_empty() && each_once && items.iter().all(|item| is_a_choice(row, item))
}

/// The problem, where what a step must be does not hold; nothing where it does.
fn unless(holds: bool, problem: String) -> Option<String> {
    if holds {
        None
    } else {
        Some(problem)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The made-up names these tests give what they make.
    mod test_names {
        pub(super) const ABOUT: &str = "about";
        pub(super) const BANANA: &str = "banana";
    }

    /// Each kind of row takes what it may hold and refuses the rest, a drum pattern refusing what needs a chord or scale.
    #[test]
    fn each_row_takes_its_values_and_refuses_the_rest() {
        const EIGHTH: Rational = Rational::from_lowest_terms(1, 8);
        let (third, velocity, too_loud, seventh_chord, second_keyswitch) = (3, 90, 500, 7, 2);
        let taken = [
            (PatternRowWords::DEGREE, Data::Whole(third), false),
            (PatternRowWords::DEGREE, Data::text("C"), true),
            (PatternRowWords::GATE, Data::fraction(EIGHTH), false),
            (PatternRowWords::VELOCITY, Data::Whole(velocity), false),
            (PatternRowWords::CHORD, Data::Whole(seventh_chord), false),
            (
                PatternRowWords::TENSION,
                Data::List(vec![Data::text(file_format::Tension::NINTH)]),
                false,
            ),
            (
                PatternRowWords::KEYSWITCH,
                Data::List(vec![Data::Whole(0), Data::Whole(second_keyswitch)]),
                true,
            ),
            (PatternRowWords::TIE, Data::Bool(true), false),
            (PatternRowWords::AD_NOTE, Data::Whole(-1), false),
            (PatternRowWords::AD_NOTE, Data::Whole(0), true),
            (PatternRowWords::STOP_C3, Data::text("AD"), false),
        ];
        for (row, value, drum) in &taken {
            assert!(check_step(row, value, *drum).is_ok(), "{row} {value:?}");
        }
        let ninth = || Data::text(file_format::Tension::NINTH);
        let refused = [
            (PatternRowWords::DEGREE, Data::text(test_names::BANANA), false),
            (PatternRowWords::DEGREE, Data::Whole(third), true),
            (PatternRowWords::VELOCITY, Data::Whole(too_loud), false),
            (PatternRowWords::CHORD, Data::text("M"), true),
            (PatternRowWords::TENSION, Data::List(vec![ninth(), ninth()]), false),
            (PatternRowWords::TIE, Data::Null, false),
            (PatternRowWords::AD_NOTE, Data::Whole(1), true),
            (PatternRowWords::STOP_C2, Data::text(test_names::ABOUT), false),
        ];
        for (row, value, drum) in &refused {
            assert!(check_step(row, value, *drum).is_err(), "{row} {value:?}");
        }
    }

    /// A step's Chord Scale takes every name a file may write a scale type as, a scale's other names among them, and
    /// refuses a name that is no scale type's.
    #[test]
    fn a_chord_scale_takes_every_name_of_every_scale_type() {
        let on_drums = false;
        for name in ScaleType::file_names() {
            let taken = check_step(PatternRowWords::CHORD_SCALE, &Data::text(&name), on_drums);
            assert!(taken.is_ok(), "{name}: {taken:?}");
        }
        let unknown = Data::text(test_names::BANANA);
        assert!(check_step(PatternRowWords::CHORD_SCALE, &unknown, on_drums).is_err());
    }
}
