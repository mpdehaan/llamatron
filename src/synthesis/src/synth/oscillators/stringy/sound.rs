// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Stringy: the divide-down string ensemble.
//!
//! One master clock near 2 MHz is divided by twelve fixed whole numbers into the top octave, C sharp to C, and each of
//! those is halved again and again by flip-flops for the octaves below, so that every key has a tone waiting and every
//! C is the same wave counted down. A key's tone is a function of the master's count alone: the count of a pitch class
//! started where the instrument's seed set it and has run since the song began, so that every key, held at any time,
//! plays from the one shared source, and an export plays as the instrument does live. A second master a few cents away
//! (Detune) gives every key a second tone, beating at a rate that doubles with every octave.
//!
//! The dividers are worked out once a sample for the whole instrument, a span of samples at a time
//! (`oscillators/source.rs`), each pitch class's halvings that the keys held read, so that a key adds only its gate and
//! its sections; a bend moves the masters, and so every key, together.
//!
//! A flip-flop's square is band-limited at its edges by the four-sample polyBLEP (`dsp/blep.rs`). The near-saw is the
//! staircase of a note's square and its upper octaves at halving levels, `sq(f) + sq(2f)/2 + sq(4f)/4 + sq(8f)/8`,
//! sixteen steps a cycle, each octave above the top octave missing as it is on the instrument. The six sections mix
//! staircases and squares at 16', 8' and 4' into two formant paths, bowed and blown, a peak and a high cut each, which
//! Brightness opens. Each key gates its tone through a contour of its own, Crescendo rising and Sustain falling after
//! the key is let go; a key opens wherever its tone stands, with a soft click Age makes louder. Age also lets the
//! masters drift slowly and the dividers wobble.

use std::f64::consts::TAU;

use llamatron_core::editing::described::HasSettings;

use super::settings::{StringyOscillators, SECTIONS};
use super::{AGE, BRIGHTNESS, CRESCENDO, DETUNE, SUSTAIN};
use crate::dsp::blep::pulse;
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::{signed_draw, Random, MILLISECONDS_A_SECOND, OCTAVE, TENTHS_A_CENT};
use crate::synth::oscillators::source::{SourceClock, SourceSpan, SOURCE_SPAN};
use crate::synth::oscillators::{OscillatorSample, OscillatorState, SampledNote};

/// How many sections Stringy mixes.
pub(crate) const SECTION_COUNT: usize = 6;
/// The master clock, set so that the top octave's A is in tune: A at 7040 Hz times its divisor.
const MASTER_HERTZ: f64 = 1_999_360.0;
/// The top octave's divisors, C sharp up to C: the nearest whole numbers to equal temperament.
const DIVISORS: [f64; KEYS_AN_OCTAVE] =
    [451.0, 426.0, 402.0, 379.0, 358.0, 338.0, 319.0, 301.0, 284.0, 268.0, 253.0, 239.0];
