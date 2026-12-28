// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Electric mode and the pickups every mode is heard through: the Electric mode's table, where the chosen pickups
//! sense each string, as a weight on each partial, and the pickups' circuit with its tone control, a third-order
//! low-pass after the strings.
//!
//! A pickup senses the string's velocity under its magnet, `sin(k x)` at its place `x` from the bridge, averaged over its
//! aperture (a `sinc` of its width), two coils side by side as the mean of two places (`cos(k d / 2)` about their middle),
//! two pickups joined in parallel as the mean of their weights. The circuit (the notes' section 4.3, after the pickup
//! model of T. Jungmann, "Theoretical and practical studies on the behaviour of electric guitar pickups", 1994, and R.
//! Paiva, J. Pakarinen and V. Välimäki, "Acoustics and modeling of pickups", J. Audio Eng. Soc. 60(10), 2012): the coil's resistance and inductance loaded by the winding's and the
//! cable's capacitance, the volume pot with the amplifier's input, and the tone pot in series with its capacitor; made
//! digital by the bilinear transform, prewarped at the circuit's resonance.

use std::f64::consts::PI;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;

use super::resting_hand::RingLaw;
use super::settings::{GuitarOscillators, ModeTable, PlayedWith};
use super::strings::{strung, StringPhysics};
use super::touches::ELECTRIC_TECHNIQUES;
use super::{
    constants as words, text, BODY, PICKUPS, PICKUP_TYPE, PLAYED_WITH, RING_TIME, STRINGS, TONE,
    TUNING,
};
use crate::dsp::flushed;

/// How much louder each string plays than its levels alone make it, in decibels, from the high E down: chosen by ear, as
/// the sound of the tapped strings without it was.
const STRING_DECIBELS: [f64; 6] = [0.15, 0.75, 1.25, -0.75, -0.75, -0.65];

/// The Electric mode: a six-string guitar of its Strings on its Body, heard through the pickups Pickups and Pickup
/// type choose, under the heading Guitar, with the electric guitar's techniques.
pub(crate) static ELECTRIC_GUITAR: ModeTable = ModeTable {
    heading: text::MSG_GUITAR_HEADING,
    techniques: ELECTRIC_TECHNIQUES,
    played_with: &PLAYED_WITH,
    can_be_fretless: false,
    ring_time: &RING_TIME,
    ring_law: RingLaw { at_once: 0.13, gone_first: 0.54, heard: 1.44, rests_in: 3.0, power: 1.55 },
    tuning: &TUNING,
    register_octaves: 0,
    gain_decibels: 0.0,
    string_decibels: &STRING_DECIBELS,
    string_decibels_unused_with: &[PlayedWith::Tapping],
    pull: 1.0,
    strung: guitar_strings,
    pickups: chosen_pickups,
    circuit: chosen_circuit,
    own: const {
        &[
            PLAYED_WITH.id(),
            STRINGS.id(),
            RING_TIME.id(),
            PICKUPS.id(),
            PICKUP_TYPE.id(),
            BODY.id(),
            TUNING.id(),
        ]
    },
};

/// A guitar's strings, as its Strings, Body and Tuning set them.
fn guitar_strings(guitar: &GuitarOscillators) -> Vec<StringPhysics> {
    strung(guitar.get(&STRINGS), guitar.get(&BODY), guitar.get(&TUNING))
}

/// Where the chosen pickups sense one of a count of strings.
fn chosen_pickups(guitar: &GuitarOscillators, string: usize, strings: usize) -> PickupPlaces {
    PickupPlaces::new(guitar.get(&PICKUPS), guitar.get(&PICKUP_TYPE), string, strings)
}

/// The chosen pickups' circuit, with Tone, at a sample rate.
fn chosen_circuit(guitar: &GuitarOscillators, rate: f64) -> PickupCircuit {
    let tone = guitar.share_of(&TONE);
    PickupCircuit::new(guitar.get(&PICKUP_TYPE), guitar.get(&PICKUPS), tone, rate)
}

/// Where the pickups sit, in meters from the bridge: the neck's, the middle's, and the bridge's under the low E and
/// under the high E, slanted.
const NECK: f64 = 0.160;
const MIDDLE: f64 = 0.100;
const BRIDGE_LOW: f64 = 0.048;
const BRIDGE_HIGH: f64 = 0.038;
/// How far apart two coils side by side sit, and how wide a narrow and a wide coil's window is, in meters.
const COIL_SPACING: f64 = 0.018;
const NARROW_APERTURE: f64 = 0.010;
const WIDE_APERTURE: f64 = 0.020;
/// The winding's and the cable's capacitance, in farads, and the amplifier's input resistance, in ohms.
const CABLE_AND_WINDING: f64 = 600e-12;
const AMPLIFIER_INPUT: f64 = 1.0e6;
/// The tone pot's audio taper: its resistance is `(10^(2 t) - 1) / 99` of the whole at a share `t` turned.
const TAPER_BASE: f64 = 10.0;
const TAPER_SPAN: f64 = 99.0;
/// The highest share of the sample rate the circuit is prewarped at.
const HIGHEST_WARP: f64 = 0.45;

