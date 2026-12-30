// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Stringy: the divide-down string ensemble.
//!
//! One master clock near 2 MHz is divided by twelve fixed whole numbers into the top octave, C sharp to C, and each of
//! those is halved again and again by flip-flops for the octaves below, so that every key has a tone waiting and every
//! C is the same wave counted down. A key's tone is a function of the master's count alone: the count of a pitch class
//! started where the instrument's seed set it and has run since the song began, so that every key, held at any time,
//! plays from the one shared source, and an export plays as the instrument does live. A second master away from the
//! first by Tune and Fine gives every key a second tone, beating at a rate that doubles with every octave.
//!
//! The dividers are worked out once a sample for the whole instrument, a span of samples at a time
//! (`oscillators/source.rs`), each pitch class's halvings that the keys held read, so that a key adds only its gate and
//! its sections; a bend moves the masters, and so every key, together.
//!
//! A flip-flop's square is band-limited at its edges by the four-sample polyBLEP (`dsp/blep.rs`). The near-saw is the
//! staircase of a note's square and its upper octaves at halving levels, `sq(f) + sq(2f)/2 + sq(4f)/4 + sq(8f)/8`,
//! sixteen steps a cycle, each octave above the top octave missing as it is on the instrument. Each of the six sections
//! mixes staircases and squares at 16', 8' and 4' of its own through a formant of its own, a peak and a high cut, which
//! Brightness opens. Each key gates its tone through a contour of its own, Crescendo rising and Sustain falling after
//! the key is let go; a key opens wherever its tone stands, with a soft click Age makes louder. Age also lets the
//! masters drift slowly and the dividers wobble.

use std::f64::consts::TAU;

use llamatron_core::editing::described::HasSettings;

use super::settings::{StringyOscillators, SECTIONS};
use super::{AGE, BRIGHTNESS, CRESCENDO, SUSTAIN, TUNE};
use crate::dsp::blep::pulse;
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::{signed_draw, Random, CENTS_AN_OCTAVE, MILLISECONDS_A_SECOND, OCTAVE};
use crate::synth::oscillators::source::{SourceClock, SourceSpan, SOURCE_SPAN};
use crate::synth::oscillators::{
    tuning, OscillatorSample, OscillatorState, SampledNote, MOST_STEP,
};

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
/// staircase's octaves, and each octave's level in a staircase, halving.
const SQUARES: usize = 6;
const STAIR_LEVELS: [f64; 4] = [1.0, 0.5, 0.25, 0.125];
/// A staircase's peak, `1 + 1/2 + 1/4 + 1/8`, which brings it to full scale.
const STAIR_PEAK: f64 = 1.875;
/// The footages a section draws on, each a place among the squares: 16', 8' and 4'.
const FOOTAGES: usize = 3;
/// How loud the sections sound together, against full scale.
const LEVEL: f64 = 0.32;
const CUT_Q: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// How far Brightness moves the formants' centers, from this share of themselves to its reciprocal.
const FORMANT_SWING: f64 = 0.8;
/// How quiet a contour falls before its key is silent for good.
const SILENT: f64 = 1e-4;
/// How many time constants each contour's time spans: Crescendo is the time to about 95%, Sustain the time to silence.
const RISE_SPANS: f64 = 3.0;
const FALL_SPANS: f64 = 9.21;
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

/// A section's formant: its peak's center in hertz, its Q and its gain, and its high cut's corner in hertz at no
/// Brightness and at full.
struct FormantShape {
    peak_hertz: f64,
    quality: f64,
    gain: f64,
    cut_hertz: (f64, f64),
}

/// How a section is voiced: its staircases and its squares at 16', 8' and 4', and its formant.
struct SectionVoicing {
    stairs: [f64; FOOTAGES],
    squares: [f64; FOOTAGES],
    formant: FormantShape,
}

