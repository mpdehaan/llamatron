// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Keys played together on a MIDI keyboard written at a pattern's step through a scale, as one operation: one key as
//! the step's note, several as the chord the Chord row names, by its root and inversion; a chord the Chord row cannot
//! name as its lowest key alone, saying so.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::word::ClosedSet;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_strings::{messages, named};

use crate::addresses::scope::EditScope;
use crate::commands::operation::{Operation, Target};
use crate::commands::outcome::{Outcome, Status};
use crate::file::constants::file_format::{PatternRowWords, INTERVAL_CHORDS};
use crate::fundamentals::chord_text::{key_degree, key_letter, ChordScale};
use crate::fundamentals::fixed_chords::FIXED_CHORDS;
use crate::objects::pattern::note_edits::{note_sizes, NoteSizes};
use crate::objects::pattern::notes::{self, NoteSpan, StepNote};
use crate::objects::pattern::{Pattern, MAX_STEPS};

/// Keys played together, by their MIDI note numbers, to be written at a step of a pattern in a scale, in the rows view
/// on the step alone, on the piano roll as a note of the Entry size.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayedKeys {
    pub name: String,
    pub step: usize,
    pub keys: Vec<i64>,
    pub scale: Option<ChordScale>,
    pub span: PlayedSpan,
    /// Whether the pattern grows past its last step to hold the step after the note, as continuous step recording
    /// moves onto it.
    pub grows: bool,
}

/// How long a played note is written: as the step it is written on already holds it, or as a note of the Entry size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayedSpan {
    Step,
    Entry,
}

/// A chord keys make: the note number of its root as it is voiced up from the lowest key, its symbol, and how many of
/// its lowest notes are moved up an octave.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PlayedChord {
    root: i64,
    symbol: &'static str,
    inversion: i64,
}

/// A MIDI key, or keys held together, written at a step: the note, or the chord, the keys play.
pub static WRITE_PLAYED_KEYS: Operation = Operation::on_cell(|scope, request, _| {
    let Target::Played(played) = &request.target else { return Ok(Outcome::default()) };
    write_played_keys(scope, played)
});

fn write_played_keys(scope: &mut EditScope<'_>, played: &PlayedKeys) -> Result<Outcome, Refused> {
    let Some(&lowest) = played.keys.iter().min() else { return Ok(Outcome::default()) };
    let is_drum = scope.setlist.pattern(&played.name).is_some_and(Pattern::is_drum);
    let is_chord = played.keys.len() > 1 && !is_drum;
    let chord = is_chord.then(|| played_chord(&played.keys)).flatten();
    let status = (is_chord && chord.is_none())
        .then(|| Status::Told(messages::MSG_CHORD_NOT_RECOGNIZED.to_string()));
    let root = chord.as_ref().map_or(lowest, |chord| chord.root);
    let note = match is_drum {
        true => drum_note(root),
        false => step_note(played.scale.as_ref(), root),
    };
    let (Some(note), Some(sizes)) = (note, note_sizes(scope, &played.name)) else {
        return Ok(Outcome::default());
    };
    let Some(pattern) = scope.setlist.pattern_mut(&played.name) else {
        return Ok(Outcome::default());
    };
    let grown = match played.grows {
        true => grow(pattern, played.step + steps_written(played.span, &sizes))?,
        false => None,
    };
    write_note(pattern, played, note, &sizes)?;
    let symbol = chord.as_ref().map(|chord| Data::text(chord.symbol));
    let inversion = chord.map(|chord| chord.inversion).filter(|inversion| *inversion != 0);
    pattern.set_value(PatternRowWords::CHORD, played.step, symbol)?;
    pattern.set_value(PatternRowWords::INVERSION, played.step, inversion.map(Data::whole))?;
    Ok(Outcome { status: status.or(grown), ..Outcome::default() })
}

/// The steps a played note is written over: one in the rows view, the Entry size's on the piano roll, as a note put
/// there takes them.
fn steps_written(span: PlayedSpan, sizes: &NoteSizes) -> usize {
    match span {
        PlayedSpan::Step => 1,
        PlayedSpan::Entry => notes::round_down_to_steps(sizes.entry, sizes.step),
    }
}

/// The pattern grown so that it holds a step, the one after a note written; held to the most steps a pattern has,
/// saying so where it reaches them (3496 A).
fn grow(pattern: &mut Pattern, step: usize) -> Result<Option<Status>, Refused> {
    let wanted = step as i128 + 1;
    if wanted <= pattern.step_count() {
        return Ok(None);
    }
    pattern.set_steps(wanted.min(i128::from(MAX_STEPS)))?;
    let said = named(messages::MSG_PATTERN_AT_MOST_STEPS, &[(fill::STEPS, MAX_STEPS.into())]);
    Ok((wanted > i128::from(MAX_STEPS)).then_some(Status::Told(said)))
}

/// The note written at the step: its Degree, Accidental and Octave alone in the rows view; on the piano roll a note of
/// the Entry size, as a note put there is.
fn write_note(
    pattern: &mut Pattern,
    played: &PlayedKeys,
    note: StepNote,
    sizes: &NoteSizes,
) -> Result<(), Refused> {
    let step = played.step;
    if played.span == PlayedSpan::Entry {
        let span = NoteSpan { step, length: sizes.entry, step_size: sizes.step };
        return notes::draw_note(pattern, note, &span);
    }
    pattern.set_value(PatternRowWords::DEGREE, step, Some(note.degree))?;
    pattern.set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(note.octave)))?;
    Ok(pattern.set_value(PatternRowWords::ACCIDENTAL, step, note.accidental.map(Data::text))?)
}