/// Which pickups the selector joins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PickupSelection {
    Neck,
    NeckMiddle,
    Middle,
    MiddleBridge,
    Bridge,
    NeckBridge,
}

impl ClosedSet for PickupSelection {
    const ALL: &'static [PickupSelection] = &[
        PickupSelection::Neck,
        PickupSelection::NeckMiddle,
        PickupSelection::Middle,
        PickupSelection::MiddleBridge,
        PickupSelection::Bridge,
        PickupSelection::NeckBridge,
    ];
    const WORDS: &'static [&'static str] = &[
        words::NECK,
        words::NECK_MIDDLE,
        words::MIDDLE,
        words::MIDDLE_BRIDGE,
        words::BRIDGE,
        words::NECK_BRIDGE,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// What a pickup is: one narrow coil, one wide coil, two coils side by side, or two coils of which one is heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PickupType {
    SingleCoil,
    WideSingleCoil,
    TwoCoils,
    Split,
}

impl ClosedSet for PickupType {
    const ALL: &'static [PickupType] = &[
        PickupType::SingleCoil,
        PickupType::WideSingleCoil,
        PickupType::TwoCoils,
        PickupType::Split,
    ];
    const WORDS: &'static [&'static str] =
        &[words::SINGLE_COIL, words::WIDE_SINGLE_COIL, words::TWO_COILS, words::SPLIT];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// A pickup's parts: the coil's inductance in henries and its resistance in ohms, and the pots' resistance in ohms and
/// the tone capacitor in farads usual with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PickupParts {
    pub(crate) inductance: f64,
    pub(crate) resistance: f64,
    pub(crate) pot: f64,
    pub(crate) capacitor: f64,
}

/// The parts of a narrow single coil, a wide one, two coils, and two coils of which one is heard.
const SINGLE_COIL_PARTS: PickupParts =
    PickupParts { inductance: 2.5, resistance: 6500.0, pot: 250e3, capacitor: 22e-9 };
const WIDE_SINGLE_COIL_PARTS: PickupParts =
    PickupParts { inductance: 7.0, resistance: 8000.0, pot: 250e3, capacitor: 22e-9 };
const TWO_COILS_PARTS: PickupParts =
    PickupParts { inductance: 5.0, resistance: 9000.0, pot: 500e3, capacitor: 47e-9 };
const SPLIT_PARTS: PickupParts =
    PickupParts { inductance: 2.5, resistance: 4500.0, pot: 500e3, capacitor: 47e-9 };

/// The most pickups the selector joins.
const MOST_PICKUPS: usize = 2;
/// The circuit's order, and so how many coefficients each side of it has.
const CIRCUIT_ORDER: usize = 3;
const COEFFICIENTS: usize = CIRCUIT_ORDER + 1;

impl PickupType {
    /// Its parts.
    fn parts(self) -> PickupParts {
        match self {
            PickupType::SingleCoil => SINGLE_COIL_PARTS,
            PickupType::WideSingleCoil => WIDE_SINGLE_COIL_PARTS,
            PickupType::TwoCoils => TWO_COILS_PARTS,
            PickupType::Split => SPLIT_PARTS,
        }
    }

    /// How one pickup of the type at a place hears the partial of wavenumber `k`.
    fn heard(self, place: f64, k: f64) -> f64 {
        match self {
            PickupType::SingleCoil => (k * place).sin() * sinc(k * NARROW_APERTURE / 2.0),
            PickupType::WideSingleCoil => (k * place).sin() * sinc(k * WIDE_APERTURE / 2.0),
            PickupType::TwoCoils => {
                (k * place).sin() * (k * COIL_SPACING / 2.0).cos() * sinc(k * NARROW_APERTURE / 2.0)
            }
            PickupType::Split => {
                (k * (place + COIL_SPACING / 2.0)).sin() * sinc(k * NARROW_APERTURE / 2.0)
            }
        }
    }
}

