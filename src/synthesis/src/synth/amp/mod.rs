// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amp, the last part of a voice before its instrument's effects: Env 1 always opens it, and its type sets how. Clean
//! is a perfect VCA, today's amp, its Character rounding off and gently saturating the loudest moments as warmer VCAs do,
//! from none at zero. Transistor is a discrete transistor VCA: it warms and squashes the
//! loudest notes. OTA is a VCA of one transconductance chip,
//! opening exponentially and saturating rounder. Each one's Response sets how Env 1 opens it, from linear to exponential.

pub mod clean;
pub(crate) mod ota_vca;
pub(crate) mod pictures;
pub(crate) mod saturating;
#[cfg(test)]
pub(crate) mod testing;
pub mod text;
pub(crate) mod transistor;

use std::f64::consts::TAU;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{self, HasLayout, ObjectLayout};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::setting::SettingId;

use self::clean::CleanAmp;
use self::saturating::{OtaAmp, TransistorAmp};
use crate::constants::{spec, tabs};
use crate::dsp::oversample::Halfband;
use crate::dsp::saturation::{AntialiasedCurve, SaturationCurve, SOFT_LIMIT};
use crate::dsp::smoother::{GlidingValue, SETTLED};
use crate::dsp::HALF;
use crate::pictures::PicturePlan;
use crate::registry::{self, Registered};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::sound::PartType;
use crate::{MatrixOffers, Part};

/// What every type of Amp gives the Mod Matrix: its level to move.
pub(crate) const OFFERS: MatrixOffers = MatrixOffers {
    sources: &[],
    destinations: &[DestinationOffer::new(spec::AMP, text::MSG_LEVEL_OFFER, Destination::Amp)],
};

/// The kinds of Amp, each a circuit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AmpCircuit {
    Clean,
    Transistor,
    Ota,
}

/// An Amp as a patch compiles it.
#[derive(Clone, Copy, Debug)]
pub struct CompiledAmp {
    pub(crate) kind: AmpCircuit,
    /// How Env 1 opens it, 0 linear to 1 exponential.
    response: GlidingValue,
    /// How hard the loudest notes saturate, 0 to 1.
    drive: GlidingValue,
    /// A Clean amp's warmth, 0 perfectly clean to 1 a saturation pushed MOST_DRIVE times harder, and what its curve's
    /// output is scaled by to hold its level, worked out once as it is compiled and gliding with it.
    character: GlidingValue,
    character_scale: GlidingValue,
}

/// How steep the exponential response is: the curve exp(k x) - 1 over exp(k) - 1.
const EXPONENTIAL_STEEPNESS: f64 = 5.0;
/// How much harder full Drive pushes the saturation.
const MOST_DRIVE: f64 = 4.0;

/// How hard a Clean amp's Character, a share, pushes the sound into its soft limit.
#[inline]
fn character_push(character: f64) -> f64 {
    1.0 + character * MOST_DRIVE
}
/// Each saturating circuit's push at no Drive: enough that the loudest notes warm, none that a quiet one changes.
const TRANSISTOR_PUSH: f64 = 1.2;
const OTA_PUSH: f64 = 1.0;

/// An OTA's saturation, rounder than a transistor pair's: a gentler curve, its knee softened.
fn rounded(x: f64) -> f64 {
    x / (1.0 + x.abs()).sqrt()
}

const ROUNDED_DIVISOR: f64 = 3.0;

fn rounded_area(x: f64) -> f64 {
    let grown = 1.0 + x.abs();
    let root = grown.sqrt();
    2.0 * root * (grown / ROUNDED_DIVISOR - 1.0)
}

static ROUNDED: SaturationCurve = SaturationCurve { value: rounded, antiderivative: rounded_area };

/// How an amp shapes a sound: its curve, how hard the sound is pushed into it, what the curve's output is scaled by on
/// the way out, and the share of the result heard.
struct AmpCurve {
    curve: &'static SaturationCurve,
    push: f64,
    scale: f64,
    wet: f64,
}

impl AmpCurve {
    /// A curve whose output is brought back down by its push, so that a quiet sound passes at its own level and a loud
    /// one is squashed.
    fn squashing(curve: &'static SaturationCurve, push: f64) -> AmpCurve {
        AmpCurve { curve, push, scale: 1.0 / push, wet: 1.0 }
    }
}

/// How many points of a sine's cycle a level-holding curve is measured at.
const SINE_POINTS: usize = 256;

