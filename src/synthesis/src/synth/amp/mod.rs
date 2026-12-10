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
pub mod text;
pub mod transistor;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{Edited, Editor};
use llamatron_core::editing::tab::Tab;
use llamatron_strings::synths;

use self::clean::CleanAmp;
use self::saturating::{OtaAmp, TransistorAmp};
use crate::constants::spec;
use crate::dsp::oversample::Halfband;
use crate::dsp::saturation::{Averaged, Curve, SOFT_LIMIT};
use crate::registry::{self, Registered};
use crate::synth::low_pass_gate::{self, GateInAmp};
use crate::synth::one_column_tab;
use crate::values::word;
use crate::{Part, Setting};

/// The kinds of Amp, each a circuit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AmpKind {
    Clean,
    Transistor,
    Ota,
}

/// An Amp as a patch compiles it.
#[derive(Clone, Copy, Debug)]
pub struct AmpPart {
    pub kind: AmpKind,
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

static ROUNDED: Curve = Curve { value: rounded, antiderivative: rounded_area };

/// How an amp shapes a sound: its curve, how hard the sound is pushed into it, and the share of the result heard.
struct Shape {
    curve: &'static Curve,
    push: f64,
    wet: f64,
}

/// One side's memory of a saturating amp: its oversampling and its curve.
#[derive(Clone, Copy, Debug, Default)]
pub struct AmpState {
    halfband: Halfband,
    curve: Averaged,
}

impl AmpState {
    /// A sample shaped at twice the rate.
    #[inline]
    fn shaped(&mut self, shape: &Shape, input: f64) -> f64 {
        let (first, second) = self.halfband.up(input);
        let first = self.step(shape, first);
        let second = self.step(shape, second);
        self.halfband.down(first, second)
    }

    #[inline]
    fn step(&mut self, shape: &Shape, input: f64) -> f64 {
        let curved = self.curve.process(shape.curve, input * shape.push) / shape.push;
        input * (1.0 - shape.wet) + curved * shape.wet
    }
}

/// How far an amp is open: its envelope's level, and the Mod Matrix's move as a factor.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub level: f64,
    pub moved: f64,
}

impl Default for AmpPart {
    fn default() -> Self {
        AmpPart { kind: AmpKind::Clean, response: 0.0, drive: 0.0, character: 0.0 }
    }
}

pub static RESPONSE: Setting = Setting::percent(spec::RESPONSE, text::MSG_RESPONSE, 0);
pub static DRIVE: Setting = Setting::percent(spec::DRIVE, text::MSG_DRIVE, 25);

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
    fn compiled(self, data: &Data) -> AmpPart {
        match self {
            AmpType::Clean => CleanAmp::from_data(data).compiled(),
            AmpType::Transistor => TransistorAmp::from_data(data).compiled(),
            AmpType::Ota => OtaAmp::from_data(data).compiled(),
            AmpType::Gate => {
                let response = GateInAmp::from_data(data).response_share();
                AmpPart::of(AmpKind::Clean, response, 0.0, 0.0)
            }
        }
    }

    /// The editor of this type's object, for its page.
    fn editor(self) -> Editor {
        match self {
            AmpType::Clean => Editor::of::<CleanAmp>(),
            AmpType::Transistor => Editor::of::<TransistorAmp>(),
            AmpType::Ota => Editor::of::<OtaAmp>(),
            AmpType::Gate => Editor::of::<GateInAmp>(),
        }
    }
}

/// One Amp type as the program knows it: its name, its description, which type it is, and whether a mixer offers it.
pub struct Entry {
    pub name: &'static str,
    pub part: &'static Part,
    pub amp_type: AmpType,
    pub mixers: InMixers,
}

/// Whether an Amp type is offered as a mixer's Character, which holds it open over everything the mixer plays.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InMixers {
    Offered,
    Never,
}