const KEYS_AN_OCTAVE: usize = 12;
/// The top octave's lowest key, C sharp, and its highest, C, as MIDI numbers.
const TOP_LOWEST_KEY: i64 = 109;
const TOP_HIGHEST_KEY: i64 = TOP_LOWEST_KEY + KEYS_AN_OCTAVE as i64 - 1;
/// How many halvings a pitch class's dividers count, from its top-octave tone down to the 16' of MIDI's lowest key.
const HALVINGS: usize = 12;
/// How many halvings each square stands below the note's own 8' tone, from the 16' down to the last of the 4'
/// staircase's octaves, and how many octaves a staircase sums.
const SQUARES: usize = 6;
const STAIR_STEPS: usize = 4;
/// A staircase's peak, `1 + 1/2 + 1/4 + 1/8`, which brings it to full scale.
const STAIR_PEAK: f64 = 1.875;
/// The footages a section draws on, each a place among the squares: 16', 8' and 4'.
const FOOTAGES: usize = 3;
/// How loud the sections sound together, against full scale.
const LEVEL: f64 = 0.32;
/// The formant paths: their peaks' centers in hertz, Qs and gains, and their high cuts' corners at no Brightness and
/// at full.
const BOWED_PEAK_HERTZ: f64 = 1_400.0;
const BOWED_PEAK_Q: f64 = 1.0;
const BOWED_PEAK_GAIN: f64 = 2.0;
const BOWED_CUT_HERTZ: (f64, f64) = (2_500.0, 12_000.0);
const BLOWN_PEAK_HERTZ: f64 = 950.0;
const BLOWN_PEAK_Q: f64 = 1.4;
const BLOWN_PEAK_GAIN: f64 = 2.5;
const BLOWN_CUT_HERTZ: (f64, f64) = (1_500.0, 8_000.0);
const CUT_Q: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// How far Brightness moves the formants' centers, from this share of themselves to its reciprocal.
const FORMANT_SWING: f64 = 0.8;
/// How quiet a contour falls before its key is silent for good.
const SILENT: f64 = 1e-4;
/// How many time constants each contour's time spans: Crescendo is the time to about 95%, Sustain the time to silence.
const RISE_SPANS: f64 = 3.0;
const FALL_SPANS: f64 = 9.21;
/// The cents in an octave.
const CENTS_AN_OCTAVE: f64 = 1200.0;
/// The masters' drift at full Age: how far each strays, as a share of its frequency, and the rates of its two slow
/// movements in hertz.
const DRIFT_SHARE: f64 = 0.0015;
const DRIFT_HERTZ: [f64; DRIFTS] = [0.071, 0.133];
const DRIFTS: usize = 2;
/// The dividers' wobble at full Age, in cycles of the top octave's tone, and the range of its rates in hertz.
const WOBBLE_CYCLES: f64 = 0.4;
const WOBBLE_HERTZ: (f64, f64) = (2.0, 4.0);
/// The click of a key at full Age, its level and how fast it dies, in seconds.
const CLICK_LEVEL: f64 = 0.08;
const CLICK_SECONDS: f64 = 0.002;
const CLICK_LENGTH_SECONDS: f64 = 0.012;
const CLICK_SEED: u64 = 0x5EED_0C11;
const MASTERS: usize = 2;
/// A flip-flop's square is high for half its cycle.
const FLIP_FLOP_DUTY: f64 = 0.5;
const SEED: u64 = 1_970;

