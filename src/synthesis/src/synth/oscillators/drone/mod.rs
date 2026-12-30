// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone: one held voice that keeps moving by itself, a ring of two to six oscillators, roughened each cycle, bending
//! each other's pitches and pulling on each other, through an overdriven band-pass of one peak or two that a slow sweep,
//! pulses and Evolve move, a howl at the band's frequency, a clean low-pass a free-running envelope opens and closes, a
//! sub, and a slow drift of everything (`../llamatron_designs/notes/synthesis/DRONE.md`).

mod band;
pub mod constants;
mod dirt;
mod drift;
mod edit_fade;
mod gauges;
mod motion;
mod pictures;
mod presets;
pub(crate) mod settings;
mod sound;
mod swarm;
pub(crate) mod text;

use std::sync::OnceLock;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::shown;

pub(crate) use self::edit_fade::{Drone, DroneState};
use self::gauges::DroneGauge;
pub(crate) use self::gauges::MATRIX_GAUGES;
use self::settings::{DroneAccent, DroneBand, DroneDirt, DroneTuning, SubOctaves};
use super::pictures::long_note;
use super::{
    built, no_techniques, offers, text as shared, tuned, tuning, Aliasing, GlideSupport,
    OscillatorCount, OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::matrix::offered::{DestinationOffer, SourceOffer};
use crate::synth::matrix::{Destination, Source};
use crate::{declared, MatrixOffers, Part, PartConfig, Unit};

/// The longest Glide, in milliseconds, and where it starts.
pub(crate) const LONGEST_GLIDE_MS: i64 = 2000;
const STARTING_GLIDE_MS: i64 = 250;
/// Interval's end either way and its start, in half steps, and where Tune starts, in cents.
pub(crate) const MOST_INTERVAL: i64 = 24;
const STARTING_INTERVAL: i64 = 7;
const STARTING_TUNE: i64 = 6;
/// How far Spread sets the swarm's further oscillators about their pitches at most and at the start, in cents.
pub(crate) const MOST_SPREAD: i64 = 50;
const STARTING_SPREAD: i64 = 20;
/// Freq's ends and start, in hertz.
pub const FREQ_HERTZ: (i64, i64) = (40, 6_000);
const STARTING_FREQ: i64 = 350;
/// Env time's and Speed's ends and starts, in tenths of a second: Speed's longest cycle is ten minutes, and at 0 it
/// pauses the motion.
pub(crate) const ENV_TENTHS: (i64, i64) = (3, 450);
const STARTING_ENV_TENTHS: i64 = 40;
pub(crate) const SPEED_TENTHS: (i64, i64) = (0, 6_000);
const STARTING_SPEED_TENTHS: i64 = 40;
/// How many pulses fall in a cycle of the sweep at the fewest, the most and the start.
const PULSE_COUNTS: (i64, i64) = (1, 16);
const STARTING_PULSES: i64 = 4;
/// Where each share starts, in percent: Osc 1 a square and Osc 2 a triangle; what bends, bites, talks, evolves and adds
/// a second peak at none.
const STARTING_SHAPE1: i64 = 67;
const STARTING_SHAPE2: i64 = 0;
const STARTING_BALANCE: i64 = 50;
const STARTING_TANGLE: i64 = 0;
const STARTING_LEAN: i64 = 0;
const STARTING_PULL: i64 = 35;
const STARTING_RASP: i64 = 20;
const STARTING_DIRT: i64 = 60;
const STARTING_RESO: i64 = 55;
const STARTING_HOWL: i64 = 20;
const STARTING_SPACING: i64 = 0;
const STARTING_ENV_AMOUNT: i64 = 50;
const STARTING_ENV_LEAN: i64 = 50;
const STARTING_SUB: i64 = 40;
const STARTING_SWEEP: i64 = -40;
const STARTING_SWEEP_SHAPE: i64 = 0;
const STARTING_EVOLVE: i64 = 0;
const STARTING_DRIFT: i64 = 35;
const STARTING_PULSE_AMOUNT: i64 = 50;
const STARTING_SWELL: i64 = 50;
const STARTING_BITE: i64 = 0;
const STARTING_TALK: i64 = 0;

pub(crate) static GLIDE: Setting<WholeKind> =
    declared::milliseconds(constants::GLIDE, text::MSG_GLIDE, (0, LONGEST_GLIDE_MS))
        .defaulting_to(STARTING_GLIDE_MS);
pub(crate) static SHAPE1: Setting<WholeKind> =
    declared::percent(constants::SHAPE1, text::MSG_SHAPE1, STARTING_SHAPE1);
pub(crate) static SHAPE2: Setting<WholeKind> =
    declared::percent(constants::SHAPE2, text::MSG_SHAPE2, STARTING_SHAPE2);
pub(crate) static INTERVAL: Setting<WholeKind> = declared::bounded(
    constants::INTERVAL,
    text::MSG_INTERVAL,
    (-MOST_INTERVAL, MOST_INTERVAL),
    text::MSG_SEMITONES,
)
.defaulting_to(STARTING_INTERVAL);
pub(crate) static TUNE: Setting<WholeKind> =
    tuning::tune(spec::OSC2_TUNE, shared::MSG_TUNE).defaulting_to(STARTING_TUNE);
pub(crate) static FINE: Setting<WholeKind> = tuning::fine(spec::OSC2_FINE, shared::MSG_FINE);
pub(crate) static BALANCE: Setting<WholeKind> =
    declared::percent(constants::BALANCE, text::MSG_BALANCE, STARTING_BALANCE);
pub(crate) static TANGLE: Setting<WholeKind> =
    declared::percent(constants::TANGLE, text::MSG_TANGLE, STARTING_TANGLE);
pub(crate) static LEAN: Setting<WholeKind> =
    declared::signed_percent(constants::LEAN, text::MSG_LEAN).defaulting_to(STARTING_LEAN);
pub(crate) static RASP: Setting<WholeKind> =
    declared::percent(constants::RASP, text::MSG_RASP, STARTING_RASP);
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
pub(crate) static PULL: Setting<WholeKind> =
    declared::percent(constants::PULL, text::MSG_PULL, STARTING_PULL);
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
pub(crate) static SPACING: Setting<WholeKind> =
    declared::percent(constants::SPACING, text::MSG_SPACING, STARTING_SPACING);
pub(crate) static ENV_TIME: Setting<WholeKind> =
    declared::gauge(constants::ENV_TIME, text::MSG_ENV_TIME, ENV_TENTHS, Unit::TenthSeconds)
        .defaulting_to(STARTING_ENV_TENTHS);
pub(crate) static ENV_AMOUNT: Setting<WholeKind> =
    declared::percent(constants::ENV_AMOUNT, text::MSG_ENV_AMOUNT, STARTING_ENV_AMOUNT);
pub(crate) static ENV_LEAN: Setting<WholeKind> =
    declared::percent(constants::ENV_LEAN, text::MSG_ENV_LEAN, STARTING_ENV_LEAN);
pub(crate) static SUB: Setting<WholeKind> =
    declared::percent(constants::SUB, text::MSG_SUB, STARTING_SUB);
pub(crate) static SUB_OCTAVE: Setting<ChoiceKind<SubOctaves>> =
    Setting::new(constants::SUB_OCTAVE, text::MSG_SUB_OCTAVE, ChoiceKind::built(sub_octave_names))
        .defaulting_to(SubOctaves::One);

/// The sub's octaves under Osc 1, each shown by its octaves down, worked out once.
fn sub_octave_names() -> &'static [(&'static str, &'static str)] {
    const TWO_OCTAVES: i64 = 2;
    static NAMES: OnceLock<[(&'static str, &'static str); 2]> = OnceLock::new();
    NAMES.get_or_init(|| {
        let shown =
            |octaves: i64| -> &'static str { Box::leak(shown::octaves(octaves).into_boxed_str()) };
        [(constants::OCTAVE_DOWN, shown(-1)), (constants::TWO_OCTAVES_DOWN, shown(-TWO_OCTAVES))]
    })
}
pub(crate) static SPEED: Setting<WholeKind> =
    declared::gauge(constants::SPEED, text::MSG_SPEED, SPEED_TENTHS, Unit::TenthSeconds)
        .defaulting_to(STARTING_SPEED_TENTHS);
