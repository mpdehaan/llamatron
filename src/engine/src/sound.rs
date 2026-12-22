// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a clip plays, as the render makes it: a rest, a note, a chord,
//! a sound held past its place, or a phrase of sounds played one after another from a held place. Every sound has
//! a length, the time until the next position of the clip starts, exact, or none for one that takes the clip's note length.
//! A chord's length is its longest note's.

use llamatron_core::editing::value_error::ValueError;
use llamatron_math::{Number, Rational};
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_model::values::note::{Expression, Note, NoteError, Spelling};
use llamatron_model::values::tables::note::{FLAT_NAMES, FLAT_SIGN, SHARP_NAMES};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use llamatron_synthesis::synth::note_details::NoteMarks;

/// A note that would leave the MIDI range or the octaves, an error a caller may catch.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NoteRangeError(pub String);

impl From<NoteRangeError> for NoteError {
    /// A note moved out of the MIDI range is a value refused, in the same words.
    fn from(error: NoteRangeError) -> NoteError {
        ValueError::new(error.0).into()
    }
}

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

/// A note's own parts. Its velocity is set where the note is made: the step's, else its track's Default velocity, else
/// the song's (1993). Its marks, which only a built-in synth hears, follow the note through everything that moves, cuts,
/// doubles or repeats it, as its velocity does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteSound {
    pub(crate) length: Option<Rational>,
    pub midi: i64,
    pub(crate) velocity: i64,
    pub(crate) glide: NoteGlide,
    pub(crate) marks: NoteMarks,
    pub(crate) name: &'static str,
}

/// Whether a note's end runs on into the note after it, as a glided step's does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum NoteGlide {
    #[default]
    Off,
    IntoNext,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Playable {
    Rest(Rational),
    Note(NoteSound),
    Chord { length: Option<Rational>, notes: Vec<NoteSound> },
    Held { length: Rational, sound: Box<Playable> },
    Phrase { length: Rational, parts: Vec<Playable> },
}

impl Playable {
    /// The note a name and an octave spell, or what a Note says is wrong with one outside the octaves or the MIDI range.
    pub(crate) fn named_note(
        spelling: Spelling<'_>,
        length: Option<Rational>,
        velocity: i64,
        glide: NoteGlide,
    ) -> Result<NoteSound, NoteError> {
        let note = Note::new(spelling, Expression::default())?;
        let marks = NoteMarks::default();
        Ok(NoteSound {
            length,
            midi: note.midi_number(),
            velocity,
            glide,
            marks,
            name: note.name(),
        })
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

    /// A note or chord held past its place: the next position starts after length while the sound lasts its own.
    pub(crate) fn held(sound: Playable, length: Rational) -> Playable {
        Playable::Held { length, sound: Box::new(sound) }
    }

    /// Sounds played one after another from a held place, while the next position starts after length.
    pub(crate) fn phrase(parts: Vec<Playable>, length: Rational) -> Playable {
        Playable::Phrase { length, parts }
    }

    /// The sounds a held sound or a phrase plays from its place, one after another: what a held sound holds, a
    /// phrase's parts; None for a rest, a note or a chord.
    fn parts(&self) -> Option<&[Playable]> {
        match self {
            Playable::Held { sound, .. } => Some(std::slice::from_ref(&**sound)),
            Playable::Phrase { parts, .. } => Some(parts),
            Playable::Rest(_) | Playable::Note(_) | Playable::Chord { .. } => None,
        }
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
            Playable::Chord { length, .. } => *length,
            Playable::Held { length, .. } | Playable::Phrase { length, .. } => Some(*length),
        }
    }