/// How a section is voiced: its staircases and its squares at 16', 8' and 4', and the formant path it goes through.
struct SectionVoicing {
    stairs: [f64; FOOTAGES],
    squares: [f64; FOOTAGES],
    path: FormantPath,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FormantPath {
    Bowed,
    Blown,
}

/// Violin, Viola, Cello, Bass, Horn and Trumpet: the violins' 8' and 4' staircases, the violas' 8' with a little 16',
/// the cellos' 16' over 8', the basses' 16' staircase and square through the darker path, the horns' hollow squares and
/// the trumpets' staircases with a square, both through it too.
const VOICINGS: [SectionVoicing; SECTION_COUNT] = [
    SectionVoicing { stairs: [0.0, 1.0, 0.6], squares: [0.0; FOOTAGES], path: FormantPath::Bowed },
    SectionVoicing { stairs: [0.3, 1.0, 0.0], squares: [0.0; FOOTAGES], path: FormantPath::Bowed },
    SectionVoicing { stairs: [1.0, 0.5, 0.0], squares: [0.0; FOOTAGES], path: FormantPath::Bowed },
    SectionVoicing { stairs: [0.5, 0.0, 0.0], squares: [0.7, 0.0, 0.0], path: FormantPath::Blown },
    SectionVoicing { stairs: [0.0; FOOTAGES], squares: [0.0, 1.0, 0.3], path: FormantPath::Blown },
    SectionVoicing { stairs: [0.0, 1.0, 0.5], squares: [0.0, 0.3, 0.0], path: FormantPath::Blown },
];

/// How much of each footage's staircase and square one formant path takes, from the sections' levels together.
#[derive(Clone, Copy, Default)]
struct PathMix {
    stairs: [f64; FOOTAGES],
    squares: [f64; FOOTAGES],
}

impl PathMix {
    /// What the path takes of a sample's footages.
    #[inline]
    fn of(&self, stairs: &[f64; FOOTAGES], squares: &[f64; SQUARES]) -> f64 {
        (0..FOOTAGES)
            .map(|footage| {
                self.stairs[footage] * stairs[footage] + self.squares[footage] * squares[footage]
            })
            .sum()
    }
}

/// A formant path's peak and high cut.
#[derive(Clone, Copy)]
struct Formant {
    peak: SvfCoefficients,
    cut: SvfCoefficients,
}

/// A formant path's own filters in one voice.
#[derive(Clone, Copy, Default)]
struct FormantFilters {
    peak: Svf,
    cut: Svf,
}

impl FormantFilters {
    #[inline]
    fn process(&mut self, input: f64, formant: &Formant, gain: f64) -> f64 {
        let band = self.peak.process(input, &formant.peak).band * formant.peak.damping;
        self.cut.process(input + (gain - 1.0) * band, &formant.cut).low
    }
}

/// What one key remembers: its contour, its formant filters and its click's noise.
#[derive(Clone, Copy, Default)]
pub(crate) struct StringyState {
    contour: f64,
    bowed: FormantFilters,
    blown: FormantFilters,
    noise: u64,
}

/// One master: how much faster it runs than the first, how much of each key it gives, where each top-octave counter
/// stood as the song began, in cycles, and the phases of its two drifts.
#[derive(Clone, Copy)]
struct Master {
    ratio: f64,
    share: f64,
    starts: [f64; KEYS_AN_OCTAVE],
    drift_phases: [f64; DRIFTS],
}

pub struct Stringy {
    masters: [Master; MASTERS],
    master_count: usize,
    bowed_mix: PathMix,
    blown_mix: PathMix,
    bowed: Formant,
    blown: Formant,
    rise_share: f64,
    fall_share: f64,
    age: f64,
    /// Each top-octave divider's wobble: its rate in hertz and its phase.
    wobbles: [(f64, f64); KEYS_AN_OCTAVE],
    dividers: Dividers,
}

/// The dividers through a span: the masters' clock, and each pitch class's band-limited square at each halving, the
/// masters summed, for the halvings the keys held read.
struct Dividers {
    clock: SourceClock,
    squares: [[[f64; SOURCE_SPAN]; HALVINGS]; KEYS_AN_OCTAVE],
    /// What each halving scales its pitch class's count by.
    scales: [f64; HALVINGS],
}

/// A sample of the span the dividers count down at: its place, the masters' time and step there, in seconds, and each
/// master's time moved by its drift.
struct DividerSample {
    place: usize,
    time: f64,
    step: f64,
    drifted: [f64; MASTERS],
}

/// A key's place on the divider: the top-octave key it is counted down from, and how many halvings below it it stands.
#[derive(Clone, Copy)]
struct DividedKey {
    top: usize,
    halvings: i32,
}

impl DividedKey {
    /// A key's place, a key above the top octave folded back into it, as the instrument has no tone above.
    fn of(key: i64) -> DividedKey {
        let from_top = (key - TOP_LOWEST_KEY).rem_euclid(KEYS_AN_OCTAVE as i64);
        let halvings = (TOP_LOWEST_KEY + from_top - key).max(0) / KEYS_AN_OCTAVE as i64;
        DividedKey { top: from_top as usize, halvings: halvings as i32 }
    }

    /// The key's frequency on a master running at a ratio to the first.
    fn hertz(self, ratio: f64) -> f64 {
        MASTER_HERTZ * ratio / DIVISORS[self.top] / OCTAVE.powi(self.halvings)
    }

