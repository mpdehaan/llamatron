// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Auto chord: the Chords generator's mode that turns each single note of a clip into a chord, so that an instrument needs
//! no chords of its own to play them.
//!
//! Triad from scale builds the triad the note's place in the clip's scale builds, major, minor, diminished or augmented as
//! the scale says, and leaves a note outside the scale a single note, a passing note staying a passing note. Major, Minor,
//! Augmented, Diminished and Power build that chord on the note whatever the scale. The note is the chord's root, or, with
//! Note on top, the chord's top, its other notes an octave down, so that a melody keeps its line. A sound already a chord of
//! more than one note is left as it is, and rests, rhythm, velocity and gates stay as written.

use llamatron_model::file::constants::file_format::ChordQualityWords;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::values::scale::Scale;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::utils::pairs::lookup;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::sound::{triad_above, NoteSound, Playable};

/// The half steps above the root of each fixed chord: its third and fifth, a power chord's fifth and octave.
const FIXED_CHORDS: [(&str, [i64; 2]); 5] = [
    (ChordQualityWords::MAJOR, [4, 7]),
    (ChordQualityWords::MINOR, [3, 7]),
    (ChordQualityWords::AUGMENTED, [4, 8]),
    (ChordQualityWords::DIMINISHED, [3, 6]),
    (generators::POWER, [7, 12]),
];

/// Auto chord: the chord it builds, and whether the note ends the chord rather than starting it.
pub(crate) struct AutoChord {
    pub(crate) chord: String,
    pub(crate) on_top: bool,
}

impl AutoChord {
    /// The clip with each single note made its chord.
    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let scale = clip.scale.as_ref();
        let sounds = clip
            .resolved_sounds()?
            .iter()
            .map(|sound| self.chorded(sound, scale))
            .collect::<Rendered<Vec<Playable>>>()?;
        Ok(Clip { sounds, ..clip.clone() })
    }

    /// A sound with each single note in it made a chord: a held sound's and each part of a phrase's too.
    fn chorded(&self, sound: &Playable, scale: Option<&Scale>) -> Rendered<Playable> {
        Ok(match sound {
            Playable::Held { length, sound } => {
                Playable::Held { length: *length, sound: Box::new(self.chorded(sound, scale)?) }
            }
            Playable::Phrase { length, parts } => Playable::Phrase {
                length: *length,
                parts: parts
                    .iter()
                    .map(|part| self.chorded(part, scale))
                    .collect::<Rendered<_>>()?,
            },
            Playable::Chord { notes, .. } if notes.len() == 1 => self.built(&notes[0], scale),
            Playable::Note(note) => self.built(note, scale),
            other => other.clone(),
        })
    }

    /// A single note's chord, or the note itself where Triad from scale finds it outside the scale, or there is no scale.
    fn built(&self, note: &NoteSound, scale: Option<&Scale>) -> Playable {
        let fixed = lookup(&FIXED_CHORDS, &self.chord).map(|above| above.to_vec());
        let above = match fixed {
            Some(above) => above,
            None => match scale.and_then(|scale| triad_above(note, scale)) {
                Some(above) => above,
                None => return Playable::Note(*note),
            },
        };
        chord_on(note, &above, self.on_top)
    }
}

/// A chord of a note and the notes some half steps above it, or, on top, the same chord ending on the note: each other note
/// an octave lower, so that a melody keeps its line. A note that would fall outside MIDI's range is left out.
fn chord_on(note: &NoteSound, above: &[i64], on_top: bool) -> Playable {
    let mut steps: Vec<i64> = std::iter::once(0).chain(above.iter().copied()).collect();
    if on_top {
        steps = above
            .iter()
            .map(|half_steps| half_steps - HALF_STEPS_PER_OCTAVE)
            .chain(std::iter::once(0))
            .collect();
        steps.sort();
        steps.dedup();
    }
    Playable::chord(steps.iter().filter_map(|half_steps| note.half_step(*half_steps)).collect())
}

#[cfg(test)]
mod tests {
    use llamatron_model::values::note::{Expression, Note, Spelling};
    use llamatron_model::values::scale::ScaleType;
    use llamatron_model::values::tables::note::NoteName;
    use llamatron_music_theory::constants::units::{MAJOR_THIRD, PERFECT_FIFTH};
    use llamatron_synthesis::synth::note_details::NoteMarks;

    use super::*;
    use crate::sound::NoteGlide;

    /// The octave of middle C, where the tests' notes stand, and a major triad's root and third below its fifth, in half
    /// steps.
    const MIDDLE_OCTAVE: i64 = 4;
    const ROOT_UNDER_TOP: i64 = 8;
    const THIRD_UNDER_TOP: i64 = 5;

    /// The velocity the tests' notes are written at.
    const WRITTEN_VELOCITY: i64 = 100;

    fn c4() -> NoteSound {
        NoteSound {
            length: None,
            midi: MIDDLE_OCTAVE * HALF_STEPS_PER_OCTAVE,
            velocity: WRITTEN_VELOCITY,
            glide: NoteGlide::Off,
            marks: NoteMarks::default(),
            name: NoteName::C,
        }
    }

    fn midis(sound: &Playable) -> Vec<i64> {
        match sound {
            Playable::Chord { notes, .. } => notes.iter().map(|note| note.midi).collect(),
            Playable::Note(note) => vec![note.midi],
            _ => Vec::new(),
        }
    }

    /// Triad from scale builds the note's triad in the scale; Major builds a major triad whatever the scale; Note on top
    /// ends the chord on the note, the others an octave down; a note outside the scale stays a single note.
    #[test]
    fn auto_chord_builds_the_chord_asked_for() {
        let middle_c = Spelling { name: "C", octave: MIDDLE_OCTAVE };
        let root = Note::new(middle_c, Expression::default()).expect("C");
        let c_major = Scale::new(
            root,
            ScaleType::named(ChordQualityWords::MAJOR).expect(ChordQualityWords::MAJOR),
        );
        let from_scale = AutoChord { chord: generators::FROM_SCALE.to_string(), on_top: false };
        let c = c4();
        assert_eq!(
            midis(&from_scale.built(&c, Some(&c_major))),
            [c.midi, c.midi + MAJOR_THIRD, c.midi + PERFECT_FIFTH]
        );
        let on_top = AutoChord { chord: ChordQualityWords::MAJOR.to_string(), on_top: true };
        assert_eq!(
            midis(&on_top.built(&c, None)),
            [c.midi - ROOT_UNDER_TOP, c.midi - THIRD_UNDER_TOP, c.midi]
        );
        let sharp = c.half_step(1).expect("C sharp");
        assert_eq!(midis(&from_scale.built(&sharp, Some(&c_major))), [sharp.midi]);
    }
}
