// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The path the ring's mix takes on each side of Drone: overdriven into a band-pass of one peak, or of two that sound
//! as a vowel, joined by the howl, softly limited, and through a clean four-pole low-pass
//! (`../llamatron_designs/notes/synthesis/DRONE.md`, sections 4 and 5).
//!
//! The overdrive, the band-pass and the howl run at twice the rate between halfbands, Growl's circuit at four times
//! (`dsp/oversample.rs`, after Laurent de Soras's hiir, WTFPL); the clean filters are trapezoidal state-variable filters
//! (`dsp/svf.rs`, after Andrew Simper and Vadim Zavalishin); the soft limit is after stmlib's SoftLimit (Emilie Gillet,
//! MIT).

use llamatron_math::constants::units::PAIR;

use super::dirt::DirtStage;
use super::settings::{DroneBand, DroneDirt};
use crate::dsp::oversample::Halfband;
use crate::dsp::saturation::soft_limit;
use crate::dsp::smoother::SETTLED;
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::BUTTERWORTH_FOUR_Q;
use crate::synth::filters::growl::{CompiledGrowl, GrowlPeak, GrowlState};
use crate::synth::filters::{CutoffAndResonance, FilterInput, FilterMode};

/// Dirt at full multiplies the mix's level by one more than this; the bias at full Dirt that gives even harmonics.
const DIRT_MOST: f64 = 9.0;
const DIRT_BIAS: f64 = 0.15;
/// Reso's Q at none and at full.
const Q_LEAST: f64 = 0.7;
const Q_MOST: f64 = 16.0;
/// Where each peak of the band is held, in hertz.
const LOWEST_BAND: f64 = 20.0;
const HIGHEST_BAND: f64 = 18_000.0;
/// How far above the first peak the second stands before it is heard whole, in octaves, fading in from nothing beside
/// the first.
const WHOLE_PEAK_OCTAVES: f64 = 0.5;
/// The howl's level at full Howl.
const HOWL_GAIN: f64 = 0.5;
/// Growl's band-pass level against the clean band-pass's, so that the voice keeps the piano's loudness on either.
const GROWL_LEVEL: f64 = 0.36;
/// The low-pass's two-pole stages, the Butterworth fourth order's.
const LOW_PASS_STAGES: usize = BUTTERWORTH_FOUR_Q.len();
/// How many samples the band runs a sample at, twice the rate.
pub(super) const OVERSAMPLING: usize = 2;
/// The halfbands Growl's circuit runs behind at the voice's rate: two, four times the voice's rate, where Drone's
/// stray tones at the starting Dirt and Reso measure 63 dB down or better at every band setting.
const GROWL_HALFBANDS: usize = 2;
/// The low-pass fully open, in hertz, and how many octaves at full Env amt close it to 15 Hz.
const LOW_PASS_OPEN: f64 = 18_000.0;
const LOW_PASS_OCTAVES: f64 = 10.23;

/// Which curve Dirt drives through and which band-pass follows it, the rate the voice plays at, and the parts of the
/// instrument's own Growl circuits.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct BandPath {
    pub(super) dirt: DroneDirt,
    pub(super) band: DroneBand,
    pub(super) rate: f64,
    pub(super) growl_uneven: f64,
    pub(super) growl_seed: u64,
}

/// Where the gauges and the motion set a side's path over a span: Dirt, which a pulse's Bite drives past full; the first
/// peak in hertz and how many octaves above it the second stands, none for one peak; Reso and Howl from 0 to 1; and how
/// far the low-pass is closed, from 0 to 1.
#[derive(Clone, Copy)]
pub(super) struct BandSetting {
    pub(super) dirt: f64,
    pub(super) hertz: f64,
    pub(super) spacing: f64,
    pub(super) reso: f64,
    pub(super) howl: f64,
    pub(super) closed: f64,
}

impl BandSetting {
    /// The low-pass's cutoff, in hertz.
    pub(super) fn low_pass_hertz(&self) -> f64 {
        LOW_PASS_OPEN * (-self.closed * LOW_PASS_OCTAVES).exp2()
    }