/// `sin(x) / x`, 1 at 0.
pub(crate) fn sinc(x: f64) -> f64 {
    if x.abs() < f64::EPSILON {
        1.0
    } else {
        x.sin() / x
    }
}

/// Where the chosen pickups sense one string: one place or two, in meters from the bridge, and their type.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PickupPlaces {
    places: [f64; MOST_PICKUPS],
    count: usize,
    kind: Option<PickupType>,
}

impl PickupPlaces {
    /// One pickup of a type sensing a string at a place, in meters from the bridge.
    pub(crate) fn at(place: f64, kind: PickupType) -> PickupPlaces {
        let mut placed = PickupPlaces { count: 1, kind: Some(kind), ..PickupPlaces::default() };
        placed.places[0] = place;
        placed
    }

    /// The places a selection senses one of a count of strings at, the lowest first, and their type.
    pub(crate) fn new(
        selection: PickupSelection,
        kind: PickupType,
        string: usize,
        strings: usize,
    ) -> PickupPlaces {
        let slant = string as f64 / strings.saturating_sub(1).max(1) as f64;
        let bridge = BRIDGE_LOW + (BRIDGE_HIGH - BRIDGE_LOW) * slant;
        let places: &[f64] = match selection {
            PickupSelection::Neck => &[NECK],
            PickupSelection::NeckMiddle => &[NECK, MIDDLE],
            PickupSelection::Middle => &[MIDDLE],
            PickupSelection::MiddleBridge => &[MIDDLE, bridge],
            PickupSelection::Bridge => &[bridge],
            PickupSelection::NeckBridge => &[NECK, bridge],
        };
        let mut placed =
            PickupPlaces { count: places.len(), kind: Some(kind), ..PickupPlaces::default() };
        placed.places[..places.len()].copy_from_slice(places);
        placed
    }

    /// Whether it joins two pickups.
    fn is_joined(&self) -> bool {
        self.count == MOST_PICKUPS
    }

    /// The weight the pickups give the partial of wavenumber `k`: the mean of the pickups joined.
    pub(crate) fn weight(&self, k: f64) -> f64 {
        let Some(kind) = self.kind else {
            return 0.0;
        };
        let heard: f64 = self.places[..self.count].iter().map(|place| kind.heard(*place, k)).sum();
        heard / self.count as f64
    }
}

/// The pickups' circuit as a direct-form II transposed filter of order three.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PickupCircuit {
    numerator: [f64; COEFFICIENTS],
    denominator: [f64; COEFFICIENTS],
}

/// The circuit's state for one voice.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct CircuitState {
    delayed: [f64; CIRCUIT_ORDER],
}

/// The factors `1 - z^-1` and `1 + z^-1` of the bilinear transform, their coefficients from the lowest power.
const FALLING: [f64; PAIR] = [1.0, -1.0];
const RISING: [f64; PAIR] = [1.0, 1.0];

/// One polynomial multiplied by one of first order, each its coefficients from the lowest power.
fn multiply<const N: usize>(one: &[f64; N], other: [f64; PAIR]) -> [f64; N] {
    let mut product = [0.0; N];
    for index in 0..N {
        product[index] += one[index] * other[0];
        if index + 1 < N {
            product[index + 1] += one[index] * other[1];
        }
    }
    product
}

/// The bilinear transform of an analog polynomial of the circuit's order, its coefficients of `s^k` at `k`, into
/// powers of `z^-1`, with `s = c (1 - z^-1) / (1 + z^-1)`.
fn bilinear(analog: &[f64; COEFFICIENTS], c: f64) -> [f64; COEFFICIENTS] {
    let mut digital = [0.0; COEFFICIENTS];
    for (power, coefficient) in analog.iter().enumerate() {
        let mut term = [0.0; COEFFICIENTS];
        term[0] = coefficient * c.powi(power as i32);
        for _ in 0..power {
            term = multiply(&term, FALLING);
        }
        for _ in power..CIRCUIT_ORDER {
            term = multiply(&term, RISING);
        }
        for (index, value) in term.iter().enumerate() {
            digital[index] += value;
        }
    }
    digital
}

impl PickupCircuit {
    /// The circuit of a pickup type, two pickups in parallel halving the coil's inductance and resistance, with Tone
    /// a share from 0 to 1, at a sample rate.
    pub(crate) fn new(
        kind: PickupType,
        selection: PickupSelection,
        tone: f64,
        rate: f64,
    ) -> PickupCircuit {
        let mut parts = kind.parts();
        if PickupPlaces::new(selection, kind, 0, 1).is_joined() {
            parts.inductance /= 2.0;
            parts.resistance /= 2.0;
        }
        PickupCircuit::from_parts(parts, tone, rate)
    }