    /// The same sound with another length; a held sound and a phrase keep sounding as they did.
    pub(crate) fn with_length(&self, length: Option<Rational>) -> Playable {
        match self {
            Playable::Rest(_) => Playable::Rest(length.unwrap_or(Rational::ZERO)),
            Playable::Note(note) => Playable::Note(NoteSound { length, ..*note }),
            Playable::Chord { notes, .. } => Playable::Chord { length, notes: notes.clone() },
            Playable::Held { sound, .. } => {
                Playable::Held { length: length.unwrap_or(Rational::ZERO), sound: sound.clone() }
            }
            Playable::Phrase { parts, .. } => {
                Playable::Phrase { length: length.unwrap_or(Rational::ZERO), parts: parts.clone() }
            }
        }
    }

    /// The same sound with marks added to every note in it.
    pub(crate) fn marked(self, marks: NoteMarks) -> Playable {
        self.marked_by(Rational::ZERO, &|_| marks)
    }

    /// The same sound, starting at a time, with marks added to each note in it, those for the time the note starts at.
    pub(crate) fn marked_by(
        self,
        start: Rational,
        marks_at: &impl Fn(Rational) -> NoteMarks,
    ) -> Playable {
        let marked =
            |note: NoteSound| NoteSound { marks: note.marks.with(marks_at(start)), ..note };
        match self {
            rest @ Playable::Rest(_) => rest,
            Playable::Note(note) => Playable::Note(marked(note)),
            Playable::Chord { length, notes } => {
                Playable::Chord { length, notes: notes.into_iter().map(marked).collect() }
            }
            Playable::Held { length, sound } => {
                Playable::held(sound.marked_by(start, marks_at), length)
            }
            Playable::Phrase { length, parts } => {
                let mut now = start;
                let mut marked = Vec::with_capacity(parts.len());
                for part in parts {
                    let place = part.place();
                    marked.push(part.marked_by(now, marks_at));
                    now = now + place;
                }
                Playable::phrase(marked, length)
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

/// A degree of a scale as a note is to play it: the degree, moved by some scale notes and half steps, and for how long,
/// how hard and whether it glides.
#[derive(Clone, Copy)]
pub(crate) struct ScaleNote {
    degree: i64,
    scale_notes: i64,
    half_steps: i64,
    length: Option<Rational>,
    velocity: i64,
    glide: NoteGlide,
}

impl ScaleNote {
    /// A degree moved by some scale notes and half steps, played as hard as a velocity says, taking the clip's note
    /// length and with no glide.
    pub(crate) fn new(degree: i64, scale_notes: i64, half_steps: i64, velocity: i64) -> ScaleNote {
        ScaleNote { degree, scale_notes, half_steps, length: None, velocity, glide: NoteGlide::Off }
    }

    /// The same note lasting a length, or taking the clip's note length for none.
    pub(crate) fn with_length(self, length: Option<Rational>) -> ScaleNote {
        ScaleNote { length, ..self }
    }

    /// The same note with a glide.
    pub(crate) fn with_glide(self, glide: NoteGlide) -> ScaleNote {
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
            marks: NoteMarks::default(),
            name: names[midi.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize],
        })
    }
}

/// Each note, chord or degree a run of sounds strikes before an end, with when it strikes, from the run's start; the
/// first struck at each time is kept. A held sound strikes what it holds, and a phrase each of its parts in turn.
pub(crate) fn struck_sounds(sounds: &[Playable], end: Rational) -> Vec<(Rational, &Playable)> {
    let mut struck: Vec<(Rational, &Playable)> = Vec::new();
    visit_played(sounds, Rational::ZERO, &mut |start, sound| {
        if !sound.is_rest() && start < end && !struck.iter().any(|(time, _)| *time == start) {
            struck.push((start, sound));
        }
    });
    struck
}

/// Visit each rest, note or chord a run of sounds plays one after another from a start, in order, with when it starts:
/// a held sound plays what it holds, and a phrase each of its parts in turn.
pub(crate) fn visit_played<'a>(
    sounds: &'a [Playable],
    start: Rational,
    visit: &mut impl FnMut(Rational, &'a Playable),
) {
    let mut start = start;
    for sound in sounds {
        match sound.parts() {
            Some(parts) => visit_played(parts, start, visit),
            None => visit(start, sound),
        }
        start = start + sound.place();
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