    /// The band's second peak, in hertz.
    pub(super) fn second_hertz(&self) -> f64 {
        self.hertz * self.spacing.exp2()
    }
}

/// One peak of the band over a span: its center in hertz, its clean filter's coefficients and its level.
#[derive(Clone, Copy, Default)]
struct BandPeak {
    hertz: f64,
    coefficients: SvfCoefficients,
    level: f64,
}

/// What a side's path is set to over a span.
#[derive(Clone, Copy, Default)]
pub(super) struct BandControls {
    drive: f64,
    bias: f64,
    /// What the Dirt curve gives at the bias alone, taken away so that silence stays silent.
    rest: f64,
    /// The band's peaks, of which the first ones sound: one, or two.
    peaks: [BandPeak; PAIR],
    sounding_peaks: usize,
    damping: f64,
    resonance: f64,
    growl: DroneGrowl,
    howl: f64,
    low_coefficients: [SvfCoefficients; LOW_PASS_STAGES],
}

impl BandControls {
    /// The first peak's center, in hertz, which the howl sings at.
    pub(super) fn hertz(&self) -> f64 {
        self.peaks[0].hertz
    }
}

/// The Growl filter's circuit as Drone drives it: its band-pass, at Drone's Dirt, seeded by the instrument.
#[derive(Clone, Copy)]
struct DroneGrowl(CompiledGrowl);

impl Default for DroneGrowl {
    fn default() -> DroneGrowl {
        DroneGrowl::new(0.0, 0.0)
    }
}

impl DroneGrowl {
    /// The band-pass at a Drive and an Uneven from 0 to 1, its circuit behind the band's halfbands.
    fn new(drive: f64, uneven: f64) -> DroneGrowl {
        let growl = CompiledGrowl::new(drive, uneven, GrowlPeak::default(), FilterMode::Band);
        DroneGrowl(growl.with_halfbands(GROWL_HALFBANDS))
    }
}

impl BandPath {
    /// The rate the band runs at, samples a second.
    fn band_rate(&self) -> f64 {
        OVERSAMPLING as f64 * self.rate
    }

    /// The Growl circuit's band-pass at a Dirt as its Drive, up to its fullest, its unit the instrument's.
    fn growl(&self, dirt: f64) -> DroneGrowl {
        let mut growl = DroneGrowl::new(dirt.min(1.0), self.growl_uneven);
        growl.0.seed(self.growl_seed);
        growl
    }

    /// What a side's path is set to at a setting.
    pub(super) fn controls(&self, setting: BandSetting) -> BandControls {
        let bias = DIRT_BIAS * setting.dirt;
        let damping = 1.0 / (Q_LEAST * (Q_MOST / Q_LEAST).powf(setting.reso));
        let low = integrator_gain(setting.low_pass_hertz(), self.rate);
        BandControls {
            drive: 1.0 + DIRT_MOST * setting.dirt,
            bias,
            rest: self.dirt.value(bias),
            peaks: self.peaks(&setting, damping),
            sounding_peaks: if setting.spacing > 0.0 { PAIR } else { 1 },
            damping,
            resonance: setting.reso,
            growl: self.growl(setting.dirt),
            howl: setting.howl * HOWL_GAIN,
            low_coefficients: BUTTERWORTH_FOUR_Q.map(|q| SvfCoefficients::new(low, 1.0 / q)),
        }
    }

    /// The band's two peaks, the second its spacing above the first and fading in as it leaves it, the two together as
    /// loud as one.
    fn peaks(&self, setting: &BandSetting, damping: f64) -> [BandPeak; PAIR] {
        let second = (setting.spacing / WHOLE_PEAK_OCTAVES).min(1.0);
        let whole = second.hypot(1.0);
        let peak = |hertz: f64, level: f64| {
            let hertz = hertz.clamp(LOWEST_BAND, HIGHEST_BAND);
            let gain = integrator_gain(hertz, self.band_rate());
            BandPeak { hertz, coefficients: SvfCoefficients::new(gain, damping), level }
        };
        [peak(setting.hertz, 1.0 / whole), peak(setting.second_hertz(), second / whole)]
    }
}