impl Registered for Entry {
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
pub static REGISTRY: &[Entry] = &[
    Entry {
        name: clean::CLEAN.name,
        part: &clean::CLEAN,
        amp_type: AmpType::Clean,
        mixers: InMixers::Offered,
    },
    Entry {
        name: transistor::TRANSISTOR.name,
        part: &transistor::TRANSISTOR,
        amp_type: AmpType::Transistor,
        mixers: InMixers::Offered,
    },
    Entry {
        name: ota_vca::OTA.name,
        part: &ota_vca::OTA,
        amp_type: AmpType::Ota,
        mixers: InMixers::Offered,
    },
    // The low-pass gate in the Amp's slot is the voice's amp itself (the filters' gate); the Amp's own circuit stays
    // clean beside it.
    Entry {
        name: low_pass_gate::IN_AMP.name,
        part: &low_pass_gate::IN_AMP,
        amp_type: AmpType::Gate,
        mixers: InMixers::Never,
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

/// The settings of an Amp type that act on a mixer, which holds the Amp open: all but its Response, which shapes how a
/// note opens it.
pub fn held_open_settings(name: &str) -> Vec<&'static Setting> {
    let Some(part) = amp_type(name) else {
        return Vec::new();
    };
    part.settings.iter().copied().filter(|setting| !std::ptr::eq(*setting, &RESPONSE)).collect()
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
pub fn compiled(spec: &Data) -> AmpPart {
    let named = word(spec, spec::TYPE, spec::CLEAN);
    let amp_type = registry::entry(REGISTRY, named).map_or(AmpType::Clean, |entry| entry.amp_type);
    amp_type.compiled(spec)
}

/// The editor of the Amp type of a name, for its page, the low-pass gate's in the Amp's place among them; None for a
/// name no registry holds.
pub fn editor(name: &str) -> Option<Editor> {
    Some(registry::entry(REGISTRY, name)?.amp_type.editor())
}

/// An Amp circuit's page: no rows, since its settings are its own circuit's, set only in the file.
pub(crate) fn amp_tab<O>() -> Vec<Tab<O, ()>> {
    one_column_tab(synths::MSG_AMP_TAB, Vec::new())
}

impl AmpPart {
    /// An Amp of a circuit from its settings as its sound reads them: its Response, Drive and Character as shares,
    /// each held between none and full.
    pub(crate) fn of(kind: AmpKind, response: f64, drive: f64, character: f64) -> AmpPart {
        let share = |value: f64| value.clamp(0.0, 1.0);
        AmpPart {
            kind,
            response: share(response),
            drive: share(drive),
            character: share(character),
        }
    }
}

impl AmpPart {
    /// Whether it passes a sound held open exactly as it came: a Clean amp with no Character.
    pub fn is_transparent(&self) -> bool {
        self.kind == AmpKind::Clean && self.character == 0.0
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
    pub fn process(&self, state: &mut AmpState, signal: f64, opening: Opening) -> f64 {
        let gained = signal * self.gain(opening.level) * opening.moved;
        let drive = self.drive * MOST_DRIVE;
        match self.kind {
            AmpKind::Clean if self.character == 0.0 => gained,
            // Warmth: the soft-limited signal faded in by Character, pushed a little harder as it rises, so that quiet
            // moments pass untouched and loud ones round off.
            AmpKind::Clean => {
                let shape =
                    Shape { curve: &SOFT_LIMIT, push: 1.0 + self.character, wet: self.character };
                state.shaped(&shape, gained)
            }
            AmpKind::Transistor => {
                let shape = Shape { curve: &SOFT_LIMIT, push: TRANSISTOR_PUSH + drive, wet: 1.0 };
                state.shaped(&shape, gained)
            }
            AmpKind::Ota => {
                let shape = Shape { curve: &ROUNDED, push: OTA_PUSH + drive, wet: 1.0 };
                state.shaped(&shape, gained)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::spectrum::stray_decibels_under;
    use crate::dsp::testing::{sine, EIGHTH_SECOND, QUARTER_SECOND, SECOND, TWO_SECONDS};

    /// An Amp of a type as a set holds it, its Response and Drive in whole percent.
    fn amp(kind: &str, response: i64, drive: i64) -> AmpPart {
        compiled(&Data::Map(vec![
            (spec::TYPE.into(), kind.into()),
            (spec::RESPONSE.into(), Data::whole(response)),
            (spec::DRIVE.into(), Data::whole(drive)),
        ]))
    }

    const LINEAR: i64 = 0;
    const FULL: i64 = 100;

    /// The loudest a low sine of a level comes out of an amp opened by a level, once it has settled.
    fn loudest(amp: &AmpPart, level: f64, opened: f64) -> f64 {
        let hertz = 200.0;
        let mut state = AmpState::default();
        let mut most: f64 = 0.0;
        for place in 0..QUARTER_SECOND {
            let opening = Opening { level: opened, moved: 1.0 };
            let out = amp.process(&mut state, sine(hertz, level, place), opening);
            if place > EIGHTH_SECOND {
                most = most.max(out.abs());
            }
        }
        most
    }

    /// A Clean amp's Character rounds off a loud note and leaves a quiet one nearly as it was.
    #[test]
    fn a_clean_amps_character_rounds_off_loud_notes() {
        let warm = compiled(&Data::Map(vec![
            (spec::TYPE.into(), spec::CLEAN.into()),
            (spec::AMP_CHARACTER.into(), Data::whole(FULL)),
        ]));
        let (quiet, loud, open) = (0.05, 1.0, 1.0);
        let (near_unity, squashed) = (0.05, 0.9);
        assert!((loudest(&warm, quiet, open) / quiet - 1.0).abs() < near_unity);
        assert!(loudest(&warm, loud, open) < loud * squashed);
    }

    /// Clean at a linear Response is the signal times its opening; an exponential Response opens it later.
    #[test]
    fn a_clean_amp_is_the_signal_times_its_opening() {
        let (signal, half) = (0.8, 0.5);
        let opening = Opening { level: half, moved: 1.0 };
        let mut state = AmpState::default();
        let linear = amp(spec::CLEAN, LINEAR, 0);
        assert_eq!(linear.process(&mut state, signal, opening), signal * half);
        let exponential = amp(spec::CLEAN, FULL, 0);
        assert!(exponential.process(&mut state, signal, opening) < signal * half);
    }

    /// A Transistor amp squashes a loud note harder than a quiet one and is silent when shut; an OTA saturates too.
    #[test]
    fn a_transistor_amp_warms_loud_notes_and_is_silent_when_shut() {
        let drive = 50;
        let (quiet, loud, open, shut) = (0.05, 1.0, 1.0, 0.0);
        let transistor = amp(spec::TRANSISTOR, LINEAR, drive);
        let quiet_gain = loudest(&transistor, quiet, open) / quiet;
        let loud_gain = loudest(&transistor, loud, open) / loud;
        let squashed = 0.9;
        assert!(loud_gain < quiet_gain * squashed, "{loud_gain} against {quiet_gain}");
        assert_eq!(loudest(&transistor, loud, shut), 0.0, "nothing leaks when shut");
        let ota = amp(spec::OTA_VCA, LINEAR, drive);
        assert!(loudest(&ota, loud, open) / loud < loudest(&ota, quiet, open) / quiet);
    }

    #[test]
    fn a_saturating_amp_folds_little_back_on_a_high_note() {
        let (hertz, heard_under, middle) = (5_003, 20_000, 25);
        let (clean, driven) = (-75.0, -65.0);
        for kind in [spec::TRANSISTOR, spec::OTA_VCA] {
            for (drive, most_stray) in [(middle, clean), (FULL, driven)] {
                let amp = amp(kind, LINEAR, drive);
                let mut state = AmpState::default();
                let opening = Opening { level: 1.0, moved: 1.0 };
                let out: Vec<f32> = (0..TWO_SECONDS)
                    .map(|place| {
                        amp.process(&mut state, sine(hertz as f64, 1.0, place), opening) as f32
                    })
                    .collect();
                let stray = stray_decibels_under(&out, SECOND, hertz, heard_under);
                assert!(stray < most_stray, "{kind} at {drive}: {stray:.1} dB");
            }
        }
    }
}
