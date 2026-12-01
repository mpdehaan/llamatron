// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chords and scales at a step: the scale a step plays in, and its note or chord as its chord rows voice it, with
//! its tensions, its omitted notes, its doubling and its Bass.

use llamatron_model::file::data::Data;
use llamatron_model::fundamentals::role_of;
use llamatron_model::schema::tables::file_format::{BASS_NOTES, OMITTED_ROLES, TENSIONS};
use llamatron_model::schema::tables::limits::MIN_OCTAVE;
use llamatron_model::values::note::{Expression, Note, Spelling};
use llamatron_model::values::scale::{Scale, ScaleType};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{characters, file_format, fill};
use llamatron_strings::errors;

use crate::drift::StepEffects;
use crate::error::{refused, RenderError, Rendered};
use crate::pattern_player::step_values::StepValues;
use crate::pattern_player::PatternPlayer;
use crate::sound::{scale_sound, NoteSound, Sound};
use crate::tables::{doubled_notes, DoubledNotes};

/// Where a step's notes sit in its scale: the octave, and the scale notes the step is moved by.
#[derive(Clone, Copy)]
pub(super) struct ScalePlace<'e> {
    pub(super) octave: i64,
    pub(super) shift: i64,
    /// What the drifts the clip hears do to the step, whose scale and root take the clip's place.
    pub(super) effects: &'e StepEffects,
}

/// A scale of the set rooted at an octave, kept by its name and the octave for the clip's other steps.
pub(super) struct RootedScale {
    name: String,
    octave: i64,
    scale: Scale,
}

/// The scale a step asks for: the clip's scale by name, the octave its root sits in, and the scale type the step
/// borrows on the same root, or None.
pub(super) struct ScaleAsked<'s> {
    pub(super) name: &'s str,
    pub(super) octave: i64,
    pub(super) kind: Option<&'s str>,
}

/// A chord with its tensions added, each its half steps above the chord's first note, the root; a single note has none, and
/// a tension the chord holds already or that would leave the MIDI range is left out.
fn with_tensions(sound: Sound, tensions: &[String]) -> Sound {
    let Sound::Chord { notes, .. } = &sound else {
        return sound;
    };
    let root = notes[0];
    let held: Vec<i64> = notes.iter().map(|note| note.midi).collect();
    let mut notes = notes.clone();
    for tension in tensions {
        let Some((_, steps)) = TENSIONS.iter().find(|(name, _)| name == tension) else {
            continue;
        };
        if held.contains(&(root.midi + steps)) {
            continue;
        }
        if let Some(added) = root.half_step(*steps) {
            notes.push(added);
        }
    }
    Sound::chord(notes)
}

/// A chord with the notes its Omit row names left out by their role among its own first notes, built up from the root; a
/// tension is never left out, and a chord that would be left with nothing is as it is.
fn omitted(sound: Sound, chord_tones: usize, omission: &str) -> Sound {
    let Sound::Chord { notes, .. } = &sound else {
        return sound;
    };
    let Some((_, roles)) = OMITTED_ROLES.iter().find(|(name, _)| *name == omission) else {
        return sound;
    };
    let root = notes[0].midi;
    let kept: Vec<NoteSound> = notes
        .iter()
        .enumerate()
        .filter(|(place, note)| {
            *place >= chord_tones
                || role_of(note.midi - root).is_none_or(|role| !roles.contains(&role))
        })
        .map(|(_, note)| *note)
        .collect();
    match kept.len() {
        0 => sound,
        1 => Sound::Note(kept[0]),
        _ => Sound::chord(kept),
    }
}