    /// The circuit of a pickup's parts, with Tone a share from 0 to 1, at a sample rate.
    pub(crate) fn from_parts(parts: PickupParts, tone: f64, rate: f64) -> PickupCircuit {
        let PickupParts { inductance, resistance, pot, capacitor } = parts;
        let tone_resistance = pot * (TAPER_BASE.powf(2.0 * tone) - 1.0) / TAPER_SPAN;
        let load = 1.0 / (1.0 / pot + 1.0 / AMPLIFIER_INPUT);
        let (lp, rp, c, g, ct) = (inductance, resistance, CABLE_AND_WINDING, 1.0 / load, capacitor);
        let a = tone_resistance * capacitor;
        let numerator = [1.0, a, 0.0, 0.0];
        let denominator = [
            1.0 + rp * g,
            lp * g + rp * (c + g * a + ct) + a,
            lp * (c + g * a + ct) + rp * c * a,
            lp * c * a,
        ];
        let resonance = 1.0 / (2.0 * PI * (lp * c).sqrt());
        let omega = 2.0 * PI * resonance.min(HIGHEST_WARP * rate);
        let warp = omega / (omega / (2.0 * rate)).tan();
        let (b, a) = (bilinear(&numerator, warp), bilinear(&denominator, warp));
        let scale = a[0];
        PickupCircuit { numerator: b.map(|x| x / scale), denominator: a.map(|x| x / scale) }
    }

    /// The circuit's output for one sample in.
    #[inline]
    pub(crate) fn process(&self, state: &mut CircuitState, input: f64) -> f64 {
        let (b, a, z) = (&self.numerator, &self.denominator, &mut state.delayed);
        let output = b[0] * input + z[0];
        for index in 0..CIRCUIT_ORDER {
            let delayed = z.get(index + 1).copied().unwrap_or_default();
            z[index] = flushed(b[index + 1] * input - a[index + 1] * output + delayed);
        }
        output
    }

    /// Its gain at a frequency, at a sample rate, as a share.
    pub(crate) fn gain_at(&self, frequency: f64, rate: f64) -> f64 {
        let w = 2.0 * PI * frequency / rate;
        let at = |c: &[f64; COEFFICIENTS]| {
            let (mut re, mut im) = (0.0, 0.0);
            for (index, value) in c.iter().enumerate() {
                re += value * (w * index as f64).cos();
                im -= value * (w * index as f64).sin();
            }
            (re * re + im * im).sqrt()
        };
        at(&self.numerator) / at(&self.denominator)
    }
}

#[cfg(test)]
mod tests {
    use super::super::fingering::MOST_STRINGS;
    use super::*;

    const RATE: f64 = 48_000.0;
    const LOW: f64 = 200.0;
    const HIGH: f64 = 6_000.0;

    #[test]
    fn the_circuit_passes_low_notes_whole() {
        let within = 0.1;
        let circuit = PickupCircuit::new(PickupType::SingleCoil, PickupSelection::Neck, 1.0, RATE);
        let gain = circuit.gain_at(LOW, RATE);
        assert!((gain - 1.0).abs() < within, "{gain}");
    }

    #[test]
    fn tone_turned_down_darkens_the_highs() {
        let darker_by = 4.0;
        let open = PickupCircuit::new(PickupType::TwoCoils, PickupSelection::Neck, 1.0, RATE);
        let closed = PickupCircuit::new(PickupType::TwoCoils, PickupSelection::Neck, 0.0, RATE);
        assert!(closed.gain_at(HIGH, RATE) < open.gain_at(HIGH, RATE) / darker_by);
    }

    #[test]
    fn the_bridge_pickup_hears_high_partials_better_than_the_neck() {
        let (first_high, last_high) = (10, 30);
        let wavenumber = |n: usize| n as f64 * PI / super::super::strings::SCALE;
        let brightness = |places: PickupPlaces| {
            let highs: f64 =
                (first_high..=last_high).map(|n| places.weight(wavenumber(n)).abs()).sum();
            highs / (last_high - first_high + 1) as f64 / places.weight(wavenumber(1)).abs()
        };
        let (single, low_e) = (PickupType::SingleCoil, 0);
        let neck = PickupPlaces::new(PickupSelection::Neck, single, low_e, MOST_STRINGS);
        let bridge = PickupPlaces::new(PickupSelection::Bridge, single, low_e, MOST_STRINGS);
        assert!(
            brightness(bridge) > brightness(neck),
            "{} against {}",
            brightness(bridge),
            brightness(neck)
        );
    }
}
