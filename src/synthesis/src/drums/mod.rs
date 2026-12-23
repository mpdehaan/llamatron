// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The built-in drum machine, MechaDrum: each recipe renders one whole hit from its five knobs, Pitch, Decay, Color, Shape
//! and Sweep, each 0 to 127, a note's pitch tuning it in half steps from middle C and its velocity brightening it.
//!
//! The recipes, a file each, model analog drum circuits (../llamatron_designs/notes/synthesis/QUALITY_RESEARCH.md,
//! section 9): a sine resonator swept down for the kicks, detuned tones and snapped noise for the snare, noise bursts for
//! the clap, six clashing squares for the hats, two squares through a band pass for the cowbell; and two are physical
//! models: the acoustic tom, a struck circular membrane's modes, and the Karplus-Strong drum, a waveguide whose samples
//! flip sign at random. This part holds what every recipe shares, and the registry of them.
//!
//! A hit is rendered on the reader thread when its note arrives, never in the audio callback, and kept. Its noise is
//! seeded by what it is and by the play's seed, so that one play's hits of a note match to the sample and another
//! play's differ. Every hit ends alike: a DC-blocking high
//! pass, a fade where it falls silent, and a gain so that its loudest moment peaks at -3 dB.

mod acoustic_tom;
mod circuit;
mod clap;
mod clipped_rim;
mod cowbell;
mod even_clap;
mod gated_snare;
mod hard_kick;
mod hats;
mod held_kick;
mod karplus_drum;
mod kick;
pub mod machines;
pub(crate) mod pictures;
mod rim;
mod snare;
mod synth_kick;
pub(crate) mod text;
mod triangle_tom;

use std::f64::consts::{PI, TAU};
use std::sync::Arc;

use crate::constants::spec;
use crate::dsp::{
    self, band_pass_pair, Biquad, PlaySeed, Random, BUTTERWORTH_Q, DECIBELS_A_DECADE, DECIBEL_BASE,
    HALF, MAX_CC_VALUE, MAX_VELOCITY, MIDDLE_C, OCTAVE, SEMITONES_AN_OCTAVE,
};
use crate::registry::{self, RegistryEntry};

/// The knob's middle, where a knob a spec leaves out stands; each knob's place among the five; and a velocity's top.
const MIDDLE_KNOB: f64 = 64.0;
const PITCH_KNOB: usize = 0;
const DECAY_KNOB: usize = 1;
const COLOR_KNOB: usize = 2;
const SHAPE_KNOB: usize = 3;
const SWEEP_KNOB: usize = 4;
/// The peak every hit is scaled to, in decibels; the smallest peak a hit is scaled from, so that silence divides by
/// nothing; and the fewest samples a fade or a click's rise is spread over.
const PEAK_DB: f64 = -3.0;
const SMALLEST_PEAK: f64 = 1e-12;
const FEWEST_SPREAD_SAMPLES: usize = 2;
/// How much longer a hit runs than its decay, and a little more, so that its tail is never cut.
const TAIL_STRETCH: f64 = 1.2;
const TAIL_PAD_SECONDS: f64 = 0.01;
/// The share of the sample rate under which every tone and band pass is kept, clear of the top.
const HIGHEST_SHARE: f64 = 0.45;
/// Where clipping turns hard: past this gain the clipped wave is pushed a little further, squaring it.
const HARD_CLIP_GAIN: f64 = 8.0;
const HARD_CLIP_PUSH: f64 = 1.1;
/// A click: how long it rises and falls, how far its silence runs after, as widths, and the high pass it is shaped by.
const CLICK_SECONDS: f64 = 0.001;
const CLICK_WIDTHS: usize = 8;
const CLICK_HIGH_PASS_HERTZ: f64 = 1000.0;
/// A noise burst's band pass.
const BURST_Q: f64 = 0.7;
const SILENT_DB: f64 = -80.0;
const END_FADE_SECONDS: f64 = 0.005;
const DC_BLOCK_HZ: f64 = 20.0;
const T60: f64 = 6.91;
const LONGEST_HIT_SECONDS: f64 = 4.0;

/// One hit of a drum, at the sample rate it was rendered for.
pub type HitSamples = Arc<Vec<f32>>;

/// The knobs as shares from 0 to 1, and what the note brings, which each machine's recipe reads.
#[derive(Clone, Copy)]
pub struct DrumHitInputs {
    pitch: f64,
    decay: f64,
    color: f64,
    shape: f64,
    sweep: f64,
    tuning: f64,
    hardness: f64,
    rate: f64,
}

/// How a drum machine renders a hit: from the strike its knobs and the note make, drawing from the hit's own noise.
pub(crate) type Build = fn(&DrumHitInputs, &mut Random) -> Vec<f64>;

