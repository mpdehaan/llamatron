// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Chords generator's progression as a row of chords, each a degree with its accidental, quality, tensions, borrowed
//! scale and inversion: read from its six settings and written back to them, each part of a chord stepped, typed and
//! cleared as its editor edits it, and each chord's numeral, name and summary in the song's scale.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::setting::Setting;
use llamatron_music_theory::numeral::ROMAN_NUMERALS;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format::{
    ChordQualityWords, PatternRowWords, TENSIONS as TENSION_NAMES,
};
use crate::fundamentals::chord_text::{borrowed, own_half_steps, ChordInWords, ChordScale};
use crate::fundamentals::numerals::triad_quality;
use crate::kinds::checked::CheckedDataKind;
use crate::objects::choices::accidental_sign::accidental_mark;
use crate::objects::choices::chord_quality::quality_mark;
use crate::objects::generators::chords::{
    ACCIDENTALS, ACCIDENTAL_VALUES, INVERSIONS, INVERSION_VALUES, MAX_PROGRESSION_DEGREE,
    MAX_PROGRESSION_INVERSION, MIN_PROGRESSION_DEGREE, PROGRESSION, QUALITIES, QUALITY_VALUES,
    SCALES, SCALE_VALUES, TENSIONS,
};
use crate::objects::pattern::rows::{plain_data, Plain};
use crate::objects::song;

pub const MSG_CHORD_ROW_LABEL: &str = "Chord";
pub const MSG_DEGREE_ROW_LABEL: &str = "Degree";
pub const MSG_NAME_ROW_LABEL: &str = "Name";
pub const MSG_CHORDS_NOTE: &str = "each chord moves the clip from chord I, in the song's scale";
pub const MSG_RESTING_CHORD: &str = "chord {chord}";

/// The degree a progression plays where it names no chord.
const FIRST_DEGREE: i64 = 1;
/// The degree a chord built on with its own notes stands on where it names an accidental and no quality: its root's.
const FIGURE_DEGREE: i64 = 1;
/// The inversion a typed 0 stands for: none.
const NO_INVERSION: i64 = 0;

/// A chord of a progression: the scale degree it stands on, and the accidental, quality, tensions, scale borrowed
/// from and inversion it names, each none where it names none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressionChord {
    pub degree: i64,
    pub accidental: Option<String>,
    pub quality: Option<String>,
    pub tensions: Vec<String>,
    pub scale: Option<String>,
    pub inversion: Option<i64>,
}

/// A chord put into a progression: the first degree, naming nothing.
pub const NEW_CHORD: ProgressionChord = ProgressionChord {
    degree: MIN_PROGRESSION_DEGREE,
    accidental: None,
    quality: None,
    tensions: Vec::new(),
    scale: None,
    inversion: None,
};

/// A part of a progression's chords, a line of its editor in order: the degree, the accidental, the quality, the
/// tensions, the scale borrowed from and the inversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordPart {
    Degree,
    Accidental,
    Quality,
    Tensions,
    Scale,
    Inversion,
}

impl ChordPart {
    /// Every part, in the order its editor's lines show them.
    pub const ALL: [ChordPart; 6] = [
        ChordPart::Degree,
        ChordPart::Accidental,
        ChordPart::Quality,
        ChordPart::Tensions,
        ChordPart::Scale,
        ChordPart::Inversion,
    ];

    /// The part on a line of the editor, by its place from 0; none past the last.
    pub fn on_line(line: usize) -> Option<ChordPart> {
        ChordPart::ALL.get(line).copied()
    }

