// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone: one held voice that keeps moving by itself, a ring of two to six oscillators, roughened each cycle and Osc 2
//! bending Osc 1, pulling on each other through an overdriven band-pass that a slow saw and a pulse sweep, a howl at the band's frequency, a clean low-pass a
//! free-running envelope opens and closes, a sub, and a slow wander (`../llamatron_designs/notes/synthesis/DRONE.md`).

pub mod constants;
mod dirt;
mod drift;
mod motion;
pub(crate) mod settings;
mod sound;
mod swarm;
pub(crate) mod text;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use self::settings::{
    DroneBand, DroneDirt, DroneMode, DroneTuning, DroneWave, PulseMultiple, SubOctaves,
};
pub(crate) use self::sound::*;
use super::{
    built, offers, tuned, type_move, Aliasing, GlideSupport, OscillatorEntry, Polyphony,
    Suitability, Tracking,
};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::{declared, MatrixOffers, Part, PartConfig, Unit};

/// The longest Glide, in milliseconds, and where it starts.
pub(crate) const LONGEST_GLIDE_MS: i64 = 2000;
const STARTING_GLIDE_MS: i64 = 250;
/// Interval's and Detune's ends, in half steps and in cents.
pub(crate) const MOST_INTERVAL: i64 = 24;
pub(crate) const MOST_DETUNE: i64 = 50;
const STARTING_INTERVAL: i64 = 7;
const STARTING_DETUNE: i64 = 6;
/// How far Spread sets the swarm's further oscillators about their pitches at most and at the start, in cents.
pub(crate) const MOST_SPREAD: i64 = 50;
const STARTING_SPREAD: i64 = 20;
/// Freq's ends and start, in hertz.
pub const FREQ_HERTZ: (i64, i64) = (40, 6_000);
const STARTING_FREQ: i64 = 350;
/// Env time's and Speed's ends and starts, in tenths of a second; a Speed of 0 pauses the motion.
pub(crate) const ENV_TENTHS: (i64, i64) = (3, 450);
const STARTING_ENV_TENTHS: i64 = 40;
pub(crate) const SPEED_TENTHS: (i64, i64) = (0, 600);
const STARTING_SPEED_TENTHS: i64 = 40;
/// Where each share starts, in percent.
const STARTING_BALANCE: i64 = 50;
const STARTING_PULL: i64 = 35;
const STARTING_RASP: i64 = 20;
const STARTING_CROSS_MOD: i64 = 0;
const STARTING_DIRT: i64 = 60;
const STARTING_RESO: i64 = 55;
const STARTING_HOWL: i64 = 20;
const STARTING_ENV_AMOUNT: i64 = 50;
const STARTING_SUB_LEVEL: i64 = 40;
const STARTING_SWEEP: i64 = -40;
const STARTING_PULSE_AMOUNT: i64 = 50;
const STARTING_SLIDE: i64 = 25;
const STARTING_WANDER: i64 = 35;
const STARTING_PARAMETER_DRIFT: i64 = 35;

pub(crate) static MODE: Setting<ChoiceKind<DroneMode>> = Setting::new(
    constants::MODE,
    crate::synth::text::MSG_MODE,
    ChoiceKind::named(text::MSG_MODE_NAMES),
)
.defaulting_to(DroneMode::Drone);
pub(crate) static GLIDE: Setting<WholeKind> =
    declared::milliseconds(constants::GLIDE, text::MSG_GLIDE, (0, LONGEST_GLIDE_MS))
        .defaulting_to(STARTING_GLIDE_MS);
pub(crate) static GATE: Setting<FlagKind> =
    Setting::new(constants::GATE, text::MSG_GATE, FlagKind).defaulting_to(true);
