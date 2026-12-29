// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amplifier as a block plays it: the level in as volts, the preamp and the power stage at the fast rate, the
//! supply, the cabinet and the microphone, and one level out.
//!
//! The level out is one number for the settings as they are, the same for every sample, so that how loud a note is
//! still follows how hard it was played. It is read from the model's table and never follows the sound.

use llamatron_core::editing::described::HasSettings;

use super::cabinets::PlayingCabinet;
use super::controls::{points_around, Control, GlidingControls};
use super::microphone::Microphone;
use super::models::{MakeUpTable, ModelParts, MAKE_UP_POINTS};
use super::power_stage::PowerStage;
use super::settings::AmplifierEffect;
use super::supply::Supply;
use super::tone_filters::ToneFilters;
use super::{CABINET, MODEL};
use crate::dsp::circuit::Circuit;
use crate::dsp::decibel_gain;
use crate::dsp::oversample::StackedHalfbands;
use crate::dsp::passive_network::flushed_finite;
use crate::dsp::smoother::TwoPoleSmoother;
use crate::dsp::volts::InputVolts;

/// How many samples pass between two looks at the states, and between two moves of a control that glides: so few that its
/// steps are not heard in what the capacitors still store after a loud sound.
const FRAMES_A_STEP: usize = 8;
const FRAMES_A_MOVE: usize = 2;
/// How long the level out takes to reach a new place, in seconds.
const LEVEL_SECONDS: f64 = 0.002;
/// Under this level, for this long in seconds, the sound has ended, and everything goes back to rest: 120 dB under a
/// sample of 1.0.
const ENDED_LEVEL: f64 = 1e-6;
const ENDED_SECONDS: f64 = 0.1;
/// How long after its input has fallen silent it may still sound, in seconds: its capacitors empty by then.
const TAIL_SECONDS: f64 = 1.0;

/// The make-up in decibels through a cabinet for the controls as they are, straight between the points of the model's
/// table.
fn make_up_decibels(table: &MakeUpTable, controls: &GlidingControls) -> f64 {
    let (gain, gain_share) = points_around(controls.share(Control::Gain), MAKE_UP_POINTS);
    let (master, master_share) = points_around(controls.share(Control::Master), MAKE_UP_POINTS);
    let along =
        |row: &[f64; MAKE_UP_POINTS]| row[master] + (row[master + 1] - row[master]) * master_share;
    along(&table[gain]) + (along(&table[gain + 1]) - along(&table[gain])) * gain_share
}

/// The Amplifier as it plays.
pub(crate) struct GuitarAmplifier {
    model: &'static ModelParts,
    input: InputVolts,
    controls: GlidingControls,
    halfbands: StackedHalfbands,
    preamp: Circuit,
    /// The preamp's last volts at the fast rate, which the power stage takes with the next: neither waits for the other
    /// within a sample, so that the processor works on both at once.
    between: f64,
    power: PowerStage,
    supply: Supply,
    speaker: Option<(PlayingCabinet, Microphone)>,
    tone_filters: ToneFilters,
    level_out: TwoPoleSmoother,
    frames_to_step: usize,
    /// How many samples in a row have been under the level of an ended sound, and how many end it.
    quiet_frames: usize,
    ending_frames: usize,
    tail_frames: usize,
}

impl GuitarAmplifier {
    /// The Amplifier of its settings, for a sound whose volts are given, at a rate.
    pub(crate) fn new(effect: &AmplifierEffect, input: InputVolts, rate: f64) -> GuitarAmplifier {
        let model = effect.get(&MODEL).parts();
        let cabinet = effect.get(&CABINET).parts();
        let controls = GlidingControls::new(effect, rate / FRAMES_A_MOVE as f64);
        let place = controls.share(Control::MicPosition);
        let fast_rate = rate * (1_usize << model.doublings) as f64;
        let load = cabinet.map(|cabinet| &cabinet.load);
        let presence = controls.share(Control::Presence);
        let mut amplifier = GuitarAmplifier {
            model,
            input,
            controls,
            halfbands: StackedHalfbands::default(),
            preamp: Circuit::new(model.elements, &controls.preamp(), fast_rate),
            between: 0.0,
            power: PowerStage::new(&model.power, load, presence, fast_rate),
            supply: Supply::new(&model.supply, rate),
            speaker: cabinet.map(|cabinet| {
                (PlayingCabinet::new(cabinet, place, rate), Microphone::new(place, rate))
            }),
            tone_filters: ToneFilters::new(&model.tone_filters, &controls, rate),
            level_out: TwoPoleSmoother::at(0.0, LEVEL_SECONDS, rate),
            frames_to_step: 0,
            quiet_frames: 0,
            ending_frames: (ENDED_SECONDS * rate) as usize,
            tail_frames: (TAIL_SECONDS * rate) as usize,
        };
        amplifier.level_out = TwoPoleSmoother::at(amplifier.make_up(), LEVEL_SECONDS, rate);
        amplifier.set_bass_drive();
        amplifier
    }

    /// Sets the gain that the sound has after the effects, by which its samples are volts.
    pub(crate) fn set_gain_after(&mut self, gain: f64) {
        self.input = InputVolts::new(gain);
    }

