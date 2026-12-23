// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone as a patch compiles it and as a voice plays it: its sound, and beside it, while an edit's glide runs, the sound
//! the edit replaced, fading out, and one an edit just before it replaced, so that no setting, choice or count changed
//! while a note sounds is heard as a step.

use llamatron_math::constants::units::PAIR;

use super::settings::DroneOscillators;
use super::sound::{DroneSound, DroneVoice};
use crate::dsp::smoother::SETTLED;
use crate::synth::oscillators::{OscillatorSample, OscillatorState, SampledNote};

/// How many replaced sounds fade at once: the last edit's, and the one before it where that was still fading.
const MOST_REPLACED: usize = 2;

/// Drone as a patch compiles it.
pub struct Drone {
    sound: DroneSound,
    /// The sounds edits replaced that still fade, the newest first, each fading into the one before it in the list and
    /// the newest into this sound.
    replaced: [Option<ReplacedSound>; MOST_REPLACED],
    stage: FadeStage,
}

/// A sound an edit replaced, and the share of a voice it plays, over the sound it fades into, as the last edit's glide
/// starts.
#[derive(Clone, Copy)]
struct ReplacedSound {
    sound: DroneSound,
    share: f64,
}

/// Whether the last edit starts a fade, or leaves the sound as it was, any fade an earlier one started going on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FadeStage {
    Starts,
    GoesOn,
}

/// What a voice of Drone has from sample to sample: its voice, and the same voice as each replaced sound plays it on,
/// where the edit found it sounding.
#[derive(Clone, Copy, Default)]
pub(crate) struct DroneState {
    voice: DroneVoice,
    replaced: [Option<DroneVoice>; MOST_REPLACED],
}

/// A sound's left and right with a share of another's in their place.
#[inline]
fn blended(sound: [f64; PAIR], other: [f64; PAIR], share: f64) -> [f64; PAIR] {
    std::array::from_fn(|side| sound[side] + (other[side] - sound[side]) * share)
}

impl Drone {
    pub(crate) fn compiled(settings: &DroneOscillators, rate: f64) -> Drone {
        Drone {
            sound: DroneSound::compiled(settings, rate),
            replaced: [None; MOST_REPLACED],
            stage: FadeStage::GoesOn,
        }
    }

    /// Set the instrument's parts apart from another's by its number.
    pub(crate) fn seed(&mut self, number: u64) {
        self.sound.seed(number);
    }

    /// Set a voice going as its note begins, playing this sound alone.
    pub(crate) fn free_run(&self, state: &mut OscillatorState, random: f64) {
        state.drone =
            DroneState { voice: self.sound.begin(random), replaced: [None; MOST_REPLACED] };
    }

    /// Fade from the Drone an edit replaces, with as much of that edit's own glide left: from its sound where this one
    /// differs, and on from what it was still fading from. Of three edits within one fade the first one's is dropped.
    pub(crate) fn glide_from(&mut self, old: &Drone, left: f64) {
        let still_fading = old.replaced.map(|replaced| {
            let replaced = replaced?;
            let share = replaced.share * left;
            (share > SETTLED).then_some(ReplacedSound { share, ..replaced })
        });
        if old.sound == self.sound {
            (self.replaced, self.stage) = (still_fading, FadeStage::GoesOn);
        } else {
            let newest = ReplacedSound { sound: old.sound, share: 1.0 };
            (self.replaced, self.stage) = ([Some(newest), still_fading[0]], FadeStage::Starts);
        }
    }

    /// Ready a voice carried into this sound while it sounds: it goes on from where it stood in this sound and in each
    /// that still fades.
    pub(crate) fn carry(&self, state: &mut OscillatorState) {
        let drone = &mut state.drone;
        let [Some(newest), _] = &self.replaced else { return };
        if self.stage == FadeStage::Starts {
            drone.replaced = [Some(drone.voice), drone.replaced[0]];
            self.sound.carry(&mut drone.voice, &newest.sound);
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
        let own: [f64; PAIR] = self.sound.sample(voice, &note);
        state.sides[0] = voice.osc1_wave();
        if note.edit_left == SETTLED {
            return OscillatorSample::stereo(own[0], own[1]);
        }
        // From the oldest to the newest, what is heard of the replaced sounds and the share of it in the next.
        let mut faded: Option<([f64; PAIR], f64)> = None;
        for (replaced, fading) in self.replaced.iter().zip(fading).rev() {
            let (Some(replaced), Some(fading)) = (replaced, fading) else { continue };
            let sound: [f64; PAIR] = replaced.sound.sample(fading, &note);
            let heard = faded.map_or(sound, |(older, share)| blended(sound, older, share));
            faded = Some((heard, replaced.share * note.edit_left));
        }
        let [left, right] = faded.map_or(own, |(older, share)| blended(own, older, share));
        OscillatorSample::stereo(left, right)
    }
}
