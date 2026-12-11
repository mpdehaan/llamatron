// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amp, the last part of a voice before its instrument's effects: Env 1 always opens it, and its type sets how. Clean
//! is a perfect VCA, today's amp, its Character rounding off and gently saturating the loudest moments as warmer VCAs do,
//! from none at zero. Transistor is the discrete VCA of the classic monosynths: it warms and squashes the
//! loudest notes. OTA is the chip VCA of the polysynths and modulars,
//! opening exponentially and saturating rounder. Each one's Response sets how Env 1 opens it, from linear to exponential.
//! (The low-pass gate, the fourth type, is the filters' gate standing in the Amp's place.)

pub mod clean;
pub mod ota_vca;
pub mod saturating;
#[cfg(test)]
pub(crate) mod testing;
pub mod text;
pub mod transistor;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{self, HasLayout, ObjectLayout};
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_strings::synths;

use self::clean::CleanAmp;
use self::saturating::{OtaAmp, TransistorAmp};
use crate::constants::spec;
use crate::dsp::oversample::Halfband;
use crate::dsp::saturation::{AntialiasedCurve, SaturationCurve, SOFT_LIMIT};
use crate::registry::{self, Registered};
use crate::synth::low_pass_gate::{self, GateInAmp};
use crate::values::word;
use crate::Part;

/// The kinds of Amp, each a circuit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AmpCircuit {
    Clean,
    Transistor,
    Ota,
}

/// An Amp as a patch compiles it.
#[derive(Clone, Copy, Debug)]
pub struct CompiledAmp {
    pub kind: AmpCircuit,
    /// How Env 1 opens it, 0 linear to 1 exponential.
    response: f64,
    /// How hard the loudest notes saturate, 0 to 1.
    drive: f64,
    /// A Clean amp's warmth, 0 perfectly clean to 1 a gentle saturation of its loudest moments.
    character: f64,
}

/// How steep the exponential response is: the curve exp(k x) - 1 over exp(k) - 1.
const EXPONENTIAL_STEEPNESS: f64 = 5.0;
/// How much harder full Drive pushes the saturation.
const MOST_DRIVE: f64 = 4.0;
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

/// How an amp shapes a sound: its curve, how hard the sound is pushed into it, and the share of the result heard.
struct AmpCurve {
    curve: &'static SaturationCurve,
    push: f64,
    wet: f64,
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
        let curved = self.curve.process(shape.curve, input * shape.push) / shape.push;
        input * (1.0 - shape.wet) + curved * shape.wet
    }
}

/// How far an amp is open: its envelope's level, and the Mod Matrix's move as a factor.
#[derive(Clone, Copy, Debug)]
pub struct AmpLevel {
    pub level: f64,
    pub moved: f64,
}

impl Default for CompiledAmp {
    fn default() -> Self {
        CompiledAmp { kind: AmpCircuit::Clean, response: 0.0, drive: 0.0, character: 0.0 }
    }
}

/// Which Amp type an entry is, each building its type's object: one of the three circuits, or the low-pass gate in
/// the Amp's place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AmpType {
    Clean,
    Transistor,
    Ota,
    Gate,
}

impl AmpType {
    /// The Amp of this type that the part's data holds, as the voice plays it. Beside a gate the Amp's own circuit
    /// stays clean, opening along the gate's Response.
    fn compiled(self, data: &Data) -> CompiledAmp {
        match self {
            AmpType::Clean => CleanAmp::from_data(data).compiled(),
            AmpType::Transistor => TransistorAmp::from_data(data).compiled(),
            AmpType::Ota => OtaAmp::from_data(data).compiled(),
            AmpType::Gate => {
                let response = GateInAmp::from_data(data).response_share();
                CompiledAmp::of(AmpCircuit::Clean, response, 0.0, 0.0)
            }
        }
    }

    /// The words of the settings this type's object holds, in its file's order.
    fn names(self) -> Vec<&'static str> {
        match self {
            AmpType::Clean => CleanAmp::names(),
            AmpType::Transistor => TransistorAmp::names(),
            AmpType::Ota => OtaAmp::names(),
            AmpType::Gate => GateInAmp::names(),
        }
    }

    /// The editor of this type's object, for its page.
    fn editor(self) -> SavedObjectAccess {
        match self {
            AmpType::Clean => SavedObjectAccess::of::<CleanAmp>(),
            AmpType::Transistor => SavedObjectAccess::of::<TransistorAmp>(),
            AmpType::Ota => SavedObjectAccess::of::<OtaAmp>(),
            AmpType::Gate => SavedObjectAccess::of::<GateInAmp>(),
        }
    }
}

/// One Amp type as the program knows it: its name, its description, which type it is, whether a mixer offers it, and
/// those of its settings that act on a mixer, which holds the Amp open: all but its Response, which shapes how a note
/// opens it.
pub struct AmpEntry {
    pub name: &'static str,
    pub part: &'static Part,
    pub amp_type: AmpType,
    pub mixers: InMixers,
    pub held_open: &'static [SettingId],
}

/// Whether an Amp type is offered as a mixer's Character, which holds it open over everything the mixer plays.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InMixers {
    Offered,
    Never,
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
}

