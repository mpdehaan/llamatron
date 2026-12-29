// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amplifier's controls as they glide to where its settings put them.

use llamatron_core::editing::described::HasSettings;

use super::settings::AmplifierEffect;
use super::{BASS, BASS_DRIVE, GAIN, MASTER, MIC_POSITION, MIDDLE, PRESENCE, TREBLE};
use crate::dsp::circuit::{CircuitControl, CircuitControls};
use crate::dsp::smoother::{TwoPoleSmoother, GLIDE_SECONDS};
use crate::dsp::PERCENT;

/// The controls that glide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Control {
    Gain,
    BassDrive,
    Bass,
    Middle,
    Treble,
    Presence,
    Master,
    MicPosition,
}
const GLIDING: usize = 8;

/// The controls as they glide, each from 0 to 100.
#[derive(Clone, Copy)]
pub(super) struct GlidingControls([TwoPoleSmoother; GLIDING]);

impl GlidingControls {
    /// The controls at an effect's settings, moved some times a second.
    pub(super) fn new(effect: &AmplifierEffect, moves_a_second: f64) -> GlidingControls {
        let settings =
            [&GAIN, &BASS_DRIVE, &BASS, &MIDDLE, &TREBLE, &PRESENCE, &MASTER, &MIC_POSITION];
        GlidingControls(settings.map(|setting| {
            let value = effect.get(setting) as f64;
            TwoPoleSmoother::at(value, GLIDE_SECONDS, moves_a_second)
        }))
    }

    fn value(&self, control: Control) -> f64 {
        self.0[control as usize].value()
    }

    /// Where a control is, from 0 to 1.
    pub(super) fn share(&self, control: Control) -> f64 {
        self.value(control) / PERCENT
    }

    pub(super) fn are_moving(&self) -> bool {
        self.0.iter().any(TwoPoleSmoother::is_moving)
    }

    pub(super) fn advance(&mut self) {
        for control in &mut self.0 {
            control.next_value();
        }
    }

    /// Goes on from where the controls that an edit replaces are.
    pub(super) fn carry(&mut self, from: &GlidingControls) {
        for (own, old) in self.0.iter_mut().zip(&from.0) {
            own.carry(old);
        }
    }

    /// The controls that move the preamp.
    pub(super) fn preamp(&self) -> CircuitControls {
        CircuitControls::default()
            .with(CircuitControl::Gain, self.value(Control::Gain))
            .with(CircuitControl::BassDrive, self.value(Control::BassDrive))
            .with(CircuitControl::Bass, self.value(Control::Bass))
            .with(CircuitControl::Middle, self.value(Control::Middle))
            .with(CircuitControl::Treble, self.value(Control::Treble))
            .with(CircuitControl::Master, self.value(Control::Master))
    }
}

/// The two points of a table of evenly spaced places around a control from 0 to 1, and how far it is from the first to
/// the second.
pub(super) fn points_around(share: f64, points: usize) -> (usize, f64) {
    let last = points - 1;
    let along = share * last as f64;
    let point = (along as usize).min(last - 1);
    (point, along - point as f64)
}