    /// The word of a pattern's row holding the same part of a chord, whose keys, clicks and shown values the part's
    /// line takes.
    pub fn pattern_row(self) -> &'static str {
        match self {
            ChordPart::Degree => PatternRowWords::DEGREE,
            ChordPart::Accidental => PatternRowWords::ACCIDENTAL,
            ChordPart::Quality => PatternRowWords::CHORD,
            ChordPart::Tensions => PatternRowWords::TENSION,
            ChordPart::Scale => PatternRowWords::CHORD_SCALE,
            ChordPart::Inversion => PatternRowWords::INVERSION,
        }
    }

    /// The values a part is chosen among in the list under its cell, in the order they step: the accidentals and the
    /// inversions; none for a part typed or chosen in the Chord dialog.
    pub fn choices(self) -> Vec<Data> {
        match self {
            ChordPart::Accidental => values_of(ACCIDENTAL_VALUES),
            ChordPart::Inversion => values_of(INVERSION_VALUES),
            _ => Vec::new(),
        }
    }

    /// The label of the part's line.
    pub fn label(self) -> &'static str {
        match self {
            ChordPart::Degree => MSG_DEGREE_ROW_LABEL,
            ChordPart::Accidental => ACCIDENTALS.label(),
            ChordPart::Quality => QUALITIES.label(),
            ChordPart::Tensions => TENSIONS.label(),
            ChordPart::Scale => SCALES.label(),
            ChordPart::Inversion => INVERSIONS.label(),
        }
    }

    /// Whether stepping the part past its last choice goes round to its first: the accidental and the inversion,
    /// short cycles, do; the other parts stop.
    fn wraps(self) -> bool {
        matches!(self, ChordPart::Accidental | ChordPart::Inversion)
    }
}

/// A progression's chords as its settings hold them, each setting's data read through what reads it; the first degree
/// alone where it names none.
pub fn progression_of(
    own: impl Fn(&'static Setting<CheckedDataKind>) -> Option<Data>,
) -> Vec<ProgressionChord> {
    let written = own(&PROGRESSION).unwrap_or(Data::Null);
    let mut degrees: Vec<i64> = written
        .as_list()
        .unwrap_or(&[])
        .iter()
        .filter_map(Data::as_whole)
        .map(|degree| degree as i64)
        .collect();
    if degrees.is_empty() {
        degrees.push(FIRST_DEGREE);
    }
    let row = |setting: &'static Setting<CheckedDataKind>| {
        let written = own(setting).unwrap_or(Data::Null);
        let values = written.as_list().unwrap_or(&[]).to_vec();
        move |place: usize| values.get(place).filter(|value| !value.is_null()).cloned()
    };
    let (accidentals, qualities, tensions) = (row(&ACCIDENTALS), row(&QUALITIES), row(&TENSIONS));
    let (scales, inversions) = (row(&SCALES), row(&INVERSIONS));
    let text = |value: Option<Data>| value.as_ref().map(Data::as_written);
    let names = |value: Data| value.as_list().unwrap_or(&[]).iter().map(Data::as_written).collect();
    degrees
        .into_iter()
        .enumerate()
        .map(|(place, degree)| ProgressionChord {
            degree,
            accidental: accidentals(place).and_then(|value| value.as_str().map(str::to_string)),
            quality: text(qualities(place)),
            tensions: tensions(place).map(names).unwrap_or_default(),
            scale: text(scales(place)),
            inversion: inversions(place).and_then(|value| value.as_i64()),
        })
        .collect()
}

/// A progression's chords as its six settings write them: the degrees, and each row with a value for each chord,
/// nothing for a chord the row leaves out, the row left out where no chord names anything.
pub fn written(
    chords: &[ProgressionChord],
) -> [(&'static Setting<CheckedDataKind>, Option<Data>); ChordPart::ALL.len()] {
    let row = |value: &dyn Fn(&ProgressionChord) -> Option<Data>| {
        let values: Vec<Option<Data>> = chords.iter().map(value).collect();
        let is_named = values.iter().any(Option::is_some);
        let values = values.into_iter().map(|each| each.unwrap_or(Data::Null));
        is_named.then(|| Data::List(values.collect()))
    };
    let text = |text: &Option<String>| text.as_deref().map(Data::text);
    let degrees = chords.iter().map(|chord| Data::whole(chord.degree)).collect();
    [
        (&PROGRESSION, Some(Data::List(degrees))),
        (&ACCIDENTALS, row(&|chord| text(&chord.accidental))),
        (&INVERSIONS, row(&|chord| chord.inversion.map(Data::whole))),
        (&SCALES, row(&|chord| text(&chord.scale))),
        (&QUALITIES, row(&|chord| text(&chord.quality))),
        (&TENSIONS, row(&|chord| tension_names(&chord.tensions))),
    ]
}

/// A chord's tensions as the file writes them, a list of names; none for a chord with none.
fn tension_names(tensions: &[String]) -> Option<Data> {
    let names = tensions.iter().map(|tension| Data::text(tension));
    (!tensions.is_empty()).then(|| Data::List(names.collect()))
}

/// The value a number of choices on from the current among a part's choices, none first: round to the start past
/// either end where the part wraps, else held at the end.
fn stepped_choice(choices: &[Data], current: Option<&Data>, by: i64, wraps: bool) -> Option<Data> {
    let length = choices.len() as i64 + 1;
    let at = current.and_then(|current| choices.iter().position(|choice| choice == current));
    let position = at.map_or(0, |index| index as i64 + 1);
    let index = if wraps {
        (position + by).rem_euclid(length)
    } else {
        (position + by).clamp(0, length - 1)
    };
    (index > 0).then(|| choices[(index - 1) as usize].clone())
}

/// The qualities a chord of a progression may name, in the order they step and are offered.
pub fn qualities() -> Vec<&'static str> {
    let text = |plain: &Plain| match plain {
        Plain::Text(text) => Some(*text),
        _ => None,
    };
    QUALITY_VALUES.iter().filter_map(text).collect()
}

