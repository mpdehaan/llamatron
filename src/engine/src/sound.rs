// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a clip plays, as the render makes it: a rest, a note, a chord,
//! a degree, a sound held past its place, or a phrase of sounds played one after another from a held place. Every sound has
//! a length, the time until the next position of the clip starts, exact, or none for one that takes the clip's note length.
//! A chord's length is its longest note's.

use llamatron_math::{Number, Rational};
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_model::values::note::{semitones_above_c, Expression, Note, Spelling};
use llamatron_model::values::tables::note::{
    NoteName, FLAT_NAMES, FLAT_SIGN, NOTE_NAMES, SHARP_NAMES,
};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

/// A note that would leave the MIDI range or the octaves, an error a caller may catch.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NoteRangeError(pub String);

/// The finest a float length is taken to: the nearest millionth of a whole note.
pub(crate) const FINEST_LENGTH: i128 = 1_000_000;

/// A number as an exact length: a rational or whole number as it is, a float, or a rational finer than a millionth, as the
/// nearest length no finer than FINEST_LENGTH, so that three twelfths make a quarter.
pub(crate) fn exact_length(value: Number) -> Rational {
    match value {
        Number::Exact(rational) if rational.denominator() <= FINEST_LENGTH => rational,
        Number::Whole(whole) => Rational::whole(whole),
        other => other.to_rational().limit_denominator(FINEST_LENGTH),
    }
}

/// A note's own parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteSound {
    pub(crate) length: Option<Rational>,
    pub midi: i64,
    pub(crate) velocity: Option<i64>,
    pub(crate) glide: bool,
    pub(crate) name: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Playable {
    Rest(Rational),
    Note(NoteSound),
    Chord { length: Option<Rational>, notes: Vec<NoteSound> },
    Degree { length: Option<Rational>, number: i64, octave: i64, scale_notes: i64, half_steps: i64 },
    Held { length: Rational, sound: Box<Playable> },
    Phrase { length: Rational, parts: Vec<Playable> },
}