/// What one side takes in at a sample: the ring's mix for it, and the howl at the two moments of twice the rate.
#[derive(Clone, Copy)]
pub(super) struct SideInput {
    pub(super) mix: f64,
    pub(super) howls: [f64; OVERSAMPLING],
}

/// The Dirt stage, the band's peaks and the low-pass of one side, which the ring's mix for that side runs through;
/// Growl's circuits, one a peak, each made the first time it plays, run at the voice's rate between a halfband down and
/// back up.
#[derive(Clone, Copy, Default)]
pub(super) struct DroneChannel {
    halfband: Halfband,
    dirt: DirtStage,
    bands: [Svf; PAIR],
    growl_halfband: Halfband,
    growls: [Option<GrowlState>; PAIR],
    lows: [Svf; LOW_PASS_STAGES],
}

impl DroneChannel {
    /// One side's mix overdriven through its Dirt curve into the band-pass with the howl, soft limited, at twice the
    /// rate, then through the low-pass.
    #[inline]
    pub(super) fn process(
        &mut self,
        side: SideInput,
        controls: &BandControls,
        path: &BandPath,
    ) -> f64 {
        let SideInput { mix, howls } = side;
        let (first, second) = self.halfband.up(mix);
        let driven = [first, second].map(|input| {
            self.dirt.process(path.dirt, controls.drive * input + controls.bias) - controls.rest
        });
        let bands = match path.band {
            DroneBand::Clean => driven.map(|driven| self.clean_band(driven, controls)),
            DroneBand::Growl => self.growl_band(driven, controls, path.rate),
        };
        let mut out = [0.0; OVERSAMPLING];
        for ((band, howl), out) in bands.into_iter().zip(howls).zip(out.iter_mut()) {
            *out = soft_limit(band + controls.howl * howl);
        }
        let banded = self.halfband.down(out[0], out[1]);
        let [first, second] = controls.low_coefficients;
        let low = self.lows[0].process(banded, &first).low;
        self.lows[1].process(low, &second).low
    }

    /// One driven sample at twice the rate through each sounding peak of the clean band-pass, each peak at unity at its
    /// center.
    #[inline]
    fn clean_band(&mut self, driven: f64, controls: &BandControls) -> f64 {
        let peaks = controls.peaks.iter().zip(self.bands.iter_mut()).take(controls.sounding_peaks);
        let heard = peaks.map(|(peak, band)| {
            peak.level * controls.damping * band.process(driven, &peak.coefficients).band
        });
        heard.sum()
    }