pub(crate) static OSC1_WAVE: Setting<ChoiceKind<DroneWave>> = Setting::new(
    constants::OSC1_WAVE,
    text::MSG_OSC1_WAVE,
    ChoiceKind::named(text::MSG_WAVE_NAMES),
)
.defaulting_to(DroneWave::Square);
pub(crate) static OSC2_WAVE: Setting<ChoiceKind<DroneWave>> = Setting::new(
    constants::OSC2_WAVE,
    text::MSG_OSC2_WAVE,
    ChoiceKind::named(text::MSG_WAVE_NAMES),
)
.defaulting_to(DroneWave::Triangle);
pub(crate) static INTERVAL: Setting<WholeKind> = declared::bounded(
    constants::INTERVAL,
    text::MSG_INTERVAL,
    (-MOST_INTERVAL, MOST_INTERVAL),
    text::MSG_SEMITONES,
)
.defaulting_to(STARTING_INTERVAL);
pub(crate) static DETUNE: Setting<WholeKind> = declared::bounded(
    constants::DETUNE,
    text::MSG_DETUNE,
    (-MOST_DETUNE, MOST_DETUNE),
    text::MSG_CENTS,
)
.defaulting_to(STARTING_DETUNE);
pub(crate) static BALANCE: Setting<WholeKind> =
    declared::percent(constants::BALANCE, text::MSG_BALANCE, STARTING_BALANCE);
pub(crate) static PULL: Setting<WholeKind> =
    declared::percent(constants::PULL, text::MSG_PULL, STARTING_PULL);
pub(crate) static VOICES: Setting<WholeKind> = Setting::new(
    constants::VOICES,
    text::MSG_VOICES,
    WholeKind::between(swarm::FEWEST_VOICES as i64, swarm::MOST_VOICES as i64),
)
.defaulting_to(swarm::FEWEST_VOICES as i64);
pub(crate) static TUNING: Setting<ChoiceKind<DroneTuning>> =
    Setting::new(constants::TUNING, text::MSG_TUNING, ChoiceKind::named(text::MSG_TUNING_NAMES))
        .defaulting_to(DroneTuning::Unison);
pub(crate) static SPREAD: Setting<WholeKind> = declared::bounded(
    constants::SPREAD,
    crate::synth::text::MSG_SPREAD,
    (0, MOST_SPREAD),
    text::MSG_SPREAD_CENTS,
)
.defaulting_to(STARTING_SPREAD);
pub(crate) static CROSS_MOD: Setting<WholeKind> =
    declared::percent(constants::CROSS_MOD, text::MSG_CROSS_MOD, STARTING_CROSS_MOD);
pub(crate) static RASP: Setting<WholeKind> =
    declared::percent(constants::RASP, text::MSG_RASP, STARTING_RASP);
pub(crate) static DIRT_TYPE: Setting<ChoiceKind<DroneDirt>> = Setting::new(
    constants::DIRT_TYPE,
    text::MSG_DIRT_TYPE,
    ChoiceKind::named(text::MSG_DIRT_TYPE_NAMES),
)
.defaulting_to(DroneDirt::Hard);
pub(crate) static DIRT: Setting<WholeKind> =
    declared::percent(constants::DIRT, text::MSG_DIRT, STARTING_DIRT);
pub(crate) static BAND: Setting<ChoiceKind<DroneBand>> =
    Setting::new(constants::BAND, text::MSG_BAND, ChoiceKind::named(text::MSG_BAND_NAMES))
        .defaulting_to(DroneBand::Growl);
pub(crate) static FREQ: Setting<WholeKind> =
    declared::gauge(constants::FREQ, text::MSG_FREQ, FREQ_HERTZ, Unit::Hertz)
        .defaulting_to(STARTING_FREQ);
pub(crate) static RESO: Setting<WholeKind> =
    declared::percent(constants::RESO, text::MSG_RESO, STARTING_RESO);
pub(crate) static HOWL: Setting<WholeKind> =
    declared::percent(constants::HOWL, text::MSG_HOWL, STARTING_HOWL);
pub(crate) static ENV_TIME: Setting<WholeKind> =
    declared::gauge(constants::ENV_TIME, text::MSG_ENV_TIME, ENV_TENTHS, Unit::TenthSeconds)
        .defaulting_to(STARTING_ENV_TENTHS);
pub(crate) static ENV_AMOUNT: Setting<WholeKind> =
    declared::percent(constants::ENV_AMOUNT, text::MSG_ENV_AMOUNT, STARTING_ENV_AMOUNT);
pub(crate) static SUB: Setting<ChoiceKind<SubOctaves>> =
    Setting::new(constants::SUB, text::MSG_SUB, ChoiceKind::named(text::MSG_SUB_NAMES))
        .defaulting_to(SubOctaves::One);
pub(crate) static SUB_LEVEL: Setting<WholeKind> =
    declared::percent(constants::SUB_LEVEL, text::MSG_SUB_LEVEL, STARTING_SUB_LEVEL);
