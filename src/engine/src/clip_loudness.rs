// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud a clip plays: its velocity stacked on its scene's and its track's, with a ramp in and a ramp out, scales the
//! velocity of each of its notes.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_math::Rational;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_model::objects::choices::ramp::RampSettings;
use llamatron_model::objects::scene;

use crate::sound::{NoteSound, Playable};
use crate::units::UNCHANGED_PERCENT;

const FULL: i128 = 100;

/// A velocity ramp placed on a clip: the percentages it starts from and reaches, how long it lasts and when it begins, from
/// the clip's start.
#[derive(Clone, Debug)]
pub(crate) struct PlacedRamp {
    pub(crate) start: Rational,
    pub(crate) end: Rational,
    pub(crate) span: Rational,
    pub(crate) begins: Rational,
}

/// How loud a clip plays over its time: the percentage outside its ramps, and its ramps in and out.
#[derive(Clone, Debug)]
pub(crate) struct PlacedVelocity {
    pub(crate) level: Rational,
    pub(crate) ramp_in: Option<PlacedRamp>,
    pub(crate) ramp_out: Option<PlacedRamp>,
}

impl PlacedVelocity {
    /// A clip's sounds, each at its percentage of its written velocity at the time it starts.
    pub(crate) fn applied_to(&self, sounds: &[Playable]) -> Vec<Playable> {
        let mut now = Rational::ZERO;
        let mut result = Vec::with_capacity(sounds.len());
        for sound in sounds {
            result.push(with_velocity(sound, velocity_percent_at(self, now)));
            now = now + sound.place();
        }
        result
    }
}

/// One ramp as written, before it is placed: its ends as percentages of the written velocity, its length in whole notes,
/// and whether the length is the clip's own.
pub(crate) struct VelocityRamp {
    pub(crate) start: Rational,
    pub(crate) end: Rational,
    pub(crate) over: Rational,
    pub(crate) of_clip: bool,
}

/// A level scaled by a percentage, or unchanged where there is none.
fn scaled(level: Rational, percent: Option<Rational>) -> Rational {
    match percent {
        None => level,
        Some(percent) => level * percent / Rational::whole(UNCHANGED_PERCENT),
    }
}

/// One loudness ramp as a clip or a scene stores it: its ends as percentages and its length in whole notes, each blank
/// where unset, and whether its length is the clip's own.
#[derive(Clone, Copy, Debug, Default)]
pub struct StoredRampParts {
    pub start: Option<Rational>,
    pub end: Option<Rational>,
    pub over: Option<Rational>,
    pub(crate) of_clip: bool,
}

impl StoredRampParts {
    /// The clip's parts where it gives them, else the scene's, part by part; the bars the clip's own where it gives them.
    fn over(&self, scene: &StoredRampParts) -> StoredRampParts {
        StoredRampParts {
            start: self.start.or(scene.start),
            end: self.end.or(scene.end),
            over: self.over.or(scene.over),
            of_clip: self.over.is_some(),
        }
    }

    /// The ramp at a level, or None where it has no bars or neither end.
    fn placed_at(&self, level: Rational) -> Option<VelocityRamp> {
        let over = self.over?;
        if self.start.is_none() && self.end.is_none() {
            return None;
        }
        Some(VelocityRamp {
            start: scaled(level, self.start),
            end: scaled(level, self.end),
            over,
            of_clip: self.of_clip,
        })
    }
}

/// A clip's or a scene's loudness as it stores it: its level and its ramps in and out.
#[derive(Clone, Copy, Debug, Default)]
pub struct StoredLoudness {
    pub level: Option<Rational>,
    pub ramp_in: StoredRampParts,
    pub ramp_out: StoredRampParts,
}

impl StoredLoudness {
    /// A scene's or a clip's loudness, through the settings both declare, its ramps' lengths in whole notes at a bar's
    /// length.
    pub fn of<O: HasSettings>(object: &O, bar: Rational) -> StoredLoudness {
        let percent = |value: Option<i64>| value.map(|value| Rational::whole(i128::from(value)));
        let ramp = |declared: &RampSettings<WholeKind>| StoredRampParts {
            start: percent(object.own(&declared.start)),
            end: percent(object.own(&declared.end)),
            over: object
                .own(&declared.over)
                .map(|over| declared.over.kind().to_whole_notes(over, bar)),
            of_clip: false,
        };
        StoredLoudness {
            level: percent(object.own(&scene::VELOCITY)),
            ramp_in: ramp(&scene::VELOCITY_IN),
            ramp_out: ramp(&scene::VELOCITY_OUT),
        }
    }
}

/// How loud a clip plays: its level, and its ramps in and out.
pub(crate) struct ClipLoudness {
    pub(crate) level: Rational,
    pub(crate) ramp_in: Option<VelocityRamp>,
    pub(crate) ramp_out: Option<VelocityRamp>,
}

impl ClipLoudness {
    /// How loud a clip plays from its scene's settings, its own, and its track's level: the levels stacking, each a
    /// percentage of the others, and a clip's ramp fields winning over its scene's, field by field.
    pub(crate) fn of(
        scene: &StoredLoudness,
        clip: &StoredLoudness,
        track: Option<Rational>,
    ) -> ClipLoudness {
        let mut level = Rational::whole(UNCHANGED_PERCENT);
        for share in [track, scene.level, clip.level] {
            level = scaled(level, share);
        }
        ClipLoudness {
            level,
            ramp_in: clip.ramp_in.over(&scene.ramp_in).placed_at(level),
            ramp_out: clip.ramp_out.over(&scene.ramp_out).placed_at(level),
        }
    }

    pub(crate) fn changes_nothing(&self) -> bool {
        self.level == Rational::whole(UNCHANGED_PERCENT)
            && self.ramp_in.is_none()
            && self.ramp_out.is_none()
    }
}

/// The percentage of its written velocity a note plays at, at a time from its clip's start.
fn velocity_percent_at(velocity: &PlacedVelocity, time: Rational) -> Rational {
    if let Some(ramp) = &velocity.ramp_in {
        let place = time - ramp.begins;
        if place < ramp.span {
            return ramp.start + (ramp.end - ramp.start) * place / ramp.span;
        }
    }
    if let Some(ramp) = &velocity.ramp_out {
        let place = time - ramp.begins;
        if place >= Rational::ZERO {
            return ramp.start
                + (ramp.end - ramp.start) * (place / ramp.span).min(Rational::whole(1));
        }
    }
    velocity.level
}

fn scaled_note(note: &NoteSound, scale: Rational) -> NoteSound {
    let scaled = (Rational::whole(note.velocity as i128) * scale / Rational::whole(FULL))
        .round()
        .clamp(MIN_VELOCITY as i128, MAX_VELOCITY as i128) as i64;
    NoteSound { velocity: scaled, ..*note }
}

/// A sound with every note's velocity scaled by a percentage, limited to the velocities MIDI allows.
pub(crate) fn with_velocity(sound: &Playable, scale: Rational) -> Playable {
    match sound {
        Playable::Note(note) => Playable::Note(scaled_note(note, scale)),
        Playable::Chord { length, notes } => Playable::Chord {
            length: *length,
            notes: notes.iter().map(|note| scaled_note(note, scale)).collect(),
        },
        Playable::Held { length, sound } => {
            Playable::Held { length: *length, sound: Box::new(with_velocity(sound, scale)) }
        }
        Playable::Phrase { length, parts } => Playable::Phrase {
            length: *length,
            parts: parts.iter().map(|part| with_velocity(part, scale)).collect(),
        },
        rest @ Playable::Rest(_) => rest.clone(),
    }
}