/// A note or chord with the notes its Double row names played again an octave away; one the chord holds already, or that
/// would leave the MIDI range, is left out.
fn doubled(sound: Sound, doubling: &str) -> Sound {
    let mut notes = match &sound {
        Sound::Note(note) => vec![*note],
        Sound::Chord { notes, .. } => notes.clone(),
        _ => return sound,
    };
    let Some(DoubledNotes {
        first,
        last,
        octaves,
    }) = doubled_notes(doubling)
    else {
        return sound;
    };
    let mut by_pitch = notes.clone();
    by_pitch.sort_by_key(|note| note.midi);
    let count = by_pitch.len() as isize;
    let place = |index: isize| {
        (if index < 0 {
            (count + index).max(0)
        } else {
            index.min(count)
        }) as usize
    };
    let end = last.map(place).unwrap_or(by_pitch.len());
    let start = place(first);
    let copied: Vec<NoteSound> = if start < end {
        by_pitch[start..end].to_vec()
    } else {
        Vec::new()
    };
    let half_steps = octaves * HALF_STEPS_PER_OCTAVE;
    let mut held: Vec<i64> = notes.iter().map(|note| note.midi).collect();
    for note in copied {
        if held.contains(&(note.midi + half_steps)) {
            continue;
        }
        let Some(again) = note.half_step(half_steps) else {
            continue;
        };
        notes.push(again);
        held.push(note.midi + half_steps);
    }
    Sound::chord(notes)
}

impl<'a> PatternPlayer<'a> {
    /// The clip's scale rooted at an octave, or the scale type a step borrows on the same root; the inner error is an octave
    /// a root cannot be in.
    /// The scale and root a drift the clip hears overrides it with take its place.
    pub(super) fn scale_at(
        &self,
        asked: &ScaleAsked<'_>,
        effects: &StepEffects,
    ) -> Rendered<Result<Scale, llamatron_model::ValueError>> {
        let ScaleAsked { name, octave, kind } = *asked;
        let scale_name = effects.scale.as_deref().unwrap_or(name);
        if let Some(root) = &effects.root {
            let named = self.named_scale(scale_name)?;
            let spelling = Spelling { name: root, octave };
            let root = match Note::new(spelling, Expression::default()) {
                Ok(root) => root,
                Err(problem) => return Ok(Err(problem)),
            };
            let kind_name = kind
                .map(str::to_string)
                .unwrap_or_else(|| named.get_kind().as_written());
            let kind = ScaleType::named(
                &kind_name
                    .trim()
                    .to_uppercase()
                    .replace(characters::SPACE, "_"),
            )
            .ok_or_else(|| refused(errors::ERR_NO_SUCH_SCALE_TYPE, &[(fill::KIND, &kind_name)]))?;
            return Ok(Ok(Scale::new(root, kind)));
        }
        let scale = match self.rooted_scale(scale_name, octave)? {
            Ok(scale) => scale,
            Err(problem) => return Ok(Err(problem)),
        };
        let Some(kind) = kind else {
            return Ok(Ok(scale));
        };
        let borrowed =
            ScaleType::named(&kind.trim().to_uppercase().replace(characters::SPACE, "_"))
                .ok_or_else(|| refused(errors::ERR_NO_SUCH_SCALE_TYPE, &[(fill::KIND, &kind)]))?;
        Ok(Ok(Scale::new(*scale.get_root(), borrowed)))
    }

    /// A step's note or chord as its chord rows voice it, in this order: its tensions added, the notes its Omit row names
    /// left out, its Inversion, its Double, and last its Bass under it all.
    pub(super) fn voiced(
        &self,
        sound: Sound,
        values: &StepValues,
        place: ScalePlace<'_>,
    ) -> Rendered<Sound> {
        let chord_tones = match &sound {
            Sound::Chord { notes, .. } => notes.len(),
            _ => 1,
        };
        let mut sound = sound;
        if !values.tension.is_empty() {
            sound = with_tensions(sound, &values.tension);
        }
        if let Some(omission) = &values.omit {
            sound = omitted(sound, chord_tones, omission);
        }
        sound = sound.inverted(values.inversion);
        if let Some(doubling) = &values.double {
            sound = doubled(sound, doubling);
        }
        if values.bass.is_some() && values.degree.is_some() && self.scale_name.is_some() {
            sound = self.with_bass(sound, values, place)?;
        }
        Ok(sound)
    }

