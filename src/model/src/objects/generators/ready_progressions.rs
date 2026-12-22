// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The named progressions a Chords generator offers, in their groups, and Pick progression, which writes one over its progression,
//! each numeral matched to the song's scale.

use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_music_theory::numeral::{KeyScale, ROMAN_NUMERALS};
use llamatron_strings::labels::ProgressionGroupLabel;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, ChoiceRow, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format::Accidental;
use crate::fundamentals::chord_text::scale_shape;
use crate::objects::choices::accidental_sign::AccidentalSign;
use crate::objects::generators::progression::{
    progression_of, written, HeldProgression, ProgressionChord, NEW_CHORD,
};

pub const MSG_PROGRESSIONS_TITLE: &str = "Progressions";
pub const MSG_NUMERALS_SEPARATOR: &str = "–";
pub const MSG_POP_PROGRESSION: &str = "Pop";
pub const MSG_FIFTIES_PROGRESSION: &str = "Fifties";
pub const MSG_SAD_POP_PROGRESSION: &str = "Sad pop";
pub const MSG_EPIC_PROGRESSION: &str = "Epic";
pub const MSG_HOPEFUL_PROGRESSION: &str = "Hopeful";
pub const MSG_ROCK_PROGRESSION: &str = "Rock";
pub const MSG_MIXOLYDIAN_ROCK_PROGRESSION: &str = "Mixolydian rock";
pub const MSG_POWER_BALLAD_PROGRESSION: &str = "Power ballad";
pub const MSG_GRUNGE_PROGRESSION: &str = "Grunge";
pub const MSG_PUNK_PROGRESSION: &str = "Punk";
pub const MSG_ROYAL_ROAD_PROGRESSION: &str = "Royal road";
pub const MSG_HIP_HOP_LOOP_PROGRESSION: &str = "Hip hop loop";
pub const MSG_TWELVE_BAR_BLUES_PROGRESSION: &str = "Twelve-bar blues";
pub const MSG_QUICK_CHANGE_BLUES_PROGRESSION: &str = "Quick-change blues";
pub const MSG_EIGHT_BAR_BLUES_PROGRESSION: &str = "Eight-bar blues";
pub const MSG_JAZZ_TURNAROUND_PROGRESSION: &str = "Jazz turnaround";
pub const MSG_LONG_TURNAROUND_PROGRESSION: &str = "Long turnaround";
pub const MSG_CIRCLE_OF_FIFTHS_PROGRESSION: &str = "Circle of fifths";
pub const MSG_RHYTHM_CHANGES_PROGRESSION: &str = "Rhythm changes";
pub const MSG_FOLK_PROGRESSION: &str = "Folk, country";
pub const MSG_GOSPEL_PROGRESSION: &str = "Gospel";
pub const MSG_PACHELBEL_PROGRESSION: &str = "Pachelbel";
pub const MSG_ANDALUSIAN_PROGRESSION: &str = "Andalusian";
pub const MSG_MINOR_PROGRESSION: &str = "Minor";

/// The numerals' separator in the file's spelling of a named progression.
const NUMERALS_WRITTEN_SEPARATOR: char = ' ';

/// Pick progression, on a Chords generator's progression editor: a choice of the named progressions by name, each
/// with its numerals, the one chosen written over the progression as one undo step, each numeral matched to the
/// song's scale and naming nothing else.
pub static READY_PROGRESSION: Operation = Operation::asks_once(
    ActionTitle::PICK_PROGRESSION,
    ready_progression_prompt,
    Change::Edit(write_ready_progression),
);

/// A named progression: its name, and its chords as numerals written against a major key, a flat before a numeral
/// whose root is not the key's, in lower case where the chord is minor.
#[derive(Clone, Copy, Debug)]
pub struct ReadyProgression {
    pub shown: &'static str,
    pub numerals: &'static str,
}

/// The groups the named progressions stand in, each a tab of the choice, in the order they stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressionGroup {
    PopAndRock,
    BluesJazzFolkAndMore,
}

impl ProgressionGroup {
    /// Every group, in the order they stand.
    pub const ALL: [ProgressionGroup; 2] =
        [ProgressionGroup::PopAndRock, ProgressionGroup::BluesJazzFolkAndMore];

    /// The group's title.
    pub fn label(self) -> &'static str {
        match self {
            ProgressionGroup::PopAndRock => ProgressionGroupLabel::POP_AND_ROCK,
            ProgressionGroup::BluesJazzFolkAndMore => {
                ProgressionGroupLabel::BLUES_JAZZ_FOLK_AND_MORE
            }
        }
    }

    /// The group's named progressions, in the order the choice lists them.
    pub fn progressions(self) -> &'static [ReadyProgression] {
        match self {
            ProgressionGroup::PopAndRock => POP_AND_ROCK_PROGRESSIONS,
            ProgressionGroup::BluesJazzFolkAndMore => BLUES_JAZZ_FOLK_AND_MORE_PROGRESSIONS,
        }
    }
}