/// Violin, Viola, Cello, Bass, Horn and Trumpet, each through its own formant, as each section of the instrument had its
/// own filter: the violins' 8' and 4' staircases with a bright peak near 3 kHz; the violas' 8' with a little 16',
/// peaking near 1.8 kHz; the cellos' 16' over 8', darker, near 550 Hz; the basses' 16' staircase and square, darker
/// still, its peak near 220 Hz and its top cut low, a tone of its own and not the cello an octave down; the horns'
/// hollow squares, mellow, near 480 Hz under a low cut; and the trumpets' staircases with a square through a narrow,
/// strong peak at 1.2 kHz, nasal and brassy.
const VOICINGS: [SectionVoicing; SECTION_COUNT] = [
    SectionVoicing {
        stairs: [0.0, 1.0, 0.6],
        squares: [0.0; FOOTAGES],
        formant: FormantShape {
            peak_hertz: 3_000.0,
            quality: 1.4,
            gain: 2.5,
            cut_hertz: (5_000.0, 15_000.0),
        },
    },
    SectionVoicing {
        stairs: [0.45, 1.0, 0.0],
        squares: [0.0; FOOTAGES],
        formant: FormantShape {
            peak_hertz: 1_800.0,
            quality: 0.9,
            gain: 2.0,
            cut_hertz: (2_800.0, 10_000.0),
        },
    },
    SectionVoicing {
        stairs: [1.0, 0.5, 0.0],
        squares: [0.0; FOOTAGES],
        formant: FormantShape {
            peak_hertz: 550.0,
            quality: 1.0,
            gain: 2.4,
            cut_hertz: (1_800.0, 6_000.0),
        },
    },
    SectionVoicing {
        stairs: [0.5, 0.0, 0.0],
        squares: [0.7, 0.0, 0.0],
        formant: FormantShape {
            peak_hertz: 220.0,
            quality: 0.9,
            gain: 2.0,
            cut_hertz: (900.0, 3_000.0),
        },
    },
    SectionVoicing {
        stairs: [0.0; FOOTAGES],
        squares: [0.0, 1.0, 0.3],
        formant: FormantShape {
            peak_hertz: 480.0,
            quality: 1.3,
            gain: 2.5,
            cut_hertz: (1_200.0, 4_000.0),
        },
    },
    SectionVoicing {
        stairs: [0.0, 1.0, 0.3],
        squares: [0.0, 0.6, 0.0],
        formant: FormantShape {
            peak_hertz: 1_200.0,
            quality: 4.0,
            gain: 5.0,
            cut_hertz: (2_800.0, 8_000.0),
        },
    },
];

/// How much of each footage's staircase and square a section takes, from its level among the sections together.
#[derive(Clone, Copy, Default)]
struct FootageMix {
    stairs: [f64; FOOTAGES],
    squares: [f64; FOOTAGES],
}

impl FootageMix {
    /// What the section takes of a sample's footages.
    #[inline]
    fn of(&self, stairs: &[f64; FOOTAGES], squares: &[f64; SQUARES]) -> f64 {
        (0..FOOTAGES)
            .map(|footage| {
                self.stairs[footage] * stairs[footage] + self.squares[footage] * squares[footage]
            })
            .sum()
    }
}

/// A section as the instrument plays it: its share of the sections together, what it takes of each footage, and its
/// formant.
#[derive(Clone, Copy)]
struct SectionSound {
    share: f64,
    mix: FootageMix,
    formant: Formant,
}

/// A section's formant as the instrument plays it: its peak, its gain there, and its high cut.
#[derive(Clone, Copy)]
struct Formant {
    peak: SvfCoefficients,
    gain: f64,
    cut: SvfCoefficients,
}

/// A section's formant filters in one voice.
#[derive(Clone, Copy, Default)]
struct FormantFilters {
    peak: Svf,
    cut: Svf,
}

impl FormantFilters {
    #[inline]
    fn process(&mut self, input: f64, formant: &Formant) -> f64 {
        let band = self.peak.process(input, &formant.peak).band * formant.peak.damping;
        self.cut.process(input + (formant.gain - 1.0) * band, &formant.cut).low
    }
}

/// What one key remembers: its contour, each section's formant filters and its click's noise.
#[derive(Clone, Copy, Default)]
pub(crate) struct StringyState {
    contour: f64,
    formants: [FormantFilters; SECTION_COUNT],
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
    sections: [SectionSound; SECTION_COUNT],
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
        let levels = SECTIONS.map(|section| settings.share_of(section));
        let together = levels.iter().sum::<f64>().max(1.0);
        let brightness = settings.share_of(&BRIGHTNESS);
        let sections = std::array::from_fn(|place| {
            let (voicing, share) = (&VOICINGS[place], levels[place] / together);
            let shape = &voicing.formant;
            let (dark, bright) = shape.cut_hertz;
            let center = shape.peak_hertz * FORMANT_SWING.powf(1.0 - 2.0 * brightness);
            SectionSound {
                share,
                mix: FootageMix {
                    stairs: voicing.stairs.map(|level| level * share / STAIR_PEAK),
                    squares: voicing.squares.map(|level| level * share),
                },
                formant: Formant {
                    peak: SvfCoefficients::new(integrator_gain(center, rate), 1.0 / shape.quality),
                    gain: shape.gain,
                    cut: SvfCoefficients::new(
                        integrator_gain(dark + (bright - dark) * brightness, rate),
                        1.0 / CUT_Q,
                    ),
                },
            }
        });
        let tune_cents = tuning::cents(settings, &TUNE, &tuning::FINE);
        let master_count = if tune_cents == 0.0 { 1 } else { MASTERS };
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
            masters: [master(1.0), master(OCTAVE.powf(tune_cents / CENTS_AN_OCTAVE))],
            master_count,
            sections,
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