/// A table of allowed values as data.
fn values_of(plains: &[Plain]) -> Vec<Data> {
    plains.iter().map(plain_data).collect()
}

impl ProgressionChord {
    /// The chord with a part stepped a number of choices on: its degree held within the degrees, any other part
    /// through its choices after none.
    pub fn stepped(&self, part: ChordPart, by: i64) -> ProgressionChord {
        let mut chord = self.clone();
        let step = |plains: &[Plain], current: Option<Data>| {
            stepped_choice(&values_of(plains), current.as_ref(), by, part.wraps())
        };
        let text = |value: Option<Data>| value.as_ref().and_then(Data::as_str).map(str::to_string);
        match part {
            ChordPart::Degree => {
                chord.degree =
                    (chord.degree + by).clamp(MIN_PROGRESSION_DEGREE, MAX_PROGRESSION_DEGREE);
            }
            ChordPart::Accidental => {
                chord.accidental = text(step(ACCIDENTAL_VALUES, chord.accidental.map(Data::Text)));
            }
            ChordPart::Quality => {
                chord.quality = text(step(QUALITY_VALUES, chord.quality.map(Data::Text)));
            }
            ChordPart::Scale => {
                chord.scale = text(step(SCALE_VALUES, chord.scale.map(Data::Text)));
            }
            ChordPart::Inversion => {
                let current = chord.inversion.map(Data::whole);
                chord.inversion = step(INVERSION_VALUES, current).and_then(|value| value.as_i64());
            }
            ChordPart::Tensions => {
                let names: Vec<Data> =
                    TENSION_NAMES.iter().map(|(name, _)| Data::text(name)).collect();
                let one = match chord.tensions.as_slice() {
                    [one] => Some(Data::text(one)),
                    _ => None,
                };
                let stepped = stepped_choice(&names, one.as_ref(), by, part.wraps());
                chord.tensions = text(stepped).into_iter().collect();
            }
        }
        chord
    }

    /// The chord with a part typed or cleared: a degree or an inversion typed where the number is one it takes, an
    /// inversion of 0 none; a part cleared by none, a degree never.
    pub fn set(&self, part: ChordPart, number: Option<i64>) -> ProgressionChord {
        let mut chord = self.clone();
        let degrees = MIN_PROGRESSION_DEGREE..=MAX_PROGRESSION_DEGREE;
        match (part, number) {
            (ChordPart::Degree, Some(degree)) if degrees.contains(&degree) => chord.degree = degree,
            (ChordPart::Inversion, Some(inversion))
                if (NO_INVERSION..=MAX_PROGRESSION_INVERSION).contains(&inversion) =>
            {
                chord.inversion = (inversion != NO_INVERSION).then_some(inversion);
            }
            (ChordPart::Accidental, None) => chord.accidental = None,
            (ChordPart::Quality, None) => chord.quality = None,
            (ChordPart::Tensions, None) => chord.tensions.clear(),
            (ChordPart::Scale, None) => chord.scale = None,
            (ChordPart::Inversion, None) => chord.inversion = None,
            _ => {}
        }
        chord
    }

    /// The place among a part's choices of the value the chord names, none first, so that none is 0.
    pub fn choice_place(&self, part: ChordPart) -> usize {
        let held = match part {
            ChordPart::Accidental => self.accidental.as_deref().map(Data::text),
            ChordPart::Inversion => self.inversion.map(Data::whole),
            _ => None,
        };
        let at = held.and_then(|held| part.choices().iter().position(|choice| *choice == held));
        at.map_or(0, |at| at + 1)
    }