pub(crate) static SPEED: Setting<WholeKind> =
    declared::gauge(constants::SPEED, text::MSG_SPEED, SPEED_TENTHS, Unit::TenthSeconds)
        .defaulting_to(STARTING_SPEED_TENTHS);
pub(crate) static PULSE: Setting<ChoiceKind<PulseMultiple>> =
    Setting::new(constants::PULSE, text::MSG_PULSE, ChoiceKind::named(text::MSG_PULSE_NAMES))
        .defaulting_to(PulseMultiple::Four);
pub(crate) static SWEEP: Setting<WholeKind> =
    declared::signed_percent(constants::SWEEP, text::MSG_SWEEP).defaulting_to(STARTING_SWEEP);
pub(crate) static PULSE_AMOUNT: Setting<WholeKind> =
    declared::percent(constants::PULSE_AMOUNT, text::MSG_PULSE_AMOUNT, STARTING_PULSE_AMOUNT);
pub(crate) static SLIDE: Setting<WholeKind> =
    declared::percent(constants::SLIDE, text::MSG_SLIDE, STARTING_SLIDE);
pub(crate) static WANDER: Setting<WholeKind> =
    declared::percent(constants::WANDER, text::MSG_WANDER, STARTING_WANDER);
pub(crate) static PARAMETER_DRIFT: Setting<WholeKind> = declared::percent(
    constants::PARAMETER_DRIFT,
    text::MSG_PARAMETER_DRIFT,
    STARTING_PARAMETER_DRIFT,
);

/// What each gauge the Mod Matrix moves is called and where in `OscillatorModulation::of_type` its move lands.
const fn offer(name: &'static str, label: &'static str, index: usize) -> DestinationOffer {
    DestinationOffer::new(name, label, Destination::OfType(index))
}

/// A new Drone has no filter of the Filter tab's: its own band-pass and low-pass are its filters (SYN-31.12).
static PART_CONFIG: PartConfig = PartConfig::Map(&[
    (spec::VOICES, PartConfig::Whole(1)),
    (SoundWords::FILTER, PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))])),
]);

pub static DRONE: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_DRONE_NAME,
    offers: MatrixOffers {
        sources: &[offers::OSC],
        destinations: &[
            offers::PITCH,
            offer(constants::DETUNE, text::MSG_DETUNE_OFFER, type_move::DRONE_DETUNE),
            offer(constants::BALANCE, text::MSG_BALANCE_OFFER, type_move::DRONE_BALANCE),
            offer(constants::PULL, text::MSG_PULL_OFFER, type_move::DRONE_PULL),
            offer(constants::DIRT, text::MSG_DIRT_OFFER, type_move::DRONE_DIRT),
            offer(constants::FREQ, text::MSG_FREQ_OFFER, type_move::DRONE_FREQ),
            offer(constants::RESO, text::MSG_RESO_OFFER, type_move::DRONE_RESO),
            offer(constants::HOWL, text::MSG_HOWL_OFFER, type_move::DRONE_HOWL),
            offer(constants::ENV_AMOUNT, text::MSG_ENV_AMOUNT_OFFER, type_move::DRONE_ENV_AMOUNT),
            offer(constants::SUB_LEVEL, text::MSG_SUB_LEVEL_OFFER, type_move::DRONE_SUB_LEVEL),
            offer(constants::SWEEP, text::MSG_SWEEP_OFFER, type_move::DRONE_SWEEP),
            offer(
                constants::PULSE_AMOUNT,
                text::MSG_PULSE_AMOUNT_OFFER,
                type_move::DRONE_PULSE_AMOUNT,
            ),
            offer(constants::SLIDE, text::MSG_SLIDE_OFFER, type_move::DRONE_SLIDE),
            offer(constants::WANDER, text::MSG_WANDER_OFFER, type_move::DRONE_WANDER),
        ],
    },
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: DRONE.name,
    part: &DRONE,
    build: built::<settings::DroneOscillators>,
    tuning: tuned::<settings::DroneOscillators>,
    editor: SavedObjectAccess::of::<settings::DroneOscillators>(),
    plays: Polyphony::OneVoice,
    range: Suitability::Any,
    suggested_range: Some(29..=107),
    // The energy its notes carry under them is the instrument's own sound (8010 A).
    aliasing: Aliasing::OwnSound,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&PART_CONFIG),
    gain_decibels: 2.3,
};