    /// Go on from the dividers' clock of the Stringy an edit replaces.
    pub(crate) fn carry_source(&mut self, from: &Stringy) {
        self.dividers.clock.carry(&from.dividers.clock);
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
                let step = top_step * scale;
                // A tone that a high Tune puts over what the sample rate can play is silent.
                if step > MOST_STEP {
                    continue;
                }
                let phase = (cycles * scale).rem_euclid(1.0);
                self.dividers.squares[top][halving][now.place] +=
                    master.share * pulse(phase, step, FLIP_FLOP_DUTY);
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
            STAIR_LEVELS
                .iter()
                .enumerate()
                .map(|(step, level)| squares[footage + step] * level)
                .sum()
        });
        let click = if note.seconds < CLICK_LENGTH_SECONDS && self.age > 0.0 {
            let noise = signed_draw(&mut voice.noise, CLICK_SEED);
            self.age * CLICK_LEVEL * noise * (-note.seconds / CLICK_SECONDS).exp()
        } else {
            0.0
        };
        let mut sounded = 0.0;
        for (section, filters) in self.sections.iter().zip(&mut voice.formants) {
            if section.share == 0.0 {
                continue;
            }
            let input = section.mix.of(&stairs, &squares) + click * section.share;
            sounded += filters.process(input, &section.formant);
        }
        let released = note.released.is_some_and(|released| note.seconds >= released);
        voice.contour = self.next_contour(voice.contour, released);
        let is_over = released && voice.contour < SILENT;
        OscillatorSample::ending((sounded * voice.contour * LEVEL, is_over))
    }

    /// A key's level a sample on: toward full while it is down, and toward nothing once it is let go.
    #[inline]
    fn next_contour(&self, contour: f64, released: bool) -> f64 {
        let (target, share) =
            if released { (0.0, self.fall_share) } else { (1.0, self.rise_share) };
        contour + (target - contour) * share
    }

    /// A key's level at each sample of a note let go after some samples, until it is silent, up to a number of them.
    pub(super) fn contour_over(&self, key_down: usize, most: usize) -> Vec<f64> {
        let mut contour = 0.0;
        let level = |place: usize| {
            let released = place >= key_down;
            contour = self.next_contour(contour, released);
            (!released || contour >= SILENT).then_some(contour)
        };
        (0..most).map_while(level).collect()
    }

    /// A key's level at full at once, as its swell leaves it.
    pub(crate) fn end_swell(state: &mut OscillatorState) {
        state.stringy.contour = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::super::pictures::{KEY_DOWN_SECONDS, SWELL};
    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::{around, rms, span_of, QUARTER_SECOND, RATE, SECOND, TENTH_SECOND};
    use crate::dsp::SEMITONES_AN_OCTAVE;
    use crate::pictures::PictureInputs;
    use crate::synth::oscillators::OscillatorModulation;

    /// How near two worked-out values must be to count as one, the notes the tests play, and the ratio of an octave.
    const SAME: f64 = 1e-9;
    const MIDDLE_A: i64 = 69;
    const A_BELOW: i64 = 57;
    const MIDDLE_C: i64 = 60;

    /// Stringy with the given settings over its starting ones, seeded as an instrument.
    fn stringy(pairs: &[(&str, Data)]) -> Stringy {
        let spec = Data::map_of(pairs.to_vec());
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
                    ended: None,
                    rested: None,
                    moves: OscillatorModulation::default(),
                    rate: RATE,
                    at: place - first,
                    edit_left: crate::dsp::smoother::SETTLED,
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

    /// Tune's beat doubles with every octave: the second master a few cents away beats against the first at its share
    /// of the note's frequency, about half a beat a second at middle C at 3 cents.
    #[test]
    fn tunes_beat_doubles_every_octave() {
        let cents = 3;
        let built = stringy(&[(spec::TUNE, Data::whole(cents))]);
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
            (spec::TUNE, Data::whole(0)),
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

    /// A key's level rises while it is down and falls once it is let go as its picture draws it, read against the same
    /// key with no swell, and it ends where the picture does.
    #[test]
    fn a_key_swells_and_ends_as_it_is_drawn() {
        let (milliseconds, near, window) = ([(40, 200), (900, 1_500)], 0.02, 960);
        let reach = 2;
        for (crescendo, sustain) in milliseconds {
            let settings = [
                (CRESCENDO.name(), Data::whole(crescendo)),
                (SUSTAIN.name(), Data::whole(sustain)),
            ];
            let part = Data::map_of(settings.to_vec());
            let picture = SWELL.pictures(&PictureInputs::testing(&part)).remove(0).picture;
            let (drawn, seconds) = (&picture.curves[0].points, picture.across.high);
            let samples = (seconds * RATE) as usize + SECOND;
            let key = Held { released: Some(KEY_DOWN_SECONDS), ..Held::from(MIDDLE_C, 0) };
            let swelling = played(&mut stringy(&settings), &[key], samples).remove(0);
            let ended = swelling.1.expect("the key ends") as f64 / RATE;
            assert!((ended - seconds).abs() < near, "{ended:.3} s played, {seconds:.3} s drawn");
            let mut built = stringy(&settings);
            built.rise_share = 1.0;
            let whole = played(&mut built, &[Held::from(MIDDLE_C, 0)], samples).remove(0);
            for from in (0..(seconds * RATE) as usize - window).step_by(window) {
                let level = |out: &[f64]| {
                    let heard = out[from..from + window].iter().map(|sample| *sample as f32);
                    rms(&heard.collect::<Vec<f32>>())
                };
                let middle = (from + window / 2) as f64 / RATE;
                let after = drawn.iter().position(|(time, _)| *time >= middle).expect("a point");
                let nearby = around(drawn, after, reach).iter().map(|point| point.1);
                let nearby = span_of(nearby, near);
                let heard = level(&swelling.0) / level(&whole.0);
                assert!(
                    nearby.contains(&heard),
                    "{middle:.2} s: {heard:.3} played, {nearby:?} drawn"
                );
            }
        }
    }

    /// The shape of a section's spectrum alone at full, the rest at none: a second of the keys given held together,
    /// by third octaves.
    fn section_alone(section: usize, pitches: &[i64]) -> Vec<f64> {
        let pairs: Vec<(&str, Data)> = SECTIONS
            .iter()
            .enumerate()
            .map(|(place, setting)| {
                let full = 100;
                (setting.name(), Data::whole(if place == section { full } else { 0 }))
            })
            .collect();
        let keys: Vec<Held> = pitches.iter().map(|pitch| Held::from(*pitch, 0)).collect();
        let heard = played(&mut stringy(&pairs), &keys, 2 * SECOND);
        let together: Vec<f64> = (0..2 * SECOND)
            .map(|place| heard.iter().map(|(samples, _)| samples[place]).sum())
            .collect();
        crate::dsp::spectrum::band_decibels(&together, SECOND)
    }

    /// Every section sounds its own: alone, a held A3 and a C major chord from each differ from every other section's
    /// by more than 5 dB on average over the third octaves either sounds in (down to 40 dB under the whole), as each
    /// section's own footages and formant make them. Through two formant paths the sections shared, the horns and the
    /// trumpets were 2.3 dB apart on the chord, the violins and the trumpets 3.8 on A3.
    #[test]
    fn every_section_sounds_its_own() {
        let (major_third, fifth) = (4, 7);
        let least_apart = 5.0;
        let heard_from = -40.0;
        for pitches in [vec![A_BELOW], vec![MIDDLE_C, MIDDLE_C + major_third, MIDDLE_C + fifth]] {
            let shapes: Vec<Vec<f64>> =
                (0..SECTION_COUNT).map(|section| section_alone(section, &pitches)).collect();
            for (first, shape) in shapes.iter().enumerate() {
                for (second, other) in shapes.iter().enumerate().skip(first + 1) {
                    let heard: Vec<f64> = shape
                        .iter()
                        .zip(other)
                        .filter(|(one, two)| one.max(**two) > heard_from)
                        .map(|(one, two)| one.max(heard_from) - two.max(heard_from))
                        .collect();
                    let apart = (heard.iter().map(|gap| gap * gap).sum::<f64>()
                        / heard.len() as f64)
                        .sqrt();
                    let names = (SECTIONS[first].name(), SECTIONS[second].name());
                    assert!(apart > least_apart, "{names:?} on {pitches:?}: {apart:.1} dB");
                }
            }
        }
    }
}