/// The named progressions of pop and rock.
static POP_AND_ROCK_PROGRESSIONS: &[ReadyProgression] = &[
    ReadyProgression { shown: MSG_POP_PROGRESSION, numerals: "I V vi IV" },
    ReadyProgression { shown: MSG_FIFTIES_PROGRESSION, numerals: "I vi IV V" },
    ReadyProgression { shown: MSG_SAD_POP_PROGRESSION, numerals: "vi IV I V" },
    ReadyProgression { shown: MSG_EPIC_PROGRESSION, numerals: "vi IV I V" },
    ReadyProgression { shown: MSG_HOPEFUL_PROGRESSION, numerals: "I IV vi V" },
    ReadyProgression { shown: MSG_ROCK_PROGRESSION, numerals: "I bVII IV" },
    ReadyProgression { shown: MSG_MIXOLYDIAN_ROCK_PROGRESSION, numerals: "I bVII IV I" },
    ReadyProgression { shown: MSG_POWER_BALLAD_PROGRESSION, numerals: "I V vi iii IV" },
    ReadyProgression { shown: MSG_GRUNGE_PROGRESSION, numerals: "i bVI bIII bVII" },
    ReadyProgression { shown: MSG_PUNK_PROGRESSION, numerals: "I IV V" },
    ReadyProgression { shown: MSG_ROYAL_ROAD_PROGRESSION, numerals: "IV V iii vi" },
    ReadyProgression { shown: MSG_HIP_HOP_LOOP_PROGRESSION, numerals: "i bVI" },
];

/// The named progressions of blues, jazz, folk and more.
static BLUES_JAZZ_FOLK_AND_MORE_PROGRESSIONS: &[ReadyProgression] = &[
    ReadyProgression {
        shown: MSG_TWELVE_BAR_BLUES_PROGRESSION,
        numerals: "I I I I IV IV I I V IV I V",
    },
    ReadyProgression {
        shown: MSG_QUICK_CHANGE_BLUES_PROGRESSION,
        numerals: "I IV I I IV IV I I V IV I V",
    },
    ReadyProgression { shown: MSG_EIGHT_BAR_BLUES_PROGRESSION, numerals: "I V IV IV I V I V" },
    ReadyProgression { shown: MSG_JAZZ_TURNAROUND_PROGRESSION, numerals: "ii V I" },
    ReadyProgression { shown: MSG_LONG_TURNAROUND_PROGRESSION, numerals: "I vi ii V" },
    ReadyProgression { shown: MSG_CIRCLE_OF_FIFTHS_PROGRESSION, numerals: "vi ii V I" },
    ReadyProgression { shown: MSG_RHYTHM_CHANGES_PROGRESSION, numerals: "I vi ii V I vi ii V" },
    ReadyProgression { shown: MSG_FOLK_PROGRESSION, numerals: "I IV V I" },
    ReadyProgression { shown: MSG_GOSPEL_PROGRESSION, numerals: "I IV I V" },
    ReadyProgression { shown: MSG_PACHELBEL_PROGRESSION, numerals: "I V vi iii IV I IV V" },
    ReadyProgression { shown: MSG_ANDALUSIAN_PROGRESSION, numerals: "i bVII bVI V" },
    ReadyProgression { shown: MSG_MINOR_PROGRESSION, numerals: "i iv v i" },
];

impl ReadyProgression {
    /// The named progression of a name, in whichever group it stands; none for a name no progression has.
    pub fn named(shown: &str) -> Option<&'static ReadyProgression> {
        let mut every = ProgressionGroup::ALL.into_iter().flat_map(ProgressionGroup::progressions);
        every.find(|ready| ready.shown == shown)
    }

    /// Its numerals as shown: each flat by its sign, joined by the separator.
    pub fn shown_numerals(&self) -> String {
        let flat = AccidentalSign::Flat.shown_name();
        let shown: Vec<String> = self
            .numerals
            .split(NUMERALS_WRITTEN_SEPARATOR)
            .map(|numeral| match numeral.strip_prefix(Accidental::FLAT) {
                Some(rest) => format!("{flat}{rest}"),
                None => numeral.to_string(),
            })
            .collect();
        shown.join(MSG_NUMERALS_SEPARATOR)
    }

    /// Its chords matched to a scale's shape, naming only a degree and an accidental: a root in the scale its degree,
    /// one not in it the flat of the degree a half step above, else the sharp of the nearest degree below.
    pub fn chords_in(&self, shape: &[i64]) -> Vec<ProgressionChord> {
        let numerals = self.numerals.split(NUMERALS_WRITTEN_SEPARATOR);
        numerals.map(|numeral| chord_in(shape, numeral_half_steps(numeral))).collect()
    }
}

