// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an instrument of drums plays: one drum on every note, or a kit whose voices each answer a note of their own.

use std::f64::consts::{FRAC_PI_4, SQRT_2};

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;
use llamatron_synthesis::dsp::PERCENT;
use llamatron_synthesis::synth::oscillators::drum_voice::KNOBS;
use llamatron_synthesis::synth::oscillators::kit::{
    Kit, KitVoiceSettings, LEVEL, MOST_PAN, NOTE, PAN,
};

use crate::instrument::patch::drum::Drum;

/// The gains of a hit on the left and the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StereoGains {
    pub(super) left: f32,
    pub(super) right: f32,
}

/// One voice of a kit: its drum, the note that plays it, and how loud it is on each side.
#[derive(Clone)]
pub(crate) struct KitVoice {
    drum: Drum,
    note: i64,
    sides: StereoGains,
}

/// The drums of an instrument.
#[derive(Clone)]
pub(crate) enum Drums {
    One(Drum),
    Kit(Vec<KitVoice>),
}

/// A level and a pan as gains. The pan keeps a hit's power as it moves, and the middle plays it at its own level.
fn sides(level: f64, pan: f64) -> StereoGains {
    let hard = (pan / MOST_PAN as f64).clamp(-1.0, 1.0);
    let angle = (1.0 + hard) * FRAC_PI_4;
    StereoGains {
        left: (level * SQRT_2 * angle.cos()) as f32,
        right: (level * SQRT_2 * angle.sin()) as f32,
    }
}

impl KitVoice {
    /// The voice a spec describes; none for one that answers no note.
    fn compiled(spec: &Data) -> Option<KitVoice> {
        let voice = KitVoiceSettings::from_data(spec);
        let note = voice.own(&NOTE)?;
        let level = voice.get(&LEVEL) as f64 / PERCENT;
        // A voice's hits seed their noise from the knobs it writes, so that one leaving them out is heard apart.
        let knobs = voice.own(&KNOBS).unwrap_or_default();
        Some(KitVoice {
            // A kit's voice plays at its own pitch, on its own note.
            drum: Drum::compiled(&voice, knobs, note as f64),
            note,
            sides: sides(level, voice.get(&PAN) as f64),
        })
    }
}

impl Drums {
    /// A kit's voices, each slot's starting voice where its part lists fewer.
    pub(super) fn kit(oscillators: &Data) -> Drums {
        let voices = Kit::of(oscillators).voices_data();
        let voices = voices.as_list().unwrap_or_default();
        Drums::Kit(voices.iter().filter_map(KitVoice::compiled).collect())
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
    pub(crate) fn drum(&self, pitch: f64) -> Option<&Drum> {
        match self {
            Drums::One(drum) => Some(drum),
            Drums::Kit(_) => self.voice(pitch).map(|voice| &voice.drum),
        }
    }

    /// Whether two notes play the same drum.
    pub(crate) fn is_same_drum(&self, pitch: f64, other: f64) -> bool {
        match self {
            Drums::One(_) => true,
            Drums::Kit(_) => pitch.round() == other.round(),
        }
    }

    /// The choke group of the drum that a note plays.
    pub(crate) fn choke(&self, pitch: f64) -> Option<i64> {
        self.drum(pitch)?.choke
    }

    /// How loud a note's hit is on each side, or none for one drum, which is mono.
    pub(super) fn sides(&self, pitch: f64) -> Option<StereoGains> {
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
        let power = |gains: StereoGains| gains.left * gains.left + gains.right * gains.right;
        assert!((power(hard_left) - power(middle)).abs() < tolerance);
    }
}