pub(crate) static SWEEP: Setting<WholeKind> =
    declared::signed_percent(constants::SWEEP, text::MSG_SWEEP).defaulting_to(STARTING_SWEEP);
pub(crate) static SWEEP_SHAPE: Setting<WholeKind> =
    declared::percent(constants::SWEEP_SHAPE, text::MSG_SWEEP_SHAPE, STARTING_SWEEP_SHAPE);
pub(crate) static EVOLVE: Setting<WholeKind> =
    declared::percent(constants::EVOLVE, text::MSG_EVOLVE, STARTING_EVOLVE);
pub(crate) static DRIFT: Setting<WholeKind> =
    declared::percent(constants::DRIFT, text::MSG_DRIFT, STARTING_DRIFT);
pub(crate) static PULSES: Setting<WholeKind> = Setting::new(
    constants::PULSES,
    text::MSG_PULSES,
    WholeKind::between(PULSE_COUNTS.0, PULSE_COUNTS.1),
)
.defaulting_to(STARTING_PULSES);
pub(crate) static PULSE_AMOUNT: Setting<WholeKind> =
    declared::percent(constants::PULSE_AMOUNT, text::MSG_PULSE_AMOUNT, STARTING_PULSE_AMOUNT);
pub(crate) static SWELL: Setting<WholeKind> =
    declared::percent(constants::SWELL, text::MSG_SWELL, STARTING_SWELL);