/// What a curve's output is scaled by so that a sine at full level, pushed into it, comes out as loud as it went in.
fn level_holding_scale(curve: &SaturationCurve, push: f64) -> f64 {
    let mean_square = |shaped: &dyn Fn(f64) -> f64| {
        let squares = (0..SINE_POINTS).map(|point| {
            let value = shaped((TAU * (point as f64 + HALF) / SINE_POINTS as f64).sin());
            value * value
        });
        squares.sum::<f64>() / SINE_POINTS as f64
    };
    let pushed = mean_square(&|value| (curve.value)(value * push));
    let plain = mean_square(&|value| value);
    (plain / pushed).sqrt()
}

/// One side's memory of a saturating amp: its oversampling and its curve.
#[derive(Clone, Copy, Debug, Default)]
pub struct AmpState {
    halfband: Halfband,
    curve: AntialiasedCurve,
}

impl AmpState {
    /// A sample shaped at twice the rate.
    #[inline]
    fn shaped(&mut self, shape: &AmpCurve, input: f64) -> f64 {
        let (first, second) = self.halfband.up(input);
        let first = self.step(shape, first);
        let second = self.step(shape, second);
        self.halfband.down(first, second)
    }

    #[inline]
    fn step(&mut self, shape: &AmpCurve, input: f64) -> f64 {
        let curved = self.curve.process(shape.curve, input * shape.push) * shape.scale;
        input * (1.0 - shape.wet) + curved * shape.wet
    }
}

/// How far an amp is open: its envelope's level, the Mod Matrix's move as a factor, and how much of an edit's move its
/// settings have still to go.
#[derive(Clone, Copy, Debug)]
pub struct AmpLevel {
    pub level: f64,
    pub moved: f64,
    pub edit_left: f64,
}

impl Default for CompiledAmp {
    fn default() -> Self {
        CompiledAmp::of(AmpCircuit::Clean, 0.0, 0.0, 0.0)
    }
}

/// Which Amp type an entry is, each building its circuit's object.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AmpType {
    Clean,
    Transistor,
    Ota,
}

impl AmpType {
    /// The Amp of this type that the part's data holds, as the voice plays it.
    fn compiled(self, data: &Data) -> CompiledAmp {
        match self {
            AmpType::Clean => CleanAmp::from_data(data).compiled(),
            AmpType::Transistor => TransistorAmp::from_data(data).compiled(),
            AmpType::Ota => OtaAmp::from_data(data).compiled(),
        }
    }
}

/// One Amp type as the program knows it: its name, its description, which type it is, and those of its settings that
/// act on a mixer, whose Character offers every type and holds the Amp open: all but its Response, which shapes how a
/// note opens it; and how it is drawn.
pub struct AmpEntry {
    pub name: &'static str,
    pub part: &'static Part,
    pub(crate) amp_type: AmpType,
    pub(crate) held_open: &'static [SettingId],
    pub(crate) editor: SavedObjectAccess,
    pub(crate) pictures: PicturePlan,
}

impl Registered for AmpEntry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn part(&self) -> Option<&'static Part> {
        Some(self.part)
    }

    fn shown_name(&self) -> &'static str {
        self.part.shown_name
    }

    fn picture_plan(&self) -> Option<PicturePlan> {
        Some(self.pictures)
    }

    fn editor(&self) -> Option<SavedObjectAccess> {
        Some(self.editor)
    }
}

/// Every Amp type, the one list of them, in the order its picker offers them.
pub static REGISTRY: &[AmpEntry] = &[
    AmpEntry {
        name: clean::CLEAN.name,
        part: &clean::CLEAN,
        amp_type: AmpType::Clean,
        editor: SavedObjectAccess::of::<CleanAmp>(),
        held_open: &[clean::AMP_CHARACTER.id()],
        pictures: clean::PICTURES,
    },
    AmpEntry {
        name: transistor::TRANSISTOR.name,
        part: &transistor::TRANSISTOR,
        amp_type: AmpType::Transistor,
        editor: SavedObjectAccess::of::<TransistorAmp>(),
        held_open: &[transistor::DRIVE.id()],
        pictures: transistor::PICTURES,
    },
    AmpEntry {
        name: ota_vca::OTA.name,
        part: &ota_vca::OTA,
        amp_type: AmpType::Ota,
        editor: SavedObjectAccess::of::<OtaAmp>(),
        held_open: &[ota_vca::DRIVE.id()],
        pictures: ota_vca::PICTURES,
    },
];

/// The Amp's type, Clean where its data names none.
pub(crate) static AMP_TYPE: PartType = PartType::playing(spec::CLEAN);

/// Every Amp type, each its name and its name on the picker.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