    /// The chord with a part set to the choice at a place among its choices, none first; the chord as it is for a
    /// place past them.
    pub fn chosen(&self, part: ChordPart, place: usize) -> ProgressionChord {
        let choices = part.choices();
        let choice = match place.checked_sub(1) {
            None => None,
            Some(at) if at < choices.len() => choices.get(at),
            Some(_) => return self.clone(),
        };
        let mut chord = self.clone();
        match part {
            ChordPart::Accidental => {
                chord.accidental = choice.and_then(Data::as_str).map(str::to_string);
            }
            ChordPart::Inversion => chord.inversion = choice.and_then(Data::as_i64),
            _ => {}
        }
        chord
    }
}

/// A progression's chords with the scale of the song they play in, which their numerals and names are spelled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldProgression {
    pub chords: Vec<ProgressionChord>,
    pub scale: Option<ChordScale>,
}

impl HeldProgression {
    /// The chords with the scale of the song a scope is on, none where it names no scale chords are spelled in.
    pub fn new(chords: Vec<ProgressionChord>, scope: ReadScope<'_>) -> HeldProgression {
        let name = scope.song().own(&song::SCALE);
        let scale = name.and_then(|name| scope.setlist().named_scale(&name)?.chord_scale());
        HeldProgression { chords, scale }
    }

    /// A chord in words; none past the progression's end.
    pub fn in_words(&self, index: usize) -> Option<ChordInWords> {
        let chord = self.chords.get(index)?;
        Some(ChordInWords {
            scale: self.scale.clone(),
            degree: chord.degree,
            accidental: chord.accidental.clone(),
            kind: chord.scale.clone(),
            symbol: chord.quality.clone(),
            tensions: chord.tensions.clone(),
            own_degree: own_degree(chord),
            single_note: false,
            doubling: None,
        })
    }

    /// A chord's Roman numeral: its accidental, its degree in lower case where its third is minor, marked where it
    /// is diminished or augmented; nothing past the progression's end.
    pub fn numeral(&self, index: usize) -> String {
        let Some(chord) = self.chords.get(index) else { return String::new() };
        let drawn_from = borrowed(self.scale.as_ref(), chord.scale.as_deref());
        let own = own_half_steps(
            drawn_from.as_ref(),
            chord.degree,
            chord.quality.as_deref(),
            own_degree(chord),
        );
        let place = (chord.degree - 1).rem_euclid(ROMAN_NUMERALS.len() as i64) as usize;
        let third = own.first().copied().unwrap_or_default();
        let quality = triad_quality(third, own.get(1).copied().unwrap_or_default());
        let mut numeral = ROMAN_NUMERALS[place].to_string();
        if quality == ChordQualityWords::MINOR || quality == ChordQualityWords::DIMINISHED {
            numeral = numeral.to_lowercase();
        }
        let accidental = accidental_mark(chord.accidental.as_deref());
        format!("{accidental}{numeral}{}", quality_mark(quality))
    }

    /// A chord's name in the song's scale; nothing past the progression's end.
    pub fn name(&self, index: usize) -> String {
        self.in_words(index).map(|words| words.name()).unwrap_or_default()
    }

    /// A chord in one line after its number: the chord on its degree, its notes and, where it borrows a scale, its
    /// name in the song's; nothing where no scale is known or past the progression's end.
    pub fn summary(&self, index: usize) -> String {
        let place = named(MSG_RESTING_CHORD, &[(fill::CHORD, (index + 1).into())]);
        self.in_words(index).map(|words| words.summary(&place)).unwrap_or_default()
    }
}

/// The degree a chord's own notes are built on where it names an accidental and no quality, its root's; none for
/// any other.
fn own_degree(chord: &ProgressionChord) -> Option<i64> {
    (chord.accidental.is_some() && chord.quality.is_none()).then_some(FIGURE_DEGREE)
}

#[cfg(test)]
mod tests {
    use llamatron_music_theory::constants::scales::ScaleTypeWords;

    use super::*;
    use crate::file::constants::file_format::{Accidental, ChordSymbol};