    /// The halving of its pitch class's dividers that one of the key's squares reads, from its 16' down, or None for
    /// one above the top octave or below the lowest key's 16'.
    fn square_halving(self, square: usize) -> Option<usize> {
        let halving = self.halvings + 1 - square as i32;
        usize::try_from(halving).ok().filter(|halving| *halving < HALVINGS)
    }
}

/// How many cycles a top-octave divider has counted on a master, from where the song began, at the master's drifted
/// time and with the divider's wobble: the one count every key of its pitch class halves.
#[inline]
fn top_cycles(master: &Master, top: usize, drifted: f64, wobble: f64) -> f64 {
    MASTER_HERTZ * master.ratio / DIVISORS[top] * drifted + master.starts[top] + wobble
}

impl Stringy {
    /// Stringy from its settings, at a sample rate, its masters' counters at rest until the instrument seeds them.
    pub(crate) fn compiled(settings: &StringyOscillators, rate: f64) -> Stringy {
        let shares = SECTIONS.map(|section| settings.share_of(section));
        let together = shares.iter().sum::<f64>().max(1.0);
        let mut bowed_mix = PathMix::default();
        let mut blown_mix = PathMix::default();
        for (voicing, share) in VOICINGS.iter().zip(shares) {
            let mix = match voicing.path {
                FormantPath::Bowed => &mut bowed_mix,
                FormantPath::Blown => &mut blown_mix,
            };
            for footage in 0..FOOTAGES {
                mix.stairs[footage] += voicing.stairs[footage] * share / together / STAIR_PEAK;
                mix.squares[footage] += voicing.squares[footage] * share / together;
            }
        }
        let brightness = settings.share_of(&BRIGHTNESS);
        let formant = |center: f64, quality: f64, (dark, bright): (f64, f64)| {
            let moved = center * FORMANT_SWING.powf(1.0 - 2.0 * brightness);
            Formant {
                peak: SvfCoefficients::new(integrator_gain(moved, rate), 1.0 / quality),
                cut: SvfCoefficients::new(
                    integrator_gain(dark + (bright - dark) * brightness, rate),
                    1.0 / CUT_Q,
                ),
            }
        };
        let detune_cents = settings.get(&DETUNE) as f64 / TENTHS_A_CENT;
        let master_count = if detune_cents > 0.0 { MASTERS } else { 1 };
        let share = 1.0 / master_count as f64;
        let master = |ratio: f64| Master {
            ratio,
            share,
            starts: [0.0; KEYS_AN_OCTAVE],
            drift_phases: [0.0; DRIFTS],
        };
        let contour_share = |setting, spans: f64| {
            let seconds = settings.get(setting) as f64 / MILLISECONDS_A_SECOND;
            1.0 - (-spans / (seconds * rate)).exp()
        };
        Stringy {
            masters: [master(1.0), master(OCTAVE.powf(detune_cents / CENTS_AN_OCTAVE))],
            master_count,
            bowed_mix,
            blown_mix,
            bowed: formant(BOWED_PEAK_HERTZ, BOWED_PEAK_Q, BOWED_CUT_HERTZ),
            blown: formant(BLOWN_PEAK_HERTZ, BLOWN_PEAK_Q, BLOWN_CUT_HERTZ),
            rise_share: contour_share(&CRESCENDO, RISE_SPANS),
            fall_share: contour_share(&SUSTAIN, FALL_SPANS),
            age: settings.share_of(&AGE),
            wobbles: [(WOBBLE_HERTZ.0, 0.0); KEYS_AN_OCTAVE],
            dividers: Dividers {
                clock: SourceClock::new(rate, TOP_HIGHEST_KEY as f64),
                squares: [[[0.0; SOURCE_SPAN]; HALVINGS]; KEYS_AN_OCTAVE],
                scales: std::array::from_fn(|halving| OCTAVE.powi(-(halving as i32))),
            },
        }
    }

    /// Where the instrument's counters stand as the song begins, its masters' drifts and its dividers' wobbles, drawn
    /// from its number.
    pub(crate) fn seed(&mut self, seed: u64) {
        let mut random = Random::new(SEED.wrapping_add(seed));
        for master in &mut self.masters {
            master.starts = std::array::from_fn(|_| random.uniform());
            master.drift_phases = std::array::from_fn(|_| random.between(0.0, TAU));
        }
        self.wobbles = std::array::from_fn(|_| {
            (random.between(WOBBLE_HERTZ.0, WOBBLE_HERTZ.1), random.between(0.0, TAU))
        });
    }

    /// Seed a key's click's noise as its note begins.
    pub(crate) fn free_run(state: &mut OscillatorState, random: f64) {
        state.stringy.noise = random.to_bits() ^ CLICK_SEED;
    }

