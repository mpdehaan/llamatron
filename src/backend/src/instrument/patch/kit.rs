// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an instrument of drums plays: one drum on every note, or a kit whose voices each answer a note of their own.

use std::f64::consts::{FRAC_PI_4, SQRT_2};

use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::KitVoiceSetting;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::LEVEL;
use llamatron_synthesis::dsp::PERCENT;
use llamatron_synthesis::synth::oscillators::kit::{DEFAULT_LEVEL, MOST_PAN};
use llamatron_synthesis::values::{list, number};

use crate::instrument::patch::drum::Drum;

/// The gains of a hit on the left and the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sides {
    pub(super) left: f32,
    pub(super) right: f32,
}

/// One voice of a kit: its drum, the note that plays it, and how loud it is on each side.
#[derive(Clone)]
pub struct KitVoice {
    drum: Drum,
    note: i64,
    sides: Sides,
}

/// The drums of an instrument.
#[derive(Clone)]
pub enum Drums {
    One(Drum),
    Kit(Vec<KitVoice>),
}

/// A level and a pan as gains. The pan keeps a hit's power as it moves, and the middle plays it at its own level.
fn sides(level: f64, pan: f64) -> Sides {
    let hard = (pan / MOST_PAN as f64).clamp(-1.0, 1.0);
    let angle = (1.0 + hard) * FRAC_PI_4;
    Sides {
        left: (level * SQRT_2 * angle.cos()) as f32,
        right: (level * SQRT_2 * angle.sin()) as f32,
    }
}

impl KitVoice {
    fn compiled(spec: &Data) -> KitVoice {
        let note = number(spec, KitVoiceSetting::NOTE, 0.0);
        let level = number(spec, LEVEL, DEFAULT_LEVEL as f64) / PERCENT;
        KitVoice {
            // A kit's voice plays at its own pitch, on its own note.
            drum: Drum::compiled(spec, note),
            note: note as i64,
            sides: sides(level, number(spec, KitVoiceSetting::PAN, 0.0)),
        }
    }
}

impl Drums {
    pub(super) fn kit(oscillators: &Data) -> Drums {
        let voices = list(oscillators, spec::KIT_VOICES);
        Drums::Kit(voices.iter().map(KitVoice::compiled).collect())
    }

    /// The voice of a kit that a note plays.
    fn voice(&self, pitch: f64) -> Option<&KitVoice> {
        let Drums::Kit(voices) = self else {
            return None;
        };
        let note = pitch.round() as i64;
        voices.iter().find(|voice| voice.note == note)
    }

    /// The drum that a note plays, or none for a note that no voice of a kit answers.
    pub fn drum(&self, pitch: f64) -> Option<&Drum> {
        match self {
            Drums::One(drum) => Some(drum),
            Drums::Kit(_) => self.voice(pitch).map(|voice| &voice.drum),
        }
    }

    /// Whether two notes play the same drum.
    pub fn is_same_drum(&self, pitch: f64, other: f64) -> bool {
        match self {
            Drums::One(_) => true,
            Drums::Kit(_) => pitch.round() == other.round(),
        }
    }

    /// The choke group of the drum that a note plays.
    pub fn choke(&self, pitch: f64) -> Option<i64> {
        self.drum(pitch)?.choke
    }

    /// How loud a note's hit is on each side, or none for one drum, which is mono.
    pub(super) fn sides(&self, pitch: f64) -> Option<Sides> {
        self.voice(pitch).map(|voice| voice.sides)
    }

    pub(super) fn is_stereo(&self) -> bool {
        matches!(self, Drums::Kit(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pan_moves_a_hit_and_keeps_its_power() {
        let (level, tolerance) = (0.5, 1e-6);
        let most = MOST_PAN as f64;
        let middle = sides(level, 0.0);
        assert!((middle.left - level as f32).abs() < tolerance);
        assert!((middle.right - level as f32).abs() < tolerance);
        let hard_left = sides(level, -most);
        assert!(hard_left.right.abs() < tolerance, "{hard_left:?}");
        let hard_right = sides(level, most);
        assert!(hard_right.left.abs() < tolerance, "{hard_right:?}");
        let power = |gains: Sides| gains.left * gains.left + gains.right * gains.right;
        assert!((power(hard_left) - power(middle)).abs() < tolerance);
    }
}
