// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! SID: the home computer chip's voice, its four waves, ring modulation and sync, and an arpeggio of its own.

pub(crate) mod arpeggio;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::{marks, synths};

use self::arpeggio::{ArpeggioKind, MOST_INTERVAL};
pub(crate) use self::sound::*;
use super::{built, offers, tuned, GlideSupport, OscillatorEntry, Polyphony, SidWave, Suitability};
use crate::constants::spec;
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::{declared, MatrixOffers, Part};

/// The pulse's width it starts on, in percent of a cycle: a square; and the half steps its second oscillator starts
/// from the first: a fifth.
const STARTING_PULSE_WIDTH: i64 = 50;
const STARTING_INTERVAL: i64 = 7;

pub(crate) static WAVE: SettingDeclaration<ChoiceKind<SidWave>> = SettingDeclaration::new(
    spec::WAVE,
    text::MSG_WAVE,
    ChoiceKind::named(text::MSG_SID_WAVE_NAMES),
)
.defaulting_to(SidWave::Pulse);
pub(crate) static PULSE_WIDTH: SettingDeclaration<WholeKind> =
    declared::percent(spec::PULSE_WIDTH, text::MSG_PULSE_WIDTH, STARTING_PULSE_WIDTH);
pub(crate) static RING_ON: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::RING_ON, text::MSG_RING_ON, FlagKind);
pub(crate) static SYNC_ON: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::SYNC_ON, text::MSG_SYNC_ON, FlagKind);
pub(crate) static INTERVAL: SettingDeclaration<WholeKind> = declared::bounded(
    spec::INTERVAL,
    text::MSG_INTERVAL,
    (-MOST_INTERVAL, MOST_INTERVAL),
    marks::MSG_SEMITONES_SHOWN,
)
.defaulting_to(STARTING_INTERVAL);
pub(crate) static ARPEGGIO: SettingDeclaration<ArpeggioKind> =
    SettingDeclaration::new(spec::ARPEGGIO, text::MSG_ARPEGGIO, ArpeggioKind)
        .short(synths::MSG_ARPEGGIO_LABEL);

pub(crate) static SID: Part = Part {
    name: spec::SID,
    shown_name: text::MSG_SID_NAME,
    offers: MatrixOffers {
        sources: &[offers::OSC],
        destinations: &[
            offers::PITCH,
            offers::PULSE_WIDTH,
            offers::DETUNE,
            offers::FINE,
            DestinationOffer::new(spec::INTERVAL, text::MSG_INTERVAL_OFFER, Destination::Interval),
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: SID.name,
    part: &SID,
    build: built::<settings::SidOscillators>,
    tuning: tuned::<settings::SidOscillators>,
    editor: SavedObjectAccess::of::<settings::SidOscillators>(),
    plays: Polyphony::Voices,
    range: Suitability::Any,
    glide: GlideSupport::Never,
    part_config: None,
    voices: Some(1),
};