impl Playable {
    /// The note a name and an octave spell, or what a Note says is wrong with one outside the octaves or the MIDI range.
    pub(crate) fn named_note(
        spelling: Spelling<'_>,
        length: Option<Rational>,
        velocity: Option<i64>,
        glide: bool,
    ) -> Result<NoteSound, NoteRangeError> {
        let Spelling { name, octave } = spelling;
        let semitones = semitones_above_c(name).ok_or_else(|| {
            llamatron_strings::out_of_line(|| {
                NoteRangeError(named(
                    errors::ERR_NO_SUCH_NOTE_NAME,
                    &[(fill::NAME, (name).to_string().into())],
                ))
            })
        })?;
        let midi = octave * HALF_STEPS_PER_OCTAVE + semitones;
        if (MIN_OCTAVE..=MAX_OCTAVE).contains(&octave)
            && (MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(&midi)
        {
            return Ok(NoteSound { length, midi, velocity, glide, name: spelled(name) });
        }
        let expression = Expression { velocity, glide, ..Expression::default() };
        let refusal =
            Note::new(spelling, expression).err().map(|problem| problem.0).unwrap_or_default();
        Err(NoteRangeError(refusal))
    }

    /// A chord of a root and the notes some half steps above it, or what is wrong where one leaves the MIDI range.
    pub(crate) fn chord_above(
        root: NoteSound,
        half_steps: &[i64],
    ) -> Result<Playable, NoteRangeError> {
        let mut notes = vec![root];
        for above in half_steps {
            notes.push(root.half_step(*above).ok_or_else(|| {
                llamatron_strings::out_of_line(|| {
                    NoteRangeError(named(
                        errors::ERR_NOTE_ABOVE_LEAVES_MIDI_RANGE,
                        &[
                            (fill::ABOVE, (above).to_string().into()),
                            (fill::ROOT, (root.midi).to_string().into()),
                        ],
                    ))
                })
            })?);
        }
        Ok(Playable::chord(notes))
    }

    /// A note, chord or degree held past its place: the next position starts after length while the sound lasts its own.
    pub(crate) fn held(sound: Playable, length: Rational) -> Playable {
        Playable::Held { length, sound: Box::new(sound) }
    }

    /// Sounds played one after another from a held place, while the next position starts after length.
    pub(crate) fn phrase(parts: Vec<Playable>, length: Rational) -> Playable {
        Playable::Phrase { length, parts }
    }

    pub(crate) fn is_rest(&self) -> bool {
        matches!(self, Playable::Rest(_))
    }

    /// The length a render's sound always has.
    pub(crate) fn place(&self) -> Rational {
        self.length().unwrap_or(Rational::ZERO)
    }

    /// A chord of notes, as long as its longest note, or of no length where any note has none.
    pub(crate) fn chord(notes: Vec<NoteSound>) -> Playable {
        let mut length: Option<Rational> = None;
        for note in &notes {
            let Some(own) = note.length else {
                length = None;
                break;
            };
            if length.is_none_or(|longest| longest < own) {
                length = Some(own);
            }
        }
        Playable::Chord { length, notes }
    }

    /// How long until the next position starts, or none for a sound that takes the clip's note length.
    pub(crate) fn length(&self) -> Option<Rational> {
        match self {
            Playable::Rest(length) => Some(*length),
            Playable::Note(note) => note.length,
            Playable::Chord { length, .. } | Playable::Degree { length, .. } => *length,
            Playable::Held { length, .. } | Playable::Phrase { length, .. } => Some(*length),
        }
    }

    /// The same sound with another length; a held sound and a phrase keep sounding as they did.
    pub(crate) fn with_length(&self, length: Option<Rational>) -> Playable {
        match self {
            Playable::Rest(_) => Playable::Rest(length.unwrap_or(Rational::ZERO)),
            Playable::Note(note) => Playable::Note(NoteSound { length, ..*note }),
            Playable::Chord { notes, .. } => Playable::Chord { length, notes: notes.clone() },
            Playable::Degree { number, octave, scale_notes, half_steps, .. } => Playable::Degree {
                length,
                number: *number,
                octave: *octave,
                scale_notes: *scale_notes,
                half_steps: *half_steps,
            },
            Playable::Held { sound, .. } => {
                Playable::Held { length: length.unwrap_or(Rational::ZERO), sound: sound.clone() }
            }
            Playable::Phrase { parts, .. } => {
                Playable::Phrase { length: length.unwrap_or(Rational::ZERO), parts: parts.clone() }
            }
        }
    }

    /// A note or chord with every note in it lasting a length.
    pub(crate) fn lasting(&self, length: Option<Rational>) -> Playable {
        match self {
            Playable::Chord { notes, .. } => Playable::Chord {
                length,
                notes: notes.iter().map(|note| NoteSound { length, ..*note }).collect(),
            },
            other => other.with_length(length),
        }
    }
}

impl NoteSound {
    /// The note moved a number of half steps, spelled with flats if its name has one and with sharps otherwise; None outside
    /// the MIDI range, where it refuses.
    pub(crate) fn half_step(&self, steps: i64) -> Option<NoteSound> {
        let midi = self.midi + steps;
        if !(MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(&midi) {
            return None;
        }
        let names = if self.name.ends_with(FLAT_SIGN) { FLAT_NAMES } else { SHARP_NAMES };
        Some(NoteSound {
            midi,
            name: names[midi.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize],
            ..*self
        })
    }
}

/// A note name as one of the names the program spells with, for a sound to keep.
fn spelled(name: &str) -> &'static str {
    NOTE_NAMES.iter().copied().find(|known| *known == name).unwrap_or(NoteName::C)
}

/// A degree of a scale as a note is to play it: the degree, moved by some scale notes and half steps, and for how long,
/// how hard and whether it glides.
#[derive(Clone, Copy)]
pub(crate) struct ScaleNote {
    degree: i64,
    scale_notes: i64,
    half_steps: i64,
    length: Option<Rational>,
    velocity: Option<i64>,
    glide: bool,
}

impl ScaleNote {
    /// A degree moved by some scale notes and half steps, for so long, with no velocity of its own and no glide.
    pub(crate) fn new(
        degree: i64,
        scale_notes: i64,
        half_steps: i64,
        length: Option<Rational>,
    ) -> ScaleNote {
        ScaleNote { degree, scale_notes, half_steps, length, velocity: None, glide: false }
    }

    /// The same note played as hard as a velocity says.
    pub(crate) fn with_velocity(self, velocity: Option<i64>) -> ScaleNote {
        ScaleNote { velocity, ..self }
    }

    /// The same note gliding to the next where glide is on.
    pub(crate) fn with_glide(self, glide: bool) -> ScaleNote {
        ScaleNote { glide, ..self }
    }