    /// Two driven samples at twice the rate through each sounding peak of the Growl circuit's band-pass: brought down
    /// to the voice's rate, which takes away what the Dirt curve leaves above it, run behind the circuit's halfbands,
    /// and back up.
    #[inline]
    fn growl_band(
        &mut self,
        driven: [f64; OVERSAMPLING],
        controls: &BandControls,
        rate: f64,
    ) -> [f64; OVERSAMPLING] {
        let input = self.growl_halfband.down(driven[0], driven[1]);
        let sample = FilterInput { input, rate, edit_left: SETTLED };
        let peaks = controls.peaks.iter().zip(self.growls.iter_mut()).take(controls.sounding_peaks);
        let heard = peaks.map(|(peak, growl)| {
            let growl = growl.get_or_insert_with(|| GrowlState::new(rate));
            let tuned = CutoffAndResonance { cutoff: peak.hertz, resonance: controls.resonance };
            peak.level * growl.process(&controls.growl.0, tuned, sample)
        });
        let (first, second) = self.growl_halfband.up(GROWL_LEVEL * heard.sum::<f64>());
        [first, second]
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::setting::Setting;

    use super::super::{DIRT as DIRT_GAUGE, RESO};
    use super::*;
    use crate::dsp::testing::RATE;
    use crate::dsp::PERCENT;
    use crate::synth::filters::growl::UNEVEN;

    /// A share setting's start, from 0 to 1.
    fn starting(setting: &Setting<llamatron_core::editing::kinds::whole::WholeKind>) -> f64 {
        setting.default_value() as f64 / PERCENT
    }

    /// The band-pass at full Reso never sounds by itself: struck once, it rings and dies away within a second, the
    /// Howl alone standing for the guide's self-oscillation.
    #[test]
    fn the_band_pass_at_full_reso_rings_and_dies_away() {
        let (hertz, quiet, seconds) = (1_000.0, 1e-6, 1.0);
        let twice = OVERSAMPLING as f64 * RATE;
        let coefficients = SvfCoefficients::new(integrator_gain(hertz, twice), 1.0 / Q_MOST);
        let mut band = Svf::default();
        let struck = band.process(1.0, &coefficients).band;
        let rung: Vec<f64> = (0..(seconds * twice) as usize)
            .map(|_| band.process(0.0, &coefficients).band)
            .collect();
        assert!(struck.abs() > quiet);
        let last = rung.last().copied().unwrap_or_default();
        assert!(last.abs() < quiet, "{last}");
    }

    /// A square of whole hertz at a level, its harmonics summed up to 20 kHz, a whole second at the tests' rate.
    fn band_limited_square(hertz: usize, level: f64) -> Vec<f64> {
        use std::f64::consts::TAU;
        let (top, odd) = (20_000, 2);
        let mut out = vec![0.0; RATE as usize];
        for harmonic in (1..).step_by(odd).take_while(|harmonic| harmonic * hertz < top) {
            let (height, step) = (1.0 / harmonic as f64, TAU * (harmonic * hertz) as f64 / RATE);
            for (place, sample) in out.iter_mut().enumerate() {
                *sample += level * height * (step * place as f64).sin();
            }
        }
        out
    }

    /// Drone's Growl band at the starting Dirt and Reso leaves its stray tones more than 62 dB under the note at every
    /// band setting: a square through the Dirt curve, stepped down to the voice's rate, through the circuit at four
    /// times and back up.
    #[test]
    fn the_growl_band_is_clean_at_every_band_setting() {
        use crate::dsp::spectrum::stray_decibels_under;
        let (hertz, mix, seconds, top_hertz, most_stray) = (55, 0.5, 3, 20_000, -62.0);
        let path = BandPath {
            dirt: DroneDirt::Hard,
            band: DroneBand::Growl,
            rate: RATE,
            growl_uneven: starting(&UNEVEN),
            growl_seed: 1,
        };
        let square = band_limited_square(hertz, mix);
        // From the lowest band to the highest, three octaves apart: 20 Hz, 160 Hz, 1.3 kHz, 10 kHz and 18 kHz.
        let (octaves_apart, bands) = (3.0, 5);
        let band_settings = (0..bands)
            .map(|band| (LOWEST_BAND * (octaves_apart * f64::from(band)).exp2()).min(HIGHEST_BAND));
        for band_hertz in band_settings {
            let controls = path.controls(BandSetting {
                dirt: starting(&DIRT_GAUGE),
                hertz: band_hertz,
                spacing: 0.0,
                reso: starting(&RESO),
                howl: 0.0,
                closed: 0.0,
            });
            let mut channel = DroneChannel::default();
            let out: Vec<f32> = (0..seconds)
                .flat_map(|_| square.iter())
                .map(|&mix| {
                    let (first, second) = channel.halfband.up(mix);
                    let driven = [first, second].map(|input| {
                        channel.dirt.process(path.dirt, controls.drive * input + controls.bias)
                            - controls.rest
                    });
                    let [first, second] = channel.growl_band(driven, &controls, RATE);
                    channel.halfband.down(first, second) as f32
                })
                .collect();
            let stray = stray_decibels_under(&out, RATE as usize, hertz, top_hertz);
            assert!(stray < most_stray, "band {band_hertz} Hz: {stray:.1} dB");
        }
    }
}
