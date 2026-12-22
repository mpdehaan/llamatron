// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What several oscillator types offer the Mod Matrix alike, each declared once: what every voice offers, whatever its
//! type (the voice's own wave to read, and its pitch and tuning to move), the same again as Osc 1 where the type has
//! one oscillator, and what some types do, their pulse width, each of two oscillators alone, and the settings types
//! share by their index in `type_move`.

use super::{text, type_move};
use crate::constants::spec;
use crate::synth::matrix::offered::{DestinationOffer, MatrixOffers, SourceOffer};
use crate::synth::matrix::{Destination, Source};

/// What every voice gives the Mod Matrix, since the voice itself, not its oscillators' type, notes the wave it last
/// played and bends the pitch it plays.
pub(crate) const EVERY_VOICE: MatrixOffers = MatrixOffers {
    sources: &[SourceOffer::new(spec::OSC, text::MSG_OSC_OFFER, Source::Oscillator)],
    destinations: &[
        DestinationOffer::new(spec::PITCH, text::MSG_PITCH_OFFER, Destination::Pitch),
        DestinationOffer::new(spec::DETUNE, text::MSG_DETUNE_OFFER, Destination::Detune),
        DestinationOffer::new(spec::FINE, text::MSG_FINE_OFFER, Destination::Fine),
    ],
};
/// What a voice of one oscillator gives as that oscillator, beside what every voice gives: the voice itself, so that a
/// route to Osc 1 made under another type goes on.
pub(crate) const ONE_OSCILLATOR: MatrixOffers = MatrixOffers {
    sources: &[SourceOffer::new(spec::OSC1, text::MSG_OSC1_OFFER, Source::Oscillator)],
    destinations: &[
        DestinationOffer::new(spec::OSC1_PITCH, text::MSG_OSC1_PITCH_OFFER, Destination::Pitch),
        DestinationOffer::new(spec::OSC1_DETUNE, text::MSG_OSC1_DETUNE_OFFER, Destination::Detune),
        DestinationOffer::new(spec::OSC1_FINE, text::MSG_OSC1_FINE_OFFER, Destination::Fine),
    ],
};
pub(crate) const ONE_OSCILLATOR_PULSE_WIDTH: DestinationOffer = DestinationOffer::new(
    spec::OSC1_PULSE_WIDTH,
    text::MSG_OSC1_PULSE_WIDTH_OFFER,
    Destination::PulseWidth,
);
pub(crate) const PULSE_WIDTH: DestinationOffer =
    DestinationOffer::new(spec::PULSE_WIDTH, text::MSG_PULSE_WIDTH_OFFER, Destination::PulseWidth);
/// The pitch and the tuning of Osc 1 and of Osc 2 alone, of a type whose oscillators are tuned one by one.
pub(crate) const OSC1_PITCH: DestinationOffer =
    DestinationOffer::new(spec::OSC1_PITCH, text::MSG_OSC1_PITCH_OFFER, Destination::OscPitch(0));
pub(crate) const OSC1_DETUNE: DestinationOffer = DestinationOffer::new(
    spec::OSC1_DETUNE,
    text::MSG_OSC1_DETUNE_OFFER,
    Destination::OscDetune(0),
);
pub(crate) const OSC1_FINE: DestinationOffer =
    DestinationOffer::new(spec::OSC1_FINE, text::MSG_OSC1_FINE_OFFER, Destination::OscFine(0));
pub(crate) const OSC2_PITCH: DestinationOffer =
    DestinationOffer::new(spec::OSC2_PITCH, text::MSG_OSC2_PITCH_OFFER, Destination::OscPitch(1));
pub(crate) const OSC2_DETUNE: DestinationOffer = DestinationOffer::new(
    spec::OSC2_DETUNE,
    text::MSG_OSC2_DETUNE_OFFER,
    Destination::OscDetune(1),
);
pub(crate) const OSC2_FINE: DestinationOffer =
    DestinationOffer::new(spec::OSC2_FINE, text::MSG_OSC2_FINE_OFFER, Destination::OscFine(1));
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