    /// Work out the dividers through a span, each pitch class's halvings that the keys of the pitches given read.
    pub(crate) fn run_source(&mut self, span: SourceSpan, keys: impl Iterator<Item = f64>) {
        let mut wanted = [[false; HALVINGS]; KEYS_AN_OCTAVE];
        for key in keys {
            let divided = DividedKey::of(key.round() as i64);
            for halving in (0..SQUARES).filter_map(|square| divided.square_halving(square)) {
                wanted[divided.top][halving] = true;
            }
        }
        self.dividers.clock.run(span);
        let count = span.count.min(SOURCE_SPAN);
        for (top, halvings) in wanted.iter().enumerate() {
            for (halving, _) in halvings.iter().enumerate().filter(|(_, wanted)| **wanted) {
                self.dividers.squares[top][halving][..count].fill(0.0);
            }
        }
        for place in 0..count {
            let time = self.dividers.clock.times[place];
            let now = DividerSample {
                place,
                time,
                step: self.dividers.clock.steps[place],
                drifted: std::array::from_fn(|master| self.drifted(&self.masters[master], time)),
            };
            for (top, halvings) in wanted.iter().enumerate() {
                if halvings.contains(&true) {
                    self.count_down(top, halvings, &now);
                }
            }
        }
    }

    /// Add each master's band-limited square at a pitch class's wanted halvings at a sample of the span.
    #[inline]
    fn count_down(&mut self, top: usize, halvings: &[bool; HALVINGS], now: &DividerSample) {
        let wobble = self.wobble(top, now.time);
        for (master, drifted) in self.masters[..self.master_count].iter().zip(now.drifted) {
            let cycles = top_cycles(master, top, drifted, wobble);
            let top_step = DividedKey { top, halvings: 0 }.hertz(master.ratio) * now.step;
            for halving in (0..HALVINGS).filter(|halving| halvings[*halving]) {
                let scale = self.dividers.scales[halving];
                let phase = (cycles * scale).rem_euclid(1.0);
                self.dividers.squares[top][halving][now.place] +=
                    master.share * pulse(phase, top_step * scale, FLIP_FLOP_DUTY);
            }
        }
    }

    /// A master's time at a key's clock, moved by its drift.
    #[inline]
    fn drifted(&self, master: &Master, clock: f64) -> f64 {
        if self.age == 0.0 {
            return clock;
        }
        let drift: f64 = DRIFT_HERTZ
            .iter()
            .zip(master.drift_phases)
            .map(|(hertz, phase)| (TAU * hertz * clock + phase).sin() / (TAU * hertz))
            .sum();
        clock + self.age * DRIFT_SHARE * drift
    }

    /// How far a top-octave divider's count wobbles at the masters' time, in cycles of its tone.
    #[inline]
    fn wobble(&self, top: usize, clock: f64) -> f64 {
        let (wobble_hertz, wobble_phase) = self.wobbles[top];
        self.age * WOBBLE_CYCLES * (TAU * wobble_hertz * clock + wobble_phase).sin()
    }