pub(crate) static BITE: Setting<WholeKind> =
    declared::percent(constants::BITE, text::MSG_BITE, STARTING_BITE);
pub(crate) static TALK: Setting<WholeKind> =
    declared::percent(constants::TALK, text::MSG_TALK, STARTING_TALK);
pub(crate) static ACCENT: Setting<ChoiceKind<DroneAccent>> =
    Setting::new(constants::ACCENT, text::MSG_ACCENT, ChoiceKind::named(text::MSG_ACCENT_NAMES))
        .defaulting_to(DroneAccent::None);

/// What each gauge the Mod Matrix moves is called.
const fn offer(name: &'static str, label: &'static str, gauge: DroneGauge) -> DestinationOffer {
    DestinationOffer::new(name, label, Destination::OfType(gauge as usize))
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
        sources: &[SourceOffer::new(spec::OSC1, shared::MSG_OSC1_OFFER, Source::Osc(0))],
        destinations: &[
            offers::OSC1_PITCH,
            offers::OSC1_TUNE,
            offers::OSC1_FINE,
            offers::OSC2_PITCH,
            offers::OSC2_FINE,
            offer(spec::OSC1_SHAPE, text::MSG_SHAPE1_OFFER, DroneGauge::Shape1),
            offer(spec::OSC2_SHAPE, text::MSG_SHAPE2_OFFER, DroneGauge::Shape2),
            offer(spec::OSC2_TUNE, shared::MSG_OSC2_TUNE_OFFER, DroneGauge::Tune),
            offer(spec::BALANCE, text::MSG_BALANCE_OFFER, DroneGauge::Balance),
            offer(spec::TANGLE, text::MSG_TANGLE_OFFER, DroneGauge::Tangle),
            offer(spec::LEAN, text::MSG_LEAN_OFFER, DroneGauge::Lean),
            offer(spec::OSC_RASP, text::MSG_RASP_OFFER, DroneGauge::Rasp),
            offer(spec::SPREAD, shared::MSG_SPREAD_OFFER, DroneGauge::Spread),
            offer(spec::PULL, text::MSG_PULL_OFFER, DroneGauge::Pull),
            offer(spec::DIRT, text::MSG_DIRT_OFFER, DroneGauge::Dirt),
            offer(spec::FREQ, text::MSG_FREQ_OFFER, DroneGauge::Freq),
            offer(spec::RESO, text::MSG_RESO_OFFER, DroneGauge::Reso),
            offer(spec::HOWL, text::MSG_HOWL_OFFER, DroneGauge::Howl),
            offer(spec::SPACING, text::MSG_SPACING_OFFER, DroneGauge::Spacing),
            offer(spec::ENV_AMOUNT, text::MSG_ENV_AMOUNT_OFFER, DroneGauge::EnvAmount),
            offer(spec::ENV_LEAN, text::MSG_ENV_LEAN_OFFER, DroneGauge::EnvLean),
            offer(spec::SUB, shared::MSG_SUB_OFFER, DroneGauge::Sub),
            offer(spec::SWEEP, text::MSG_SWEEP_OFFER, DroneGauge::Sweep),
            offer(spec::SWEEP_SHAPE, text::MSG_SWEEP_SHAPE_OFFER, DroneGauge::SweepShape),
            offer(spec::EVOLVE, text::MSG_EVOLVE_OFFER, DroneGauge::Evolve),
            offer(spec::DRIFT, shared::MSG_DRIFT_OFFER, DroneGauge::Drift),
            offer(spec::PULSE_AMOUNT, text::MSG_PULSE_AMOUNT_OFFER, DroneGauge::PulseAmount),
            offer(spec::SWELL, text::MSG_SWELL_OFFER, DroneGauge::Swell),
            offer(spec::BITE, text::MSG_BITE_OFFER, DroneGauge::Bite),
            offer(spec::TALK, text::MSG_TALK_OFFER, DroneGauge::Talk),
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
    count: OscillatorCount::Several,
    range: Suitability::Any,
    suggested_range: |_| Some(29..=107),
    register_octaves: |_| 0,
    // The energy its notes carry under them is the instrument's own sound (8010 A).
    aliasing: Aliasing::OwnSound,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&PART_CONFIG),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[
        long_note(MovedBy::EveryBut(const { &[GLIDE.id()] })),
        pictures::MOTION,
    ]),
    gain_decibels: 3.7,
    techniques: no_techniques,
};