    /// How many samples it sounds on after its input falls silent.
    pub(crate) fn tail_samples(&self) -> usize {
        self.tail_frames
    }

    /// What the level out is multiplied by for the controls as they are, with a cabinet or with none.
    fn make_up(&self) -> f64 {
        let through_cabinet = make_up_decibels(&self.model.make_up, &self.controls);
        let more = if self.speaker.is_none() { self.model.more_with_no_cabinet } else { 0.0 };
        decibel_gain(through_cabinet + more)
    }

    /// One sample through the amplifier.
    #[inline]
    pub(crate) fn process(&mut self, sample: f64) -> f64 {
        if self.frames_to_step == 0 {
            self.frames_to_step = FRAMES_A_STEP;
            self.step();
        }
        if self.frames_to_step.is_multiple_of(FRAMES_A_MOVE) && self.controls.are_moving() {
            self.controls.advance();
            self.set_controls();
        }
        self.frames_to_step -= 1;
        let bottom = self.supply.power_share();
        let shares = self.supply.preamp_shares();
        let (preamp, power, between) = (&mut self.preamp, &mut self.power, &mut self.between);
        let doublings = self.model.doublings;
        let volts = self.input.to_volts(sample);
        let level = self.halfbands.run(doublings, volts, &mut |volts| {
            let level = power.process(*between, bottom);
            *between = preamp.process(volts, &shares);
            level
        });
        self.supply.advance(self.power.take_drawn(1 << doublings));
        let heard = self.process_speaker(level);
        let out = self.input.to_sample(heard * self.level_out.next_value());
        self.quiet_frames = if out.abs() < ENDED_LEVEL { self.quiet_frames + 1 } else { 0 };
        out
    }

    /// One sample of the level at the speaker to what is heard of it: through the cabinet and the microphone, where there
    /// is a cabinet, and the tone controls' filters.
    #[inline]
    fn process_speaker(&mut self, level: f64) -> f64 {
        let heard = match &mut self.speaker {
            Some((cabinet, microphone)) => microphone.process(cabinet.process(level)),
            None => level,
        };
        self.tone_filters.process(heard)
    }

    /// One sample, in volts, from the network of the tone controls to what is heard, past the stages before it.
    pub(super) fn process_from_tone_network(&mut self, volts: f64) -> f64 {
        let (preamp, power) = (&mut self.preamp, &mut self.power);
        let level = self.halfbands.run(self.model.doublings, volts, &mut |volts| {
            power.process(preamp.process_tone_network(volts), 1.0)
        });
        self.process_speaker(level)
    }

    /// What is done every few samples: the states are flushed, and a sound that has ended leaves everything at rest.
    fn step(&mut self) {
        if self.quiet_frames >= self.ending_frames {
            self.settle();
        }
        self.preamp.flush();
        self.between = flushed_finite(self.between);
        self.power.flush();
        if let Some((cabinet, microphone)) = &mut self.speaker {
            cabinet.flush();
            microphone.flush();
        }
        self.tone_filters.flush();
    }

    /// Moves Bass drive after the preamp: at the output tubes and at the speaker's cone.
    fn set_bass_drive(&mut self) {
        let drive = self.controls.share(Control::BassDrive);
        self.power.set_bass_drive(drive);
        if let Some((cabinet, _)) = &mut self.speaker {
            cabinet.set_bass_drive(drive);
        }
    }

    /// Moves every part to where the controls are.
    fn set_controls(&mut self) {
        self.preamp.set_controls(&self.controls.preamp());
        self.set_bass_drive();
        self.power.set_presence(self.controls.share(Control::Presence));
        let place = self.controls.share(Control::MicPosition);
        if let Some((cabinet, microphone)) = &mut self.speaker {
            cabinet.set_microphone(place);
            microphone.set_place(place);
        }
        self.tone_filters.set_controls(&self.controls);
        self.level_out.set_target(self.make_up());
    }

    /// Goes on from the Amplifier that an edit replaces: its controls glide from where they were, and the parts that
    /// are the same go on from their states.
    pub(crate) fn carry(&mut self, from: &mut GuitarAmplifier) {
        self.controls.carry(&from.controls);
        self.set_controls();
        self.level_out.carry(&from.level_out);
        self.halfbands = from.halfbands;
        self.preamp.carry(&from.preamp);
        self.between = from.between;
        self.power.carry(&from.power);
        self.supply.carry(&from.supply);
        if let (Some((cabinet, microphone)), Some((old_cabinet, old_microphone))) =
            (&mut self.speaker, &mut from.speaker)
        {
            cabinet.carry(old_cabinet);
            microphone.carry(old_microphone);
        }
        self.tone_filters.carry(&from.tone_filters);
    }

    /// Everything that stores the sound back to rest.
    fn settle(&mut self) {
        self.halfbands = StackedHalfbands::default();
        self.preamp.reset();
        self.between = 0.0;
        self.power.reset();
        self.supply.reset();
        if let Some((cabinet, microphone)) = &mut self.speaker {
            cabinet.reset();
            microphone.reset();
        }
        self.tone_filters.reset();
        self.quiet_frames = 0;
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.settle();
        self.frames_to_step = 0;
    }
}