    /// The squares a key reads at a place in the span, from its 16' down, an octave above the top octave silent.
    #[inline]
    fn squares(&self, divided: DividedKey, place: usize) -> [f64; SQUARES] {
        std::array::from_fn(|square| {
            divided
                .square_halving(square)
                .map_or(0.0, |halving| self.dividers.squares[divided.top][halving][place])
        })
    }

    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> OscillatorSample {
        let divided = DividedKey::of(note.pitch.round() as i64);
        let squares = self.squares(divided, self.dividers.clock.place(note.at));
        let voice = &mut state.stringy;
        let stairs: [f64; FOOTAGES] = std::array::from_fn(|footage| {
            (0..STAIR_STEPS).map(|step| squares[footage + step] / OCTAVE.powi(step as i32)).sum()
        });
        let click = if note.seconds < CLICK_LENGTH_SECONDS && self.age > 0.0 {
            let noise = signed_draw(&mut voice.noise, CLICK_SEED);
            self.age * CLICK_LEVEL * noise * (-note.seconds / CLICK_SECONDS).exp()
        } else {
            0.0
        };
        let bowed = self.bowed_mix.of(&stairs, &squares) + click;
        let blown = self.blown_mix.of(&stairs, &squares);
        let sounded = voice.bowed.process(bowed, &self.bowed, BOWED_PEAK_GAIN)
            + voice.blown.process(blown, &self.blown, BLOWN_PEAK_GAIN);
        let released = note.released.is_some_and(|released| note.seconds >= released);
        let (target, share) =
            if released { (0.0, self.fall_share) } else { (1.0, self.rise_share) };
        voice.contour += (target - voice.contour) * share;
        let is_over = released && voice.contour < SILENT;
        OscillatorSample::ending((sounded * voice.contour * LEVEL, is_over))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::dsp::testing::{QUARTER_SECOND, RATE, SECOND, TENTH_SECOND};
    use crate::dsp::SEMITONES_AN_OCTAVE;
    use crate::synth::oscillators::OscillatorModulation;

    /// How near two worked-out values must be to count as one, the notes the tests play, and the ratio of an octave.
    const SAME: f64 = 1e-9;
    const MIDDLE_A: i64 = 69;
    const A_BELOW: i64 = 57;
    const MIDDLE_C: i64 = 60;

    /// Stringy with the given settings over its starting ones, seeded as an instrument.
    fn stringy(pairs: &[(&str, Data)]) -> Stringy {
        let spec =
            Data::Map(pairs.iter().map(|(key, value)| (Data::from(*key), value.clone())).collect());
        let mut built = Stringy::compiled(&StringyOscillators::from_data(&spec), RATE);
        let seed = 1;
        built.seed(seed);
        built
    }

    /// A key of a pitch held from a sample of the song and let go some seconds into its note, if it is.
    #[derive(Clone, Copy)]
    struct Held {
        pitch: f64,
        from: usize,
        released: Option<f64>,
    }

    impl Held {
        /// A key of a pitch held from a sample to the end.
        fn from(pitch: i64, from: usize) -> Held {
            Held { pitch: pitch as f64, from, released: None }
        }
    }

    /// A key as it plays: what it is, what it remembers, what it gave and the sample it ended on, if it did.
    struct Playing {
        key: Held,
        state: OscillatorState,
        out: Vec<f64>,
        ended: Option<usize>,
    }

    impl Playing {
        /// Play the key through a span of the song that starts on a sample, until it ends.
        fn play(&mut self, built: &Stringy, first: usize, count: usize) {
            let from = first.max(self.key.from);
            for place in from..first + count {
                if self.ended.is_some() {
                    return;
                }
                let note = SampledNote {
                    pitch: self.key.pitch,
                    seconds: (place - self.key.from) as f64 / RATE,
                    released: self.key.released,
                    moves: OscillatorModulation::default(),
                    rate: RATE,
                    at: place - first,
                };
                let sampled = built.sample(&mut self.state, note);
                self.out[place] = sampled.left;
                self.ended = sampled.is_over.then_some(place);
            }
        }
    }

    /// What keys played together through the dividers give, a number of samples of the song: each key's samples alone,
    /// silent before it begins, and the sample each ended on, if it did.
    fn played(
        built: &mut Stringy,
        keys: &[Held],
        samples: usize,
    ) -> Vec<(Vec<f64>, Option<usize>)> {
        let mut playing: Vec<Playing> = keys
            .iter()
            .map(|key| {
                let mut state = OscillatorState::default();
                Stringy::free_run(&mut state, 0.0);
                Playing { key: *key, state, out: vec![0.0; samples], ended: None }
            })
            .collect();
        for first in (0..samples).step_by(SOURCE_SPAN) {
            let count = SOURCE_SPAN.min(samples - first);
            let span = SourceSpan { at: 0, first: first as i64, count, bend: 0.0 };
            built.run_source(span, keys.iter().map(|key| key.pitch));
            for key in &mut playing {
                key.play(built, first, count);
            }
        }
        playing.into_iter().map(|key| (key.out, key.ended)).collect()
    }

    /// The divider counts each key down from the top octave: middle A is the top octave's A, an exact 7040 Hz, halved
    /// four times, and middle C the top octave's C, a little over a cent flat of equal temperament, halved five times; a
    /// key above the top octave folds back into it.
    #[test]
    fn every_key_is_its_top_octave_key_halved() {
        let (middle_a, middle_c, above) = (MIDDLE_A, MIDDLE_C, 125);
        let a_hertz = DividedKey::of(middle_a).hertz(1.0);
        let a_tempered = 440.0;
        assert!((a_hertz - a_tempered).abs() < SAME, "{a_hertz}");
        let tempered = a_tempered * OCTAVE.powf((middle_c - middle_a) as f64 / SEMITONES_AN_OCTAVE);
        let cents = CENTS_AN_OCTAVE * (DividedKey::of(middle_c).hertz(1.0) / tempered).log2();
        let (least, most) = (-1.5, -1.0);
        assert!((least..most).contains(&cents), "{cents}");
        assert_eq!(DividedKey::of(above).halvings, 0);
    }

    /// Octaves are locked: at any time, the phase of a key an octave up is exactly twice the lower key's, both counted
    /// from the one divider, so that their edges fall together for ever.
    #[test]
    fn octaves_are_locked() {
        let built = stringy(&[]);
        let (low, high) = (DividedKey::of(A_BELOW), DividedKey::of(MIDDLE_A));
        let master = &built.masters[0];
        for place in 0..SECOND {
            let time = place as f64 / RATE;
            let drifted = built.drifted(master, time);
            let cycles = top_cycles(master, low.top, drifted, built.wobble(low.top, time));
            let phase = |key: DividedKey| (cycles * OCTAVE.powi(-key.halvings)).rem_euclid(1.0);
            let doubled = (OCTAVE * phase(low)).rem_euclid(1.0);
            assert!((doubled - phase(high)).abs() < SAME, "{place}");
        }
    }

    /// Detune's beat doubles with every octave: the second master a few cents away beats against the first at its
    /// share of the note's frequency, about half a beat a second at middle C at 3 cents.
    #[test]
    fn detunes_beat_doubles_every_octave() {
        let tenths = 30;
        let built = stringy(&[(super::super::constants::DETUNE, Data::whole(tenths))]);
        let beats = |pitch: i64| {
            let divided = DividedKey::of(pitch);
            divided.hertz(built.masters[1].ratio) - divided.hertz(built.masters[0].ratio)
        };
        let (a3, a4, middle_c) = (A_BELOW, MIDDLE_A, MIDDLE_C);
        assert!((beats(a4) / beats(a3) - OCTAVE).abs() < SAME);
        let (least, most) = (0.4, 0.5);
        assert!((least..most).contains(&beats(middle_c)), "{}", beats(middle_c));
    }

    /// A key struck later plays the same wave as a key of the same note struck earlier and still held: both read the
    /// one source, so once both have opened they sound alike to within a hair.
    #[test]
    fn two_keys_of_one_note_play_one_wave() {
        let mut built = stringy(&[]);
        let keys = [Held::from(MIDDLE_C, 0), Held::from(MIDDLE_C, QUARTER_SECOND)];
        let heard = played(&mut built, &keys, SECOND);
        let (early, late) = (&heard[0].0, &heard[1].0);
        let compared = TENTH_SECOND;
        let tail = |samples: &[f64]| samples[samples.len() - compared..].to_vec();
        let apart = crate::dsp::testing::difference_decibels(&tail(early), &tail(late));
        let most = -40.0;
        assert!(apart < most, "{apart:.1} dB");
    }

    /// The staircase is clean: a held middle A strays little between the harmonics of its 16', an octave under it, which
    /// the violas and cellos sound, its edges band-limited.
    #[test]
    fn a_held_note_is_clean() {
        let mut built = stringy(&[
            (super::super::constants::DETUNE, Data::whole(0)),
            (super::super::constants::AGE, Data::whole(0)),
        ]);
        let heard = played(&mut built, &[Held::from(MIDDLE_A, 0)], 2 * SECOND);
        let samples: Vec<f32> = heard[0].0.iter().map(|sample| *sample as f32).collect();
        let sixteen_foot = 220;
        let stray = crate::dsp::spectrum::stray_decibels(&samples, SECOND, sixteen_foot);
        let most = -60.0;
        assert!(stray < most, "{stray:.1} dB");
    }

    /// A key let go falls silent for good within its Sustain, and says so.
    #[test]
    fn a_released_key_ends_within_its_sustain() {
        let mut built = stringy(&[]);
        let released = 0.1;
        let sustain_seconds = 0.8;
        let key = Held { released: Some(released), ..Held::from(MIDDLE_C, 0) };
        let heard = played(&mut built, &[key], 2 * SECOND);
        let ended = heard[0].1.expect("the key ends") as f64 / RATE;
        let slack = 1.1;
        assert!(ended > released && ended < released + sustain_seconds * slack, "{ended}");
    }
}
