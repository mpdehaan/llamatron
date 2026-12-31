// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chords generator: a clip's notes moved along the chords another track plays, or single notes made chords.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::Rational;
use llamatron_model::objects::choices::figure::FollowBy;
use llamatron_model::objects::generators::chords::{self, ChordsMode};
use llamatron_model::objects::generators::{GeneratorSettings, CHORDS_FROM, FOLLOW_BY};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::values::scale::Scale;
use llamatron_music_theory::constants::units::{
    HALF_STEPS_PER_OCTAVE, MAJOR_SEVENTH, MAJOR_SIXTH, MAJOR_THIRD, MINOR_SEVENTH, MINOR_SIXTH,
    MINOR_THIRD, PERFECT_FIFTH, TRITONE,
};

use crate::chord_source::{ChordSource, HeardChord};
use crate::clip::Clip;
use crate::error::Rendered;
use crate::generators::auto_chord::AutoChord;
use crate::sound::{along_scale, scale_place, NoteRangeError, NoteSound, Playable};

/// A chord's places above its root, in a scale of seven notes: the 3rd, 5th and 7th.
const THIRD_PLACE: i64 = 2;
const FIFTH_PLACE: i64 = 4;
const SEVENTH_PLACE: i64 = 6;
const PLACED_SCALE_SIZE: usize = 7;

pub(crate) enum ChordsGenerator {
    Follow(Option<ChordSource>, FollowBy),
    Auto(AutoChord),
}

impl ChordsGenerator {
    /// `chords_followed` finds the chords of the track that Chords from names.
    pub(crate) fn from_settings(
        settings: &GeneratorSettings,
        chords_followed: impl FnOnce(Option<TrackId>) -> Rendered<Option<ChordSource>>,
    ) -> Rendered<ChordsGenerator> {
        Ok(match settings.get(&chords::MODE) {
            ChordsMode::FollowProgression => ChordsGenerator::Follow(
                chords_followed(settings.own(&CHORDS_FROM))?,
                settings.get(&FOLLOW_BY),
            ),
            ChordsMode::AutoChord => ChordsGenerator::Auto(AutoChord {
                chord: settings.get(&chords::AUTO_CHORD).word().to_string(),
                on_top: settings.get(&chords::NOTE_ON_TOP),
            }),
        })
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        match self {
            ChordsGenerator::Follow(chords, follow_by) => follow(clip, chords.as_ref(), *follow_by),
            ChordsGenerator::Auto(auto_chord) => auto_chord.generate(clip),
        }
    }
}

/// A clip made from another with new sounds, everything else of it copied.
fn remade(clip: &Clip, sounds: Vec<Playable>) -> Clip {
    Clip { sounds, ..clip.clone() }
}

/// Which note of a scale's octave, counted from 0, a MIDI number is at or just above, and how many half steps above it.
fn place_in(midi: i64, scale: &Scale) -> (i64, i64) {
    let shape = scale.scale_type().shape();
    let within = scale.half_steps_above_root(midi);
    let place = scale_place(shape, within);
    (place as i64, within - shape[place])
}

/// A clip's notes moved to the chord sounding on another track as each starts; before the first chord, or with no track to
/// follow, nothing moves.
pub(crate) fn follow(
    clip: &Clip,
    chords: Option<&ChordSource>,
    follow_by: FollowBy,
) -> Rendered<Clip> {
    let sounds = clip.resolved_sounds()?;
    let (Some(chords), Some(scale)) = (chords, clip.scale.as_ref()) else {
        return Ok(remade(clip, sounds));
    };
    let follower = ChordFollower { scale, chords, follow_by };
    let mut result = Vec::new();
    let mut now = Rational::ZERO;
    for sound in &sounds {
        result.push(follower.followed(sound, now));
        now = now + sound.place();
    }
    Ok(remade(clip, result))
}

struct ChordFollower<'c> {
    scale: &'c Scale,
    chords: &'c ChordSource,
    follow_by: FollowBy,
}

impl ChordFollower<'_> {
    fn followed(&self, sound: &Playable, start: Rational) -> Playable {
        let to_chord = |note: &NoteSound, chord: &HeardChord| {
            to_followed_chord(*note, chord, self.scale, self.follow_by)
        };
        match sound {
            Playable::Held { length, sound } => {
                Playable::Held { length: *length, sound: Box::new(self.followed(sound, start)) }
            }
            Playable::Phrase { length, parts } => {
                let mut moved = Vec::new();
                let mut start = start;
                for part in parts {
                    moved.push(self.followed(part, start));
                    start = start + part.place();
                }
                Playable::Phrase { length: *length, parts: moved }
            }
            other => match (self.chords.chord_at(start), other) {
                (None, _) => other.clone(),
                (Some(chord), Playable::Note(note)) => Playable::Note(to_chord(note, chord)),
                (Some(chord), Playable::Chord { notes, .. }) => {
                    Playable::chord(notes.iter().map(|note| to_chord(note, chord)).collect())
                }
                _ => other.clone(),
            },
        }
    }
}

/// Moves a note to a chord of another track, and then to the chord's own third, fifth or seventh. A root that is not in
/// the scale moves it by half steps whatever Follow by says. A note that would leave the MIDI range does not move.
pub(crate) fn to_followed_chord(
    note: NoteSound,
    chord: &HeardChord,
    scale: &Scale,
    follow_by: FollowBy,
) -> NoteSound {
    let (root, _) = chord;
    let (steps, extra) = place_in(*root, scale);
    let moved = if extra != 0 || follow_by == FollowBy::HalfSteps {
        note.half_step(scale.half_steps_above_root(*root))
            .ok_or_else(|| NoteRangeError(String::new()))
    } else {
        along_scale(note, steps, Some(scale))
    };
    match moved.and_then(|moved| as_the_chord_has_it(note, moved, chord, scale)) {
        Ok(moved) => moved,
        Err(_) => note,
    }
}

fn as_the_chord_has_it(
    note: NoteSound,
    moved: NoteSound,
    chord: &HeardChord,
    scale: &Scale,
) -> Result<NoteSound, NoteRangeError> {
    let (root, held) = chord;
    let (above, extra) = place_in(note.midi, scale);
    let kind: &[i64] = match above {
        THIRD_PLACE => &[MINOR_THIRD, MAJOR_THIRD],
        FIFTH_PLACE => &[TRITONE, PERFECT_FIFTH, MINOR_SIXTH],
        SEVENTH_PLACE => &[MAJOR_SIXTH, MINOR_SEVENTH, MAJOR_SEVENTH],
        _ => return Ok(moved),
    };
    if extra != 0 || scale.scale_type().shape().len() != PLACED_SCALE_SIZE {
        return Ok(moved);
    }
    let own = (moved.midi - root).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let has: Vec<i64> = kind
        .iter()
        .copied()
        .filter(|interval| held.contains(&(root + interval).rem_euclid(HALF_STEPS_PER_OCTAVE)))
        .collect();
    if !kind.contains(&own) || has.contains(&own) || has.len() != 1 {
        return Ok(moved);
    }
    moved.half_step(has[0] - own).ok_or_else(|| NoteRangeError(String::new()))
}