/// The half steps a numeral's root stands above a major key's, a flat a half step lower.
fn numeral_half_steps(numeral: &str) -> i64 {
    let (shift, bare) = match numeral.strip_prefix(Accidental::FLAT) {
        Some(rest) => (-1, rest),
        None => (0, numeral),
    };
    let upper = bare.to_uppercase();
    let place = ROMAN_NUMERALS.iter().position(|each| *each == upper).unwrap_or(0);
    KeyScale::Major.shape()[place] + shift
}

/// The chord on a root a number of half steps above a scale's, matched to the scale's shape.
fn chord_in(shape: &[i64], half_steps: i64) -> ProgressionChord {
    let within = half_steps.rem_euclid(HALF_STEPS_PER_OCTAVE);
    let degree = |place: usize| place as i64 + 1;
    let (place, accidental) = if let Some(place) = shape.iter().position(|step| *step == within) {
        (place, None)
    } else if let Some(place) = shape.iter().position(|step| *step == within + 1) {
        (place, Some(Accidental::FLAT))
    } else {
        let below = shape.iter().rposition(|step| *step < within).unwrap_or(0);
        (below, Some(Accidental::SHARP))
    };
    ProgressionChord {
        degree: degree(place),
        accidental: accidental.map(str::to_string),
        ..NEW_CHORD
    }
}

/// The named progressions by name with their numerals, in a tab for each group, the cursor on the first.
fn ready_progression_prompt(
    _scope: ReadScope<'_>,
    target: &Target,
) -> Result<Option<Dialog>, Refused> {
    let Target::Edited(_) = target else { return Ok(None) };
    let rows = |group: ProgressionGroup| {
        let rows = group.progressions().iter().map(|ready| {
            ChoiceRow::new(
                vec![ready.shown.to_string(), ready.shown_numerals()],
                Answer::Word(ready.shown),
            )
        });
        (group.label(), rows.collect())
    };
    let tabs = ProgressionGroup::ALL.into_iter().map(rows).collect();
    Ok(Some(Dialog::choice_in_tabs(MSG_PROGRESSIONS_TITLE, tabs)))
}

/// The named progression chosen written over the edited progression, matched to the song's scale.
fn write_ready_progression(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let chosen = match request.answers.as_slice() {
        [Answer::Word(shown)] => ReadyProgression::named(shown),
        _ => None,
    };
    let (Some(ready), Some(rows), Some(read)) = (chosen, request.target.rows(), scope.read_scope())
    else {
        return Ok(Outcome::default());
    };
    let held = HeldProgression::new(progression_of(|setting| rows.data(read, setting)), read);
    let chords = ready.chords_in(&scale_shape(held.scale.as_ref()));
    for (setting, value) in written(&chords) {
        rows.write_data(scope, setting, value)?;
    }
    Ok(Outcome::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The degrees of a key the tests' progressions fall on.
    const FIRST: i64 = 1;
    const THIRD: i64 = 3;
    const FOURTH: i64 = 4;
    const SIXTH: i64 = 6;
    const SEVENTH: i64 = 7;

    /// The named progression of a name.
    fn named_progression(shown: &str) -> &'static ReadyProgression {
        ReadyProgression::named(shown).expect("a named progression")
    }

    fn degrees_and_accidentals(chords: &[ProgressionChord]) -> Vec<(i64, Option<&str>)> {
        chords.iter().map(|chord| (chord.degree, chord.accidental.as_deref())).collect()
    }

    #[test]
    fn a_named_progression_in_a_major_key_takes_its_numerals_degrees() {
        let chords = named_progression(MSG_ROCK_PROGRESSION).chords_in(KeyScale::Major.shape());
        let flat = Some(Accidental::FLAT);
        let expected = vec![(FIRST, None), (SEVENTH, flat), (FOURTH, None)];
        assert_eq!(degrees_and_accidentals(&chords), expected);
    }

    #[test]
    fn a_named_progressions_borrowed_chords_fall_on_a_minor_keys_own_degrees() {
        let chords = named_progression(MSG_GRUNGE_PROGRESSION).chords_in(KeyScale::Minor.shape());
        let expected = vec![(FIRST, None), (SIXTH, None), (THIRD, None), (SEVENTH, None)];
        assert_eq!(degrees_and_accidentals(&chords), expected);
    }

    #[test]
    fn a_named_progressions_numerals_show_their_flats_by_sign() {
        let rock = ReadyProgression { shown: MSG_ROCK_PROGRESSION, numerals: "I bVII IV" };
        let flat = AccidentalSign::Flat.shown_name();
        let separator = MSG_NUMERALS_SEPARATOR;
        assert_eq!(rock.shown_numerals(), format!("I{separator}{flat}VII{separator}IV"));
    }
}