/// An Amp from its part's data, as the set holds it, read by its type's object; Clean for no type or one no registry
/// holds.
pub fn compiled(spec: &Data) -> CompiledAmp {
    let amp_type = registry::entry(REGISTRY, &AMP_TYPE.value_in(spec))
        .map_or(AmpType::Clean, |entry| entry.amp_type);
    amp_type.compiled(spec)
}

/// An Amp circuit's page: one tab, its entries in one column.
pub(crate) fn amp_layout<O: HasLayout>(
    entries: Vec<described::ObjectSetting<O>>,
) -> ObjectLayout<O> {
    ObjectLayout::column(tabs::AMP, entries)
}

/// The settings of the Amp type of a name that act on a mixer, which holds the Amp open; none for a name no registry
/// holds.
pub fn held_open(name: &str) -> &'static [SettingId] {
    registry::entry(REGISTRY, name).map_or(&[], |entry| entry.held_open)
}

impl CompiledAmp {
    /// An Amp of a circuit from its settings as its sound reads them: its Response, Drive and Character as shares,
    /// each held between none and full.
    pub(crate) fn of(kind: AmpCircuit, response: f64, drive: f64, character: f64) -> CompiledAmp {
        let share = |value: f64| GlidingValue::new(value.clamp(0.0, 1.0));
        let character = share(character);
        let push = character_push(character.value(SETTLED));
        CompiledAmp {
            kind,
            response: share(response),
            drive: share(drive),
            character,
            character_scale: GlidingValue::new(level_holding_scale(&SOFT_LIMIT, push)),
        }
    }
}

impl CompiledAmp {
    /// Whether it passes a sound held open exactly as it came: a Clean amp with no Character.
    pub fn is_transparent(&self) -> bool {
        self.kind == AmpCircuit::Clean && self.character.is_zero()
    }

    /// Glide each setting from where the Amp an edit replaces had it, with as much of that edit's move left.
    pub fn glide_from(&mut self, old: &CompiledAmp, left: f64) {
        self.response.glide_from(old.response, left);
        self.drive.glide_from(old.drive, left);
        self.character.glide_from(old.character, left);
        self.character_scale.glide_from(old.character_scale, left);
    }

    /// The gain Env 1's level gives, along the Response's curve from linear to exponential.
    #[inline]
    fn gain(&self, opening: AmpLevel) -> f64 {
        if self.response.is_zero() {
            return opening.level;
        }
        let response = self.response.value(opening.edit_left);
        let exponential = ((EXPONENTIAL_STEEPNESS * opening.level.max(0.0)).exp() - 1.0)
            / (EXPONENTIAL_STEEPNESS.exp() - 1.0);
        opening.level * (1.0 - response) + exponential * response
    }

    /// One sample through the Amp. A saturating amp runs its curve at twice the rate, averaged over each sample's span.
    #[inline]
    pub fn process(&self, state: &mut AmpState, signal: f64, opening: AmpLevel) -> f64 {
        let gained = signal * self.gain(opening) * opening.moved;
        let drive = self.drive.value(opening.edit_left) * MOST_DRIVE;
        match self.kind {
            AmpCircuit::Clean if self.character.is_zero() => gained,
            // Warmth: the soft-limited signal faded in by Character, pushed up to MOST_DRIVE times harder as it rises,
            // as the other amps' Drive pushes them, its level held.
            // A Character an edit moves from none fades from the untouched signal into the shaped one, whose halfbands
            // start empty and delay it, so that the sound does not jump to them.
            AmpCircuit::Clean => {
                let character = self.character.value(opening.edit_left);
                let shape = AmpCurve {
                    curve: &SOFT_LIMIT,
                    push: character_push(character),
                    scale: self.character_scale.value(opening.edit_left),
                    wet: character,
                };
                let shaped = state.shaped(&shape, gained);
                if self.character.from() == 0.0 {
                    return shaped + (gained - shaped) * opening.edit_left;
                }
                shaped
            }
            AmpCircuit::Transistor => {
                let shape = AmpCurve::squashing(&SOFT_LIMIT, TRANSISTOR_PUSH + drive);
                state.shaped(&shape, gained)
            }
            AmpCircuit::Ota => {
                let shape = AmpCurve::squashing(&ROUNDED, OTA_PUSH + drive);
                state.shaped(&shape, gained)
            }
        }
    }
}

#[cfg(test)]
mod walk {
    use super::*;
    use crate::synth::testing::settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits;

    #[test]
    fn every_amp_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
        for entry in REGISTRY {
            settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
                entry.name,
                &entry.editor,
            );
        }
    }
}