    /// A step's note or chord with its Bass under it: the scale note some steps above the chord's root, off it by its sharp or
    /// flat, in the nearest octave below the lowest note, and with Bass Octave the octave below that too; a bass that would
    /// leave the MIDI range is left out.
    fn with_bass(
        &self,
        sound: Sound,
        values: &StepValues,
        place: ScalePlace<'_>,
    ) -> Rendered<Sound> {
        let ScalePlace {
            octave,
            shift,
            effects,
        } = place;
        let notes = match &sound {
            Sound::Note(note) => vec![*note],
            Sound::Chord { notes, .. } => notes.clone(),
            _ => return Ok(sound),
        };
        let bass_name = values.bass.as_deref().unwrap_or("");
        let Some((_, parts)) = BASS_NOTES.iter().find(|(name, _)| *name == bass_name) else {
            return Ok(sound);
        };
        let (steps, half_steps) = (parts[0], parts[1]);
        let asked = ScaleAsked {
            name: self.scale_name.as_deref().unwrap_or(""),
            octave,
            kind: values.chord_scale.as_deref(),
        };
        let scale = self
            .scale_at(&asked, effects)?
            .map_err(|problem| RenderError::Refused(problem.0))?;
        let first = notes[0];
        let glide = false;
        let degree = values.degree.as_ref().and_then(Data::as_i64).unwrap_or(0);
        let bass = scale_sound(
            &scale,
            degree + steps,
            shift,
            half_steps,
            first.length,
            first.velocity,
            glide,
        )
        .map_err(|problem| RenderError::Refused(problem.0))?;
        let lowest = notes
            .iter()
            .map(|note| note.midi)
            .min()
            .unwrap_or(bass.midi);
        let Some(bass) = bass.half_step(
            (lowest - 1 - bass.midi).div_euclid(HALF_STEPS_PER_OCTAVE) * HALF_STEPS_PER_OCTAVE,
        ) else {
            return Ok(sound);
        };
        let mut under = vec![bass];
        if values.bass_octave {
            let Some(below) = bass.half_step(-HALF_STEPS_PER_OCTAVE) else {
                return Ok(sound);
            };
            under.insert(0, below);
        }
        under.extend(notes);
        Ok(Sound::chord(under))
    }

    /// How many notes a move needs to go up an octave: the size of the scale, or 12 half steps for drums.
    pub(super) fn notes_per_octave(&self, drum: bool) -> Rendered<i64> {
        let Some(name) = self.scale_name.as_ref().filter(|_| !drum) else {
            return Ok(HALF_STEPS_PER_OCTAVE);
        };
        let scale = self
            .named_scale(name)?
            .scale_at(MIN_OCTAVE)
            .map_err(|problem| RenderError::Refused(problem.0))?;
        Ok(scale.get_type().get_shape().len() as i64)
    }

    /// A scale of the set rooted at an octave: worked out the first time a step of the clip asks for it and kept for
    /// the steps after. A scale the set has not, or an octave its root cannot be in, is kept nowhere, and refused each
    /// time it is asked for.
    fn rooted_scale(
        &self,
        name: &str,
        octave: i64,
    ) -> Rendered<Result<Scale, llamatron_model::ValueError>> {
        let kept = self.rooted.borrow();
        let found = kept
            .iter()
            .find(|rooted| rooted.octave == octave && rooted.name == name);
        if let Some(rooted) = found {
            return Ok(Ok(rooted.scale));
        }
        drop(kept);
        let scale = match self.named_scale(name)?.scale_at(octave) {
            Ok(scale) => scale,
            Err(problem) => return Ok(Err(problem)),
        };
        self.rooted.borrow_mut().push(RootedScale {
            name: name.to_string(),
            octave,
            scale,
        });
        Ok(Ok(scale))
    }

    fn named_scale(&self, name: &str) -> Rendered<&'a llamatron_model::objects::named::NamedScale> {
        self.setlist.get_named_scale(name).ok_or_else(|| {
            refused(
                errors::ERR_SCENE_NO_SUCH_SCALE,
                &[(file_format::SongSetting::SCALE, &name)],
            )
        })
    }
}
