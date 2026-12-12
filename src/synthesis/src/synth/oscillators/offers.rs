// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What several oscillator types offer the Mod Matrix alike, each declared once: the voice's oscillator to read, and
//! its pitch, pulse width, tuning, level and the settings types share by their index in `type_move`, to move.

use super::{text, type_move};
use crate::constants::spec;
use crate::synth::matrix::offered::{DestinationOffer, MatrixOffers, SourceOffer};
use crate::synth::matrix::{Destination, Source};

pub(crate) const OSC: SourceOffer =
    SourceOffer::new(spec::OSC, text::MSG_OSC_OFFER, Source::Oscillator);
pub(crate) const PITCH: DestinationOffer =
    DestinationOffer::new(spec::PITCH, text::MSG_PITCH_OFFER, Destination::Pitch);
pub(crate) const PULSE_WIDTH: DestinationOffer =
    DestinationOffer::new(spec::PULSE_WIDTH, text::MSG_PULSE_WIDTH_OFFER, Destination::PulseWidth);
pub(crate) const DETUNE: DestinationOffer =
    DestinationOffer::new(spec::DETUNE, text::MSG_DETUNE_OFFER, Destination::Detune);
pub(crate) const FINE: DestinationOffer =
    DestinationOffer::new(spec::FINE, text::MSG_FINE_OFFER, Destination::Fine);
pub(crate) const GRAIN: DestinationOffer = DestinationOffer::new(
    spec::GRAIN,
    text::MSG_GRAIN_OFFER,
    Destination::OfType(type_move::GRAIN),
);
pub(crate) const SPREAD: DestinationOffer = DestinationOffer::new(
    spec::SPREAD,
    text::MSG_SPREAD_OFFER,
    Destination::OfType(type_move::SPREAD),
);

/// What a type of one oscillator gives the Mod Matrix: its oscillator, Osc 1, to read, and its pitch, pulse width,
/// detune and fine to move.
pub(crate) const ONE_OSCILLATOR: MatrixOffers =
    MatrixOffers { sources: &[OSC], destinations: &[PITCH, PULSE_WIDTH, DETUNE, FINE] };