/// Every Amp type, the one list of them, in the order its picker offers them.
pub static REGISTRY: &[AmpEntry] = &[
    AmpEntry {
        name: clean::CLEAN.name,
        part: &clean::CLEAN,
        amp_type: AmpType::Clean,
        mixers: InMixers::Offered,
        held_open: &[clean::AMP_CHARACTER.id()],
    },
    AmpEntry {
        name: transistor::TRANSISTOR.name,
        part: &transistor::TRANSISTOR,
        amp_type: AmpType::Transistor,
        mixers: InMixers::Offered,
        held_open: &[transistor::DRIVE.id()],
    },
    AmpEntry {
        name: ota_vca::OTA.name,
        part: &ota_vca::OTA,
        amp_type: AmpType::Ota,
        mixers: InMixers::Offered,
        held_open: &[ota_vca::DRIVE.id()],
    },
    // The low-pass gate in the Amp's slot is the voice's amp itself (the filters' gate); the Amp's own circuit stays
    // clean beside it.
    AmpEntry {
        name: low_pass_gate::IN_AMP.name,
        part: &low_pass_gate::IN_AMP,
        amp_type: AmpType::Gate,
        mixers: InMixers::Never,
        held_open: &[],
    },
];

/// The Amp types a mixer's Character offers, each its name and its name on the picker.
pub fn character_types() -> Vec<(&'static str, &'static str)> {
    REGISTRY
        .iter()
        .filter(|entry| entry.mixers == InMixers::Offered)
        .map(|entry| (entry.name, entry.part.shown_name))
        .collect()
}

/// Every Amp type, each its name and its name on the picker.
pub fn offered() -> Vec<(&'static str, &'static str)> {
    registry::offered(REGISTRY)
}

/// The description of the Amp type of a name, where one is registered.
pub fn amp_type(name: &str) -> Option<&'static Part> {
    registry::part(REGISTRY, name)
}

/// An Amp from its part's data, as the set holds it, read by its type's object; Clean for no type or one no registry
/// holds.
pub fn compiled(spec: &Data) -> CompiledAmp {
    let named = word(spec, spec::TYPE, spec::CLEAN);
    let amp_type = registry::entry(REGISTRY, named).map_or(AmpType::Clean, |entry| entry.amp_type);
    amp_type.compiled(spec)
}

/// The editor of the Amp type of a name, for its page, the low-pass gate's in the Amp's place among them; None for a
/// name no registry holds.
pub fn editor(name: &str) -> Option<SavedObjectAccess> {
    Some(registry::entry(REGISTRY, name)?.amp_type.editor())
}

/// An Amp circuit's page: one tab, its entries in one column.
pub(crate) fn amp_layout<O: HasLayout>(
    entries: Vec<described::ObjectSetting<O>>,
) -> ObjectLayout<O> {
    ObjectLayout::column(synths::MSG_AMP_TAB, entries)
}

/// The words of the settings the Amp type of a name holds; None for a name no registry holds.
pub fn names(name: &str) -> Option<Vec<&'static str>> {
    Some(registry::entry(REGISTRY, name)?.amp_type.names())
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
        let share = |value: f64| value.clamp(0.0, 1.0);
        CompiledAmp {
            kind,
            response: share(response),
            drive: share(drive),
            character: share(character),
        }
    }
}

impl CompiledAmp {
    /// Whether it passes a sound held open exactly as it came: a Clean amp with no Character.
    pub fn is_transparent(&self) -> bool {
        self.kind == AmpCircuit::Clean && self.character == 0.0
    }

    /// The gain Env 1's level gives, along the Response's curve from linear to exponential.
    #[inline]
    fn gain(&self, opening: f64) -> f64 {
        if self.response == 0.0 {
            return opening;
        }
        let exponential = ((EXPONENTIAL_STEEPNESS * opening.max(0.0)).exp() - 1.0)
            / (EXPONENTIAL_STEEPNESS.exp() - 1.0);
        opening * (1.0 - self.response) + exponential * self.response
    }

    /// One sample through the Amp. A saturating amp runs its curve at twice the rate, averaged over each sample's span.
    #[inline]
    pub fn process(&self, state: &mut AmpState, signal: f64, opening: AmpLevel) -> f64 {
        let gained = signal * self.gain(opening.level) * opening.moved;
        let drive = self.drive * MOST_DRIVE;
        match self.kind {
            AmpCircuit::Clean if self.character == 0.0 => gained,
            // Warmth: the soft-limited signal faded in by Character, pushed a little harder as it rises, so that quiet
            // moments pass untouched and loud ones round off.
            AmpCircuit::Clean => {
                let shape = AmpCurve {
                    curve: &SOFT_LIMIT,
                    push: 1.0 + self.character,
                    wet: self.character,
                };
                state.shaped(&shape, gained)
            }
            AmpCircuit::Transistor => {
                let shape =
                    AmpCurve { curve: &SOFT_LIMIT, push: TRANSISTOR_PUSH + drive, wet: 1.0 };
                state.shaped(&shape, gained)
            }
            AmpCircuit::Ota => {
                let shape = AmpCurve { curve: &ROUNDED, push: OTA_PUSH + drive, wet: 1.0 };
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
                &entry.amp_type.editor(),
            );
        }
    }
}
