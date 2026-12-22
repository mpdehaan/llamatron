// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone as a patch compiles it and as a voice plays it: its sound, and beside it, while an edit's glide runs, the sound
//! the edit replaced, fading out, so that no setting, choice or count changed while a note sounds is heard as a step.

use llamatron_math::constants::units::PAIR;

use super::settings::DroneOscillators;
use super::sound::{DroneSound, DroneVoice};
use crate::dsp::smoother::SETTLED;
use crate::synth::oscillators::{OscillatorSample, OscillatorState, SampledNote};

/// Drone as a patch compiles it.
pub struct Drone {
    sound: DroneSound,
    replaced: Option<ReplacedSound>,
}

/// The sound an edit replaced, the share of a voice it plays as the edit's glide starts, and the stage of its fade.
#[derive(Clone, Copy)]
struct ReplacedSound {
    sound: DroneSound,
    share: f64,
    stage: FadeStage,
}

/// Whether an edit starts a fade, or finds one an earlier edit started still going on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FadeStage {
    Starts,
    GoesOn,
}

/// What a voice of Drone keeps from sample to sample: its voice, and the same voice as the replaced sound plays it on,
/// where the edit found it sounding.
#[derive(Clone, Copy, Default)]
pub(crate) struct DroneState {
    voice: DroneVoice,
    replaced: Option<DroneVoice>,
}

impl Drone {
    pub(crate) fn compiled(settings: &DroneOscillators, rate: f64) -> Drone {
        Drone { sound: DroneSound::compiled(settings, rate), replaced: None }
    }

    /// Set the instrument's parts apart from another's by its number.
    pub(crate) fn seed(&mut self, number: u64) {
        self.sound.seed(number);
    }

    /// Set a voice going as its note begins, playing this sound alone.
    pub(crate) fn free_run(&self, state: &mut OscillatorState, random: f64) {
        state.drone = DroneState { voice: self.sound.begin(random), replaced: None };
    }

    /// Fade from the Drone an edit replaces, with as much of that edit's own glide left: from its sound where this one
    /// differs, else from the one it was still fading from.
    pub(crate) fn glide_from(&mut self, old: &Drone, left: f64) {
        self.replaced = if old.sound == self.sound {
            let earlier = old.replaced.filter(|replaced| replaced.share * left > SETTLED);
            earlier.map(|replaced| ReplacedSound {
                share: replaced.share * left,
                stage: FadeStage::GoesOn,
                ..replaced
            })
        } else {
            Some(ReplacedSound { sound: old.sound, share: 1.0, stage: FadeStage::Starts })
        };
    }

    /// Ready a voice carried into this sound while it sounds: it goes on in both sounds from where it stood.
    pub(crate) fn carry(&self, state: &mut OscillatorState) {
        let drone = &mut state.drone;
        let starting = self.replaced.filter(|replaced| replaced.stage == FadeStage::Starts);
        if let Some(replaced) = starting {
            drone.replaced = Some(drone.voice);
            self.sound.carry(&mut drone.voice, &replaced.sound);
        }
    }

    /// One sample of the voice, its left and right.
    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> OscillatorSample {
        let DroneState { voice, replaced: fading } = &mut state.drone;
        let [left, right] = self.sound.sample(voice, &note);
        state.sides[0] = voice.osc1_wave();
        if note.edit_left == SETTLED {
            return OscillatorSample::stereo(left, right);
        }
        let (Some(replaced), Some(fading)) = (&self.replaced, fading) else {
            return OscillatorSample::stereo(left, right);
        };
        let share = replaced.share * note.edit_left;
        let old: [f64; PAIR] = replaced.sound.sample(fading, &note);
        let faded = |new: f64, old: f64| new + (old - new) * share;
        OscillatorSample::stereo(faded(left, old[0]), faded(right, old[1]))
    }
}