/// Every drum machine, by the name a spec gives it, the file that holds it, and how it renders a hit.
pub static REGISTRY: &[RegistryEntry<Build>] = &[
    RegistryEntry {
        name: spec::KICK,
        file: "kick.rs",
        build: |strike, noise| kick::kick(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::HARD_KICK,
        file: "hard_kick.rs",
        build: |strike, noise| hard_kick::hard_kick(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::SYNTH_KICK,
        file: "synth_kick.rs",
        build: |strike, _noise| synth_kick::synth_kick(strike),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::SNARE,
        file: "snare.rs",
        build: |strike, noise| snare::snare(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::CLAP,
        file: "clap.rs",
        build: |strike, noise| clap::clap(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::RIM,
        file: "rim.rs",
        build: |strike, _noise| rim::rim(strike),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::HATS,
        file: "hats.rs",
        build: |strike, noise| hats::hats(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::COWBELL,
        file: "cowbell.rs",
        build: |strike, _noise| cowbell::cowbell(strike),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::ACOUSTIC_TOM,
        file: "acoustic_tom.rs",
        build: |strike, noise| acoustic_tom::acoustic_tom(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::KARPLUS_DRUM,
        file: "karplus_drum.rs",
        build: |strike, noise| karplus_drum::karplus_drum(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::HELD_KICK,
        file: "held_kick.rs",
        build: |strike, noise| held_kick::held_kick(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::GATED_SNARE,
        file: "gated_snare.rs",
        build: |strike, noise| gated_snare::gated_snare(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::EVEN_CLAP,
        file: "even_clap.rs",
        build: |strike, noise| even_clap::even_clap(strike, noise),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::CLIPPED_RIM,
        file: "clipped_rim.rs",
        build: |strike, _noise| clipped_rim::clipped_rim(strike),
        pictures: pictures::PLAN,
    },
    RegistryEntry {
        name: spec::TRIANGLE_TOM,
        file: "triangle_tom.rs",
        build: |strike, noise| triangle_tom::triangle_tom(strike, noise),
        pictures: pictures::PLAN,
    },
];

/// The files of the drums' folder that are no machine of their own, besides its shared mod.rs.
#[cfg(test)]
pub(crate) const HELPERS: &[&str] = &["circuit.rs", "machines.rs", "pictures.rs", "text.rs"];

/// A note a drum is asked to play: its machine by name, its knobs, the note's pitch and velocity, the sample rate and
/// the play's seed.
pub struct DrumNote<'a> {
    pub machine: &'a str,
    pub knobs: &'a [f64],
    pub pitch: f64,
    pub velocity: f64,
    pub rate: f64,
    pub seed: PlaySeed,
}

/// One hit of a drum note; a machine no registry holds plays nothing, as every registry's name that builds nothing.
pub fn render_hit(note: &DrumNote<'_>) -> HitSamples {
    let DrumNote { machine, knobs, pitch, velocity, rate, seed: play } = *note;
    let knob = |place: usize| knobs.get(place).copied().unwrap_or(MIDDLE_KNOB) / MAX_CC_VALUE;
    let strike = DrumHitInputs {
        pitch: knob(PITCH_KNOB),
        decay: knob(DECAY_KNOB),
        color: knob(COLOR_KNOB),
        shape: knob(SHAPE_KNOB),
        sweep: knob(SWEEP_KNOB),
        tuning: OCTAVE.powf((pitch - MIDDLE_C) / SEMITONES_AN_OCTAVE),
        hardness: velocity / MAX_VELOCITY,
        rate,
    };
    let whole: Vec<String> = knobs.iter().map(|knob| format!("{}", *knob as i64)).collect();
    let seed = dsp::crc32(format!("{machine}:{}:{pitch}:{velocity}", whole.join(",")).as_bytes());
    let mut noise = Random::new(play.mixed(u64::from(seed)));
    let Some(entry) = registry::entry(REGISTRY, machine) else {
        return Arc::new(Vec::new());
    };
    let made = (entry.build)(&strike, &mut noise);
    Arc::new(finished(made, rate))
}

/// A hit high-passed against DC, faded where it falls silent, at its peak gain.
fn finished(mut hit: Vec<f64>, rate: f64) -> Vec<f32> {
    dsp::filtered(&mut [Biquad::high_pass(DC_BLOCK_HZ, BUTTERWORTH_Q, rate)], &mut hit);
    let loudest =
        hit.iter().fold(0.0_f64, |most, sample| most.max(sample.abs())).max(SMALLEST_PEAK);
    let floor = DECIBEL_BASE.powf(SILENT_DB / DECIBELS_A_DECADE) * loudest;
    let end = hit
        .iter()
        .rposition(|sample| sample.abs() > floor)
        .map(|place| place + 1)
        .unwrap_or(hit.len());
    hit.truncate(end);
    let fade = ((END_FADE_SECONDS * rate) as usize).min(end);
    for place in 0..fade {
        hit[end - fade + place] *=
            1.0 - place as f64 / (fade.max(FEWEST_SPREAD_SAMPLES) - 1) as f64;
    }
    let peak = hit.iter().fold(0.0_f64, |most, sample| most.max(sample.abs()));
    let gain = if peak > 0.0 { DECIBEL_BASE.powf(PEAK_DB / DECIBELS_A_DECADE) / peak } else { 0.0 };
    hit.iter().map(|sample| (sample * gain) as f32).collect()
}

/// How many samples a hit of a decay runs for: a little longer than the decay, never longer than the longest hit.
fn length(seconds: f64, rate: f64) -> usize {
    ((seconds * TAIL_STRETCH + TAIL_PAD_SECONDS).min(LONGEST_HIT_SECONDS) * rate) as usize
}

/// A phase that runs on by a frequency each sample, starting at zero, as the running sum the recipes read.
struct PhaseAccumulator {
    phase: f64,
    rate: f64,
}

impl PhaseAccumulator {
    fn new(rate: f64) -> PhaseAccumulator {
        PhaseAccumulator { phase: 0.0, rate }
    }

    #[inline]
    fn next(&mut self, frequency: f64) -> f64 {
        self.phase += TAU * frequency / self.rate;
        self.phase
    }
}

/// A hit soft-clipped at a gain, scaled back to full at its top, and pushed harder past the hard-clip gain.
fn clip(body: &mut [f64], gain: f64) {
    let scale = 1.0 / gain.tanh();
    for sample in body.iter_mut() {
        let mut clipped = (gain * *sample).tanh() * scale;
        if gain > HARD_CLIP_GAIN {
            clipped = (clipped * HARD_CLIP_PUSH).clamp(-1.0, 1.0);
        }
        *sample = clipped;
    }
}

/// A click added to a hit's start: a raised cosine a millisecond wide at a level, high-passed.
fn click(body: &mut [f64], rate: f64, level: f64) {
    let width = ((CLICK_SECONDS * rate) as usize).max(1);
    let mut click = vec![0.0; body.len().min(width * CLICK_WIDTHS)];
    for (place, sample) in click.iter_mut().enumerate().take(width) {
        *sample = level
            * HALF
            * (1.0 + (PI * place as f64 / (width.max(FEWEST_SPREAD_SAMPLES) - 1) as f64).cos());
    }
    dsp::filtered(&mut [Biquad::high_pass(CLICK_HIGH_PASS_HERTZ, BUTTERWORTH_Q, rate)], &mut click);
    for (sample, added) in body.iter_mut().zip(click) {
        *sample += added;
    }
}

/// A burst of noise added to a hit: its level, the seconds it falls over, and the hertz it is band-passed around.
#[derive(Clone, Copy)]
struct NoiseBurst {
    level: f64,
    decay: f64,
    center: f64,
}

/// A burst of noise added to a hit's body at a rate.
fn noise_burst(body: &mut [f64], noise: &mut Random, rate: f64, burst: NoiseBurst) {
    let NoiseBurst { level, decay, center } = burst;
    if level <= 0.0 {
        return;
    }
    let mut sounded: Vec<f64> = (0..body.len())
        .map(|place| noise.normal() * (-(place as f64 / rate) / decay).exp() * level)
        .collect();
    dsp::filtered(&mut band_pass_pair(center, BURST_Q, rate), &mut sounded);
    for (sample, added) in body.iter_mut().zip(sounded) {
        *sample += added;
    }
}

/// The second and third harmonics, by their numbers.
const SECOND_HARMONIC: f64 = 2.0;
const THIRD_HARMONIC: f64 = 3.0;

#[cfg(test)]
mod tests {
    use super::kick::{KICK_LOWEST_HERTZ, KICK_OCTAVES};
    use super::*;

    #[test]
    fn every_machine_renders_a_finite_hit_peaking_at_minus_three_decibels() {
        for machine in REGISTRY.iter().map(|entry| entry.name) {
            let (rate, velocity, shortest_hit) = (48000.0, 100.0, 100);
            let hit = render_hit(&DrumNote {
                machine,
                knobs: &[MIDDLE_KNOB; SWEEP_KNOB + 1],
                pitch: MIDDLE_C,
                velocity,
                rate,
                seed: PlaySeed::default(),
            });
            assert!(hit.len() > shortest_hit, "{machine}");
            let peak = hit.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
            assert!(hit.iter().all(|sample| sample.is_finite()), "{machine}");
            let (minus_three_decibels, tolerance) = (0.7079, 0.01);
            assert!((peak - minus_three_decibels).abs() < tolerance, "{machine} {peak}");
        }
    }

    /// A hit of a machine at its middle knobs but for one.
    fn hit_with(machine: &str, place: usize, knob: f64) -> HitSamples {
        let (rate, velocity) = (48000.0, 100.0);
        let mut knobs = [MIDDLE_KNOB; SWEEP_KNOB + 1];
        knobs[place] = knob;
        let seed = PlaySeed::default();
        render_hit(&DrumNote { machine, knobs: &knobs, pitch: MIDDLE_C, velocity, rate, seed })
    }

    /// The loudest sample of a hit between two moments.
    fn loudest(hit: &HitSamples, from: f64, to: f64) -> f32 {
        let rate = 48000.0;
        hit[(from * rate) as usize..(to * rate) as usize]
            .iter()
            .fold(0.0_f32, |most, sample| most.max(sample.abs()))
    }

    #[test]
    fn a_held_kick_stays_flat_and_then_stops() {
        let hit = hit_with(spec::HELD_KICK, COLOR_KNOB, 0.0);
        let (early, settled, held) = (0.02, 0.035, 0.055);
        let (late, near) = (0.06, 0.1);
        let first = loudest(&hit, early, settled);
        let second = loudest(&hit, settled, late);
        assert!((first / second - 1.0).abs() < near, "{first} {second}");
        let rate = 48000.0;
        assert!(hit.len() as f64 / rate > held);
    }

    #[test]
    fn a_gated_snares_length_follows_decay() {
        let lengths = [0.0, MIDDLE_KNOB, MAX_CC_VALUE]
            .map(|decay| hit_with(spec::GATED_SNARE, DECAY_KNOB, decay).len());
        assert!(lengths.is_sorted(), "{lengths:?}");
    }

    #[test]
    fn an_even_clap_has_four_bursts_alike() {
        let hit = hit_with(spec::EVEN_CLAP, SHAPE_KNOB, 0.0);
        let bursts = [0.0, 0.0098, 0.0215, 0.0314];
        let spaced = 1.0;
        let wide = 0.003;
        let levels = bursts.map(|start| loudest(&hit, start * spaced, start * spaced + wide));
        let gaps = [0.0065, 0.0185, 0.0285];
        let quietest_burst = levels.iter().fold(1.0_f32, |least, level| least.min(*level));
        for gap in gaps {
            let between = loudest(&hit, gap, gap + wide / 2.0);
            assert!(between < quietest_burst, "{between} in a gap, {levels:?}");
        }
    }

    /// The sine kick: at Color, Shape and Sweep 0 the Kick is a pure decaying sine, its second and third harmonics more
    /// than 60 dB under its fundamental, ringing for as long as a long Decay asks.
    #[test]
    fn the_kick_at_no_color_shape_or_sweep_is_a_pure_sine() {
        let (rate, long_decay) = (48000.0, 100.0);
        let (middle_knob, middle_c, loudest) = (64.0, 60.0, 127.0);
        let hit = render_hit(&DrumNote {
            machine: spec::KICK,
            knobs: &[middle_knob, long_decay, 0.0, 0.0, 0.0],
            pitch: middle_c,
            velocity: loudest,
            rate,
            seed: PlaySeed::default(),
        });
        let fundamental =
            KICK_LOWEST_HERTZ * OCTAVE.powf(KICK_OCTAVES * middle_knob / MAX_CC_VALUE);
        // A Hann window over a stretch of the ring, so that the decay's own spread of frequencies stays out of the reading.
        let (from_seconds, to_seconds) = (0.2, 0.7);
        let (from, to) = ((from_seconds * rate) as usize, (to_seconds * rate) as usize);
        let level = |frequency: f64| {
            let (mut real, mut imaginary) = (0.0, 0.0);
            for place in from..to {
                let window = HALF - HALF * (TAU * (place - from) as f64 / (to - from) as f64).cos();
                let angle = TAU * frequency * place as f64 / rate;
                real += hit[place] as f64 * window * angle.cos();
                imaginary += hit[place] as f64 * window * angle.sin();
            }
            (real * real + imaginary * imaginary).sqrt()
        };
        let quietest_db = -60.0;
        for harmonic in [SECOND_HARMONIC, THIRD_HARMONIC] {
            let below =
                DECIBELS_A_DECADE * (level(fundamental * harmonic) / level(fundamental)).log10();
            assert!(below < quietest_db, "harmonic {harmonic} at {below} dB");
        }
        assert!(hit.len() as f64 / rate > 1.0, "a long Decay rings over a second");
    }
}