    /// A quality, a tension, a scale, an inversion and three degrees the tests write.
    const QUALITY: &str = ChordSymbol::MINOR7;
    const TENSION: &str = "9";
    const OTHER_TENSION: &str = "11";
    const SCALE: &str = ScaleTypeWords::DORIAN;
    const INVERSION: i64 = 1;
    const SECOND: i64 = 2;
    const THIRD: i64 = 3;
    const FOURTH: i64 = 4;
    const FIRST: i64 = 1;

    fn chord(degree: i64) -> ProgressionChord {
        ProgressionChord { degree, ..NEW_CHORD }
    }

    #[test]
    fn a_progression_reads_back_as_it_was_written() {
        let chords = vec![
            ProgressionChord {
                quality: Some(QUALITY.to_string()),
                tensions: vec![TENSION.to_string()],
                ..chord(SECOND)
            },
            ProgressionChord {
                accidental: Some(Accidental::FLAT.to_string()),
                ..chord(MAX_PROGRESSION_DEGREE)
            },
            ProgressionChord {
                inversion: Some(INVERSION),
                scale: Some(SCALE.to_string()),
                ..chord(FOURTH)
            },
        ];
        let written = written(&chords);
        let own = |setting: &'static Setting<CheckedDataKind>| {
            let found = written.iter().find(|(each, _)| each.id() == setting.id());
            found.and_then(|(_, value)| value.clone())
        };
        assert_eq!(progression_of(own), chords);
    }

    #[test]
    fn a_progression_naming_nothing_writes_its_rows_left_out_and_reads_the_first_degree() {
        let written = written(&[chord(THIRD)]);
        assert!(written.iter().skip(1).all(|(_, value)| value.is_none()));
        assert_eq!(progression_of(|_| None), vec![chord(FIRST_DEGREE)]);
    }

    #[test]
    fn a_degree_steps_within_the_degrees_and_types_only_a_degree() {
        let top = chord(MAX_PROGRESSION_DEGREE);
        assert_eq!(top.stepped(ChordPart::Degree, 1).degree, MAX_PROGRESSION_DEGREE, "held");
        assert_eq!(chord(THIRD).stepped(ChordPart::Degree, -1).degree, SECOND);
        assert_eq!(chord(FIRST).set(ChordPart::Degree, Some(FOURTH)).degree, FOURTH);
        let past = MAX_PROGRESSION_DEGREE + 1;
        let first = chord(FIRST);
        assert_eq!(first.set(ChordPart::Degree, Some(past)), first, "no such degree");
        assert_eq!(first.set(ChordPart::Degree, None), first, "a degree is never cleared");
    }

    #[test]
    fn an_accidental_and_an_inversion_go_round_and_the_others_stop() {
        let flat = chord(1).stepped(ChordPart::Accidental, -1);
        assert_eq!(flat.accidental.as_deref(), Some(Accidental::FLAT), "round from none");
        let past = chord(1).stepped(ChordPart::Inversion, MAX_PROGRESSION_INVERSION + 1);
        assert_eq!(past.inversion, None, "round to none");
        assert_eq!(chord(1).stepped(ChordPart::Quality, -1).quality, None, "stops at none");
        let first = chord(1).stepped(ChordPart::Quality, 1).quality;
        assert_eq!(first.as_deref(), QUALITY_VALUES.first().and_then(plain_text));
    }

    fn plain_text(plain: &Plain) -> Option<&'static str> {
        match plain {
            Plain::Text(text) => Some(text),
            _ => None,
        }
    }

    #[test]
    fn a_tension_steps_as_one_and_every_part_but_the_degree_clears() {
        let one = chord(1).stepped(ChordPart::Tensions, 1);
        assert_eq!(one.tensions, vec![TENSION_NAMES[0].0.to_string()]);
        let full = ProgressionChord {
            accidental: Some(Accidental::SHARP.to_string()),
            quality: Some(QUALITY.to_string()),
            tensions: vec![TENSION.to_string(), OTHER_TENSION.to_string()],
            scale: Some(SCALE.to_string()),
            inversion: Some(MAX_PROGRESSION_INVERSION),
            ..chord(FOURTH)
        };
        let cleared = ChordPart::ALL.iter().fold(full, |chord, part| chord.set(*part, None));
        assert_eq!(cleared, chord(FOURTH));
        assert_eq!(chord(1).set(ChordPart::Inversion, Some(NO_INVERSION)).inversion, None);
    }
}