/// The note a step holds to sound a key in a scale; none for a key no degree is a half step from.
fn step_note(scale: Option<&ChordScale>, key: i64) -> Option<StepNote> {
    let (degree, octave, sign) = key_degree(scale, key)?;
    Some(StepNote { degree: Data::whole(degree), octave, accidental: sign.map(ClosedSet::word) })
}

/// The note a drum's step holds to sound a key: its letter in the Note row, its sign and its octave (3478).
fn drum_note(key: i64) -> Option<StepNote> {
    let (letter, octave, sign) = key_letter(key)?;
    let degree = Data::text(&letter.to_string());
    Some(StepNote { degree, octave, accidental: sign.map(ClosedSet::word) })
}

/// The chord the Chord row names that keys held together make, its every note held and no other, in any octave: the
/// first the row lists whose root is the lowest key, else the first it lists; voiced up from the lowest key, the notes
/// of its root position below it moved up an octave.
fn played_chord(keys: &[i64]) -> Option<PlayedChord> {
    let class = |key: i64| key.rem_euclid(HALF_STEPS_PER_OCTAVE);
    let classes = sorted_classes(keys.iter().copied());
    let lowest = *keys.iter().min()?;
    let mut found: Vec<PlayedChord> = Vec::new();
    let chords = FIXED_CHORDS.iter().filter(|(symbol, _)| !INTERVAL_CHORDS.contains(symbol));
    for (symbol, steps) in chords {
        let root_position: Vec<i64> = std::iter::once(0).chain(steps.iter().copied()).collect();
        for root in &classes {
            if sorted_classes(root_position.iter().map(|step| root + step)) != classes {
                continue;
            }
            let above_root = class(lowest - root);
            let Some(inversion) = root_position.iter().position(|step| class(*step) == above_root)
            else {
                continue;
            };
            let root = lowest - root_position[inversion];
            found.push(PlayedChord { root, symbol, inversion: inversion as i64 });
        }
    }
    let chosen = found.iter().position(|chord| chord.inversion == 0).unwrap_or(0);
    (!found.is_empty()).then(|| found.swap_remove(chosen))
}

/// The pitch classes of some note numbers, each once, from the lowest.
fn sorted_classes(keys: impl Iterator<Item = i64>) -> Vec<i64> {
    let mut classes: Vec<i64> = keys.map(|key| key.rem_euclid(HALF_STEPS_PER_OCTAVE)).collect();
    classes.sort_unstable();
    classes.dedup();
    classes
}

#[cfg(test)]
mod tests {
    use llamatron_music_theory::constants::scales::ScaleTypeWords;

    use super::*;
    use crate::file::constants::file_format::{Accidental, ChordSymbol};

    /// Keys a step is written from: C, E and G as middle C's octave plays them, and a key of D below them.
    const MIDDLE_C: i64 = 60;
    const E: i64 = 64;
    const G: i64 = 67;
    const D_BELOW: i64 = 50;
    const C_SHARP: i64 = 61;
    /// The octave middle C is written in, and the degrees C and E are of C major.
    const MIDDLE_OCTAVE: i64 = 5;
    const FIRST: i64 = 1;
    const THIRD: i64 = 3;

    /// One key in C major is its degree in its octave; a black key is its degree's sharp or flat (2703 A); in D minor
    /// the root is degree 1.
    #[test]
    fn a_key_is_written_as_its_degree_of_the_scale() {
        let sharp = Some(Accidental::SHARP);
        let c = step_note(None, MIDDLE_C).expect("C is a degree");
        assert_eq!((c.degree, c.octave, c.accidental), (Data::whole(FIRST), MIDDLE_OCTAVE, None));
        let e = step_note(None, E).expect("E is a degree");
        assert_eq!(e.degree, Data::whole(THIRD));
        let c_sharp = step_note(None, C_SHARP).expect("C# is a half step from C");
        assert_eq!((c_sharp.degree, c_sharp.accidental), (Data::whole(FIRST), sharp));
        let d_minor = ChordScale::new("D", ScaleTypeWords::MINOR);
        let d = step_note(d_minor.as_ref(), D_BELOW).expect("D is a degree of D minor");
        assert_eq!(d.degree, Data::whole(FIRST));
    }

    /// C, E and G are C major in root position; E, G and C above are its first inversion, voiced from E; D, E and G
    /// are no chord the Chord row names.
    #[test]
    fn keys_held_together_are_the_chord_they_make() {
        let root = played_chord(&[MIDDLE_C, E, G]).expect("a major triad");
        assert_eq!(root, PlayedChord { root: MIDDLE_C, symbol: ChordSymbol::MAJOR, inversion: 0 });
        let octave = 12;
        let first = played_chord(&[E, G, MIDDLE_C + octave]).expect("a major triad");
        assert_eq!(first, PlayedChord { root: MIDDLE_C, symbol: ChordSymbol::MAJOR, inversion: 1 });
        assert_eq!(played_chord(&[D_BELOW + octave, E, G]), None);
    }
}