    /// The note it plays in a scale, as the render makes it: the root's MIDI number, moved by the scale's steps, the
    /// scale notes and the half steps, spelled with flats where the root is; or what is wrong with a note outside the
    /// MIDI range.
    pub(crate) fn sound_in(
        &self,
        scale: &llamatron_model::values::scale::Scale,
    ) -> Result<NoteSound, NoteRangeError> {
        let steps = scale.scale_type().shape();
        let size = steps.len() as i64;
        let moved =
            self.degree - llamatron_model::values::tables::note::FIRST_DEGREE + self.scale_notes;
        let (octaves, index) = (moved.div_euclid(size), moved.rem_euclid(size));
        let root = scale.root();
        let midi = root.midi_number()
            + octaves * HALF_STEPS_PER_OCTAVE
            + steps[index as usize]
            + self.half_steps;
        if !(MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(&midi) {
            return Err(llamatron_strings::out_of_line(|| {
                NoteRangeError(named(
                    errors::ERR_DEGREE_LEAVES_MIDI_RANGE,
                    &[(fill::DEGREE, (self.degree).to_string().into())],
                ))
            }));
        }
        let names = if root.name().ends_with(FLAT_SIGN) { FLAT_NAMES } else { SHARP_NAMES };
        Ok(NoteSound {
            length: self.length,
            midi,
            velocity: self.velocity,
            glide: self.glide,
            name: names[midi.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize],
        })
    }
}

/// Each note, chord or degree a run of sounds strikes before an end, with when it strikes, from the run's start; the
/// first struck at each time is kept. A held sound strikes what it holds, and a phrase each of its parts in turn.
pub(crate) fn struck_sounds(sounds: &[Playable], end: Rational) -> Vec<(Rational, &Playable)> {
    let mut struck = Vec::new();
    let mut start = Rational::ZERO;
    for sound in sounds {
        strike(sound, start, end, &mut struck);
        start = start + sound.place();
    }
    struck
}

/// What one sound strikes from a start before an end, added to what is struck already.
fn strike<'a>(
    sound: &'a Playable,
    start: Rational,
    end: Rational,
    struck: &mut Vec<(Rational, &'a Playable)>,
) {
    match sound {
        Playable::Held { sound, .. } => strike(sound, start, end, struck),
        Playable::Phrase { parts, .. } => {
            let mut start = start;
            for part in parts {
                strike(part, start, end, struck);
                start = start + part.place();
            }
        }
        Playable::Rest(_) => {}
        other => {
            if start < end && !struck.iter().any(|(time, _)| *time == start) {
                struck.push((start, other));
            }
        }
    }
}

impl Playable {
    /// A chord with its lowest notes, as many as its inversion says but never all of them, moved up an octave; anything but
    /// a chord, or no inversion, as it is. A note that would leave the MIDI range stays where it is.
    pub(crate) fn inverted(&self, inversion: Option<i64>) -> Playable {
        let (Some(inversion), Playable::Chord { notes, .. }) =
            (inversion.filter(|inversion| *inversion != 0), self)
        else {
            return self.clone();
        };
        let mut notes = notes.clone();
        let mut by_pitch: Vec<usize> = (0..notes.len()).collect();
        by_pitch.sort_by_key(|place| notes[*place].midi);
        let moved = (inversion as usize).min(notes.len().saturating_sub(1));
        for place in &by_pitch[..moved] {
            if let Some(up) = notes[*place].half_step(HALF_STEPS_PER_OCTAVE) {
                notes[*place] = up;
            }
        }
        Playable::chord(notes)
    }
}

/// A note moved a number of notes along a scale, or by half steps without one; a note not in the scale keeps its distance
/// from the scale note below it.
pub(crate) fn along_scale(
    note: NoteSound,
    steps: i64,
    scale: Option<&llamatron_model::values::scale::Scale>,
) -> Result<NoteSound, NoteRangeError> {
    if steps == 0 {
        return Ok(note);
    }
    let moved = |half_steps: i64| {
        note.half_step(half_steps).ok_or_else(|| {
            llamatron_strings::out_of_line(|| {
                NoteRangeError(named(
                    errors::ERR_MOVED_NOTE_LEAVES_MIDI_RANGE,
                    &[(fill::STEPS, (half_steps).to_string().into())],
                ))
            })
        })
    };
    let Some(scale) = scale else {
        return moved(steps);
    };
    let shape = scale.scale_type().shape();
    let above_root = note.midi - scale.root().midi_number();
    let (octaves, within) = (
        above_root.div_euclid(HALF_STEPS_PER_OCTAVE),
        above_root.rem_euclid(HALF_STEPS_PER_OCTAVE),
    );
    let place = scale_place(shape, within);
    let extra = within - shape[place];
    let size = shape.len() as i64;
    let total = place as i64 + steps;
    let (more, place) = (total.div_euclid(size), total.rem_euclid(size));
    moved((octaves + more) * HALF_STEPS_PER_OCTAVE + shape[place as usize] + extra - above_root)
}

/// Which note of a scale's octave, counted from 0, is at or just below some half steps above its root.
pub(crate) fn scale_place(shape: &[i64], half_steps: i64) -> usize {
    shape.iter().rposition(|step| *step <= half_steps).unwrap_or(0)
}

/// The steps of the scale a triad's third and fifth stand above its root.
const TRIAD_STEPS_ABOVE: [i64; 2] = [2, 4];

/// The half steps above a note to the third and fifth its place in the scale builds, or None for a note not in the scale:
/// the triad the Accompaniment's Scale chord and the Chords generator's Auto chord build on a single note.
pub(crate) fn triad_above(
    note: &NoteSound,
    scale: &llamatron_model::values::scale::Scale,
) -> Option<Vec<i64>> {
    let steps = scale.scale_type().shape();
    let place = (note.midi - scale.root().midi_number()).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let index = steps.iter().position(|step| *step == place)? as i64;
    let size = steps.len() as i64;
    Some(
        TRIAD_STEPS_ABOVE
            .iter()
            .map(|along| {
                (index + along).div_euclid(size) * HALF_STEPS_PER_OCTAVE
                    + steps[(index + along).rem_euclid(size) as usize]
                    - place
            })
            .collect(),
    )
}
