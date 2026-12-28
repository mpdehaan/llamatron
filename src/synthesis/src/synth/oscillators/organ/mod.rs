// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Organ: the tonewheel organ. Every key plays from one bank of 91 wheels tuned by gear ratios, through nine drawbars,
//! with its single-triggered percussion, its key click, the wheels' leakage and age, and its vibrato scanner.

pub mod constants;
mod presets;
pub(crate) mod settings;
mod sound;
pub(crate) mod text;
mod wheels;

use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::synths;

use self::settings::{Percussion, PercussionDecay, PercussionHarmonic, PercussionVolume, Scanner};
pub use self::sound::KeysDown;
pub(crate) use self::sound::*;
use super::pictures::note;
use super::{
    built, no_techniques, tuned, type_move, Aliasing, GlideSupport, OscillatorCount,
    OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::sound::settings::DISCONNECT_AMP;
use crate::{declared, MatrixOffers, Part, PartConfig};

/// A drawbar's stops, all the way in to all the way out, and the stop each starts on: the 16', 5⅓' and 8' out, the
/// rest in.
const LAST_STOP: i64 = 8;
const STARTING_STOPS: [i64; DRAWBAR_COUNT] = [LAST_STOP, LAST_STOP, LAST_STOP, 0, 0, 0, 0, 0, 0];
/// Where Key Click, Leakage and Wheel Age start, in percent.
const STARTING_KEY_CLICK: i64 = 40;
const STARTING_LEAKAGE: i64 = 30;
const STARTING_WHEEL_AGE: i64 = 30;

/// A drawbar of a place, stepping through its stops.
const fn drawbar(place: usize) -> Setting<WholeKind> {
    declared::bounded(
        constants::DRAWBARS[place],
        text::MSG_DRAWBARS[place],
        (0, LAST_STOP),
        synths::MSG_NUMBER_SHOWN,
    )
    .defaulting_to(STARTING_STOPS[place])
}

pub(crate) static DRAWBARS: [Setting<WholeKind>; DRAWBAR_COUNT] = [
    drawbar(0),
    drawbar(1),
    drawbar(2),
    drawbar(3),
    drawbar(4),
    drawbar(5),
    drawbar(6),
    drawbar(7),
    drawbar(8),
];
pub(crate) static PERCUSSION: Setting<ChoiceKind<Percussion>> = Setting::new(
    constants::PERCUSSION,
    text::MSG_PERCUSSION,
    ChoiceKind::named(text::MSG_PERCUSSION_NAMES),
)
.defaulting_to(Percussion::Off);
pub(crate) static HARMONIC: Setting<ChoiceKind<PercussionHarmonic>> = Setting::new(
    constants::HARMONIC,
    text::MSG_HARMONIC,
    ChoiceKind::named(text::MSG_HARMONIC_NAMES),
)
.defaulting_to(PercussionHarmonic::Third);
pub(crate) static DECAY: Setting<ChoiceKind<PercussionDecay>> =
    Setting::new(constants::DECAY, text::MSG_DECAY, ChoiceKind::named(text::MSG_DECAY_NAMES))
        .defaulting_to(PercussionDecay::Fast);
pub(crate) static VOLUME: Setting<ChoiceKind<PercussionVolume>> =
    Setting::new(constants::VOLUME, text::MSG_VOLUME, ChoiceKind::named(text::MSG_VOLUME_NAMES))
        .defaulting_to(PercussionVolume::Normal);
pub(crate) static KEY_CLICK: Setting<WholeKind> =
    declared::percent(constants::KEY_CLICK, text::MSG_KEY_CLICK, STARTING_KEY_CLICK);
pub(crate) static LEAKAGE: Setting<WholeKind> =
    declared::percent(constants::LEAKAGE, text::MSG_LEAKAGE, STARTING_LEAKAGE);
pub(crate) static WHEEL_AGE: Setting<WholeKind> =
    declared::percent(constants::WHEEL_AGE, text::MSG_WHEEL_AGE, STARTING_WHEEL_AGE);
pub(crate) static VIBRATO: Setting<ChoiceKind<Scanner>> =
    Setting::new(constants::VIBRATO, text::MSG_VIBRATO, ChoiceKind::named(text::MSG_VIBRATO_NAMES))
        .defaulting_to(Scanner::Off);

/// A drawbar of a place as the Mod Matrix offers it to move.
const fn drawbar_offer(place: usize) -> DestinationOffer {
    DestinationOffer::new(
        constants::MOVED_DRAWBARS[place],
        text::MSG_DRAWBAR_OFFERS[place],
        Destination::OfType(type_move::DRAWBARS[place]),
    )
}

/// A new Organ has its keys opening the Amp themselves, with no filter.
static PART_CONFIG: PartConfig = PartConfig::Map(&[(
    SoundWords::FILTER,
    PartConfig::Map(&[(spec::TYPE, PartConfig::Text(spec::NONE))]),
)]);

pub static ORGAN: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_ORGAN_NAME,
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            drawbar_offer(0),
            drawbar_offer(1),
            drawbar_offer(2),
            drawbar_offer(3),
            drawbar_offer(4),
            drawbar_offer(5),
            drawbar_offer(6),
            drawbar_offer(7),
            drawbar_offer(8),
        ],
    },
    unhooks: &[DISCONNECT_AMP.id()],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: ORGAN.name,
    part: &ORGAN,
    build: built::<settings::OrganOscillators>,
    tuning: tuned::<settings::OrganOscillators>,
    editor: SavedObjectAccess::of::<settings::OrganOscillators>(),
    plays: Polyphony::Keys,
    count: OscillatorCount::Several,
    range: Suitability::Chords,
    suggested_range: |_| Some(0..=119),
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&PART_CONFIG),
    presets: presets::PRESETS,
    pictures: PicturePlan::Pictures(&[note(MovedBy::Every)]),
    gain_decibels: -0.5,
    techniques: no_techniques,
};
