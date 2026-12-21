// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Computer: a cascade/parallel formant synthesizer reading the frames of the line a note says
//! (`../llamatron_designs/notes/synthesis/SPEECH.md` sections 3, 5 and 6). The voice, a band-limited glottal pulse, saw or pulse,
//! and breath go through the nasal zero and pole and the cascade of formants; frication goes through the parallel
//! formants and the bypass, their signs alternating; every formant a zero-delay state-variable filter whose frequency
//! and damping move every sample.
//!
//! The structure, the cascade's order, the parallel branch's alternating signs and the noise's low-pass follow D. H.
//! Klatt, "Software for a cascade/parallel formant synthesizer", JASA 67(3), 1980, as eSpeak NG's `klatt.c` holds it
//! (GPL-3.0-or-later); the filters are the program's own state-variable filters.

use std::f64::consts::{PI, TAU};

use super::constants::sounds::KLATT_PEAK;
use super::constants::voices::VoiceRow;
use super::frames::{Frame, SaidFrames, FRAME_LENGTH};
use super::gauges::{MovedGauges, SpeechGauges, SpeechMoves};
use super::glottal::{GlottalSource, RD_STEPS};
use super::settings::{SpeechGlide, VoiceSource};
use super::sounds::{FormantTarget, FormantTargets, FORMANT_COUNT, OFF};
use super::SpokenLine;
use crate::dsp::saturation::soft_limit;
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::{
    decibel_gain, flushed, signed_draw, MILLISECONDS_A_SECOND, OCTAVE, SEMITONES_AN_OCTAVE,
};
use crate::synth::oscillators::tables::{band_of, TABLE_MASK, TABLE_SIZE};
use crate::synth::oscillators::{frequency_of, read, OscillatorSample, SampledNote};

/// The formants a voice moves: F1 to F3 from each sound, F4 and F5 fixed (Klatt's Table I), in hertz (frequency,
/// bandwidth), F6, where the sound's hiss peaks, and the voice's top; the cascade sounds the top and as many of F1 to
/// F5 as Formants says, the parallel branch F2 to F6. F6 lands on each frame's at once, never gliding: it carries only
/// the noise, which each frame sets, and a glide would start an s's hiss at the vowel's resting peak.
const NOISE_PEAK: usize = 5;
const FIXED_UPPER: [(f64, f64); NOISE_PEAK - FORMANT_COUNT] = [(3300.0, 250.0), (3750.0, 200.0)];
/// The voice's top: three fixed resonances above F5 in the cascade, as eSpeak NG's Klatt renderer gives its voice
/// (`KlattInit` in `klatt.c`, GPL-3.0-or-later: F6 to F8 at 6500, 7000 and 8000 Hz, each 500 Hz wide), so that a
/// vowel keeps energy from 4 to 9 kHz, where Klatt's five stopped at his 10 kHz rate (SPEECH.md 6.6).
const TOP: [(f64, f64); 3] = [(6500.0, 500.0), (7000.0, 500.0), (8000.0, 500.0)];
const TOP_FROM: usize = NOISE_PEAK + 1;
const FORMANTS: usize = TOP_FROM + TOP.len();
const PARALLEL: usize = NOISE_PEAK;
/// The highest a formant stands, as a share of the sample rate, wherever Size moves it: under half, where the
/// filters' tuning holds.
const HIGHEST_FORMANT_SHARE: f64 = 0.45;
/// F1 to F3 of the uniform tube, the relaxed tract (SPEECH.md 3.2's AX), where no sound sets them, and the narrowest
/// bandwidth a formant is given, in hertz.
const RESTING_FORMANTS: [(f64, f64); FORMANT_COUNT] =
    [(500.0, 80.0), (1500.0, 90.0), (2500.0, 150.0)];
const LEAST_BANDWIDTH: f64 = 20.0;
/// The nasal pole and zero away from a nasal, where they cancel, and their bandwidths, in hertz (Klatt's Table I).
const NASAL_AT_REST: f64 = 250.0;
const NASAL_BANDWIDTH: f64 = 100.0;
/// The glottal zero every voice source passes, its frequency and bandwidth in hertz (Klatt's Table I, RGZ), which
/// lifts the voice gently above 1.5 kHz.
const GLOTTAL_ZERO: (f64, f64) = (1500.0, 6000.0);
/// Where the frication's second difference, its radiation at the lips, neither lifts nor lowers it, in hertz: near
/// the hiss's own peak, so that a fricative keeps its loudness while what lies under its hiss falls away.
const RADIATION_UNITY: f64 = 5_000.0;
/// The amplitudes a voice follows: voicing, aspiration, frication, then the parallel branch's A2 to A6 and its bypass.
const VOICING: usize = 0;
const ASPIRATION: usize = 1;
const FRICATION: usize = 2;
const SOURCE_AMPLITUDES: usize = 3;
const BANDS: usize = 6;
const AMPLITUDES: usize = SOURCE_AMPLITUDES + BANDS;
const BYPASS: usize = AMPLITUDES - 1;
/// Klatt's level of a full source, in dB, which an amplitude of 1 stands at.
const FULL_LEVEL: f64 = 60.0;
/// How often the targets are worked out, in samples, the filters moving smoothly between.
const CONTROL_SAMPLES: usize = 16;
/// How fast the formants follow their targets: a transition of 40 ms over four time constants (SPEECH.md 3.5); and the
/// amplitudes, fast enough to keep a plosive's burst, slow enough never to click.
const FORMANT_SECONDS: f64 = 0.01;
const AMPLITUDE_SECONDS: f64 = 0.002;
/// The noise's one-pole, how much of its last value each new random value adds to (eSpeak NG, SPEECH.md 5.4), and the
/// scale that brings its power back to the random values'.
const NOISE_HOLD: f64 = 0.75;
const NOISE_SCALE: f64 = 0.661_437_827_766_147_8;
/// The restart a voice's noise draws from where its state is empty.
const NOISE_RESTART: u64 = 0x9E37_79B9_7F4A_7C15;
/// Breath's level under the voice at 100%, as a share of the voicing, shaped by the glottal flow.
const BREATH_LEVEL: f64 = 0.5;
/// The Pulse's narrowest duty, at Width 0%; at 100% it is a square.
const NARROWEST_DUTY: f64 = 0.05;
const SQUARE_DUTY: f64 = 0.5;
/// The pitch, in hertz, at which the voice source sounds at its tables' level (A2, 110 Hz). A wave of one height puts
/// power into a resonance growing as its pitch (each harmonic as tall as the pitch, as many in a band as one over it),
/// so the source's height falls as the square root of its pitch, and a line is about as loud sung high as low.
const EVEN_PITCH: f64 = 110.0;
/// The voice's level into the soft guard, which brings the Computer at its defaults to the piano's loudness under the
/// entry's gain, as the loudness match measures it (SYNTHS.md).
const LEVEL: f64 = 0.1134;
/// The Saw's height against the Glottal pulse's, which brings the Computer at its defaults, the Saw (3516 A), within
/// 1 LU of the piano in the loudness match and of Toy over "la la la" from A3 to C5, which differ by about 2 LU in
/// how loud they hear the Saw: at 0.684 it stood 2.2 LU under Toy, at 0.881 1.35 LU over the piano.
const SAW_LEVEL: f64 = 0.813;
/// The level under which a line said whole has died away.
const QUIET: f64 = 1e-6;

/// What the Computer is built from: each line's frames, its source, how many cascade formants sound, the gauges the
/// Mod Matrix moves, and Glide.
pub(crate) struct ComputerBuild {
    pub(crate) lines: Vec<SaidFrames>,
    pub(super) voice: &'static VoiceRow,
    pub(crate) source: VoiceSource,
    pub(crate) formants: usize,
    pub(crate) gauges: SpeechGauges,
    pub(crate) glide: SpeechGlide,
}

/// The Computer as compiled: what it is built from, its voice sources' tables, and the host's rate.
pub struct Computer {
    built: ComputerBuild,
    sources: GlottalSource,
    rate: f64,
}

/// A value moving to a target by two one-poles in series, critically damped, with no corner and no overshoot.
#[derive(Clone, Copy, Debug, Default)]
struct Follower {
    first: f64,
    second: f64,
}

impl Follower {
    fn follow(&mut self, target: f64, share: f64) -> f64 {
        self.first += share * (target - self.first);
        self.second += share * (self.first - self.second);
        self.second
    }

    fn land(&mut self, value: f64) -> f64 {
        *self = Follower { first: value, second: value };
        value
    }
}

/// A value moving in even steps through a control period, toward where the followers put it next.
#[derive(Clone, Copy, Debug, Default)]
struct Ramp {
    value: f64,
    step: f64,
}

impl Ramp {
    fn toward(&mut self, target: f64) {
        self.step = (target - self.value) / CONTROL_SAMPLES as f64;
    }

    #[inline]
    fn next(&mut self) -> f64 {
        self.value += self.step;
        self.value
    }
}

/// One formant as a voice moves it: its frequency and bandwidth followed in their logarithms, so that a glide is even
/// to the ear, and its filter's gain and damping ramping between control periods.
#[derive(Clone, Copy, Debug, Default)]
struct MovingFormant {
    frequency: Follower,
    bandwidth: Follower,
    gain: Ramp,
    damping: Ramp,
}

/// A two-pole resonator in Klatt's direct form, or its inverse, for the nasal pole and zero, which cancel at rest.
#[derive(Clone, Copy, Debug, Default)]
struct Resonator {
    frequency: Follower,
    a: f64,
    b: f64,
    c: f64,
    first: f64,
    second: f64,
}

impl Resonator {
    /// Klatt's coefficients for a frequency and bandwidth (his equations 1 and 2).
    fn tune(&mut self, (frequency, bandwidth): (f64, f64), rate: f64) {
        let radius = (-PI * bandwidth / rate).exp();
        self.c = -radius * radius;
        self.b = 2.0 * radius * (TAU * frequency / rate).cos();
        self.a = 1.0 - self.b - self.c;
    }

    #[inline]
    fn pole(&mut self, input: f64) -> f64 {
        let out = flushed(self.a * input + self.b * self.first + self.c * self.second);
        self.second = self.first;
        self.first = out;
        out
    }

    #[inline]
    fn zero(&mut self, input: f64) -> f64 {
        let out = (input - self.b * self.first - self.c * self.second) / self.a;
        self.second = self.first;
        self.first = input;
        out
    }
}

/// A first difference, lifting a sound 6 dB an octave, times a gain.
#[derive(Clone, Copy, Debug, Default)]
struct Difference {
    before: f64,
}

impl Difference {
    #[inline]
    fn next(&mut self, input: f64, gain: f64) -> f64 {
        let out = (input - self.before) * gain;
        self.before = input;
        out
    }
}

/// The gain that brings a first difference to unity at a frequency.
fn unity_gain_at(hertz: f64, rate: f64) -> f64 {
    1.0 / (2.0 * (PI * hertz / rate).sin())
}

/// What a voice of the Computer holds from sample to sample.
#[derive(Clone, Copy, Default)]
pub(crate) struct ComputerState {
    line: Option<usize>,
    /// How far into its line the voice reads, in frames, and how much faster than built, to fit a line too long for
    /// its pass; 1 for one that fits.
    position: f64,
    squeeze: f64,
    until_control: usize,
    /// The voice source's place in its period, from 0 to 1.
    phase: f64,
    noise: u64,
    held_noise: f64,
    /// The frication's two differences, into the parallel branch and out at the lips.
    frication_into: Difference,
    frication_out: Difference,
    formants: [MovingFormant; FORMANTS],
    glottal_zero: Resonator,
    nasal_pole: Resonator,
    nasal_zero: Resonator,
    amplitudes: [(Follower, Ramp); AMPLITUDES],
    cascade: [Svf; NOISE_PEAK],
    top: [Svf; TOP.len()],
    parallel: [Svf; PARALLEL],
    moves: SpeechMoves,
    is_started: bool,
}

/// One sample of the voice source, and the glottal flow there, from 0 closed to 1 most open.
#[derive(Clone, Copy, Debug)]
struct Voiced {
    pulse: f64,
    flow: f64,
}

/// Where a frame puts the voice: its formants (frequency, bandwidth), the nasal's pole and zero, and its amplitudes.
struct Targets {
    formants: [(f64, f64); FORMANTS],
    nasal: (f64, f64),
    amplitudes: [f64; AMPLITUDES],
}

/// A level in dB as an amplitude, 1 at Klatt's full level, none at 0 dB or below.
fn amplitude(decibels: f32) -> f64 {
    if decibels <= OFF {
        return 0.0;
    }
    decibel_gain(f64::from(decibels) - FULL_LEVEL)
}

/// A follower's share of the way each control period, for its time constant.
fn follower_share(seconds: f64, rate: f64) -> f64 {
    1.0 - (-(CONTROL_SAMPLES as f64) / (seconds * rate)).exp()
}

impl Computer {
    pub(crate) fn new(built: ComputerBuild, rate: f64) -> Computer {
        Computer { built, sources: GlottalSource::new(rate), rate }
    }

    /// Start a voice saying a line from its first frame, read faster where it is longer than the seconds it must fit;
    /// none where there is no line or the line is empty. A voice saying a line before goes on from where its formants,
    /// filters, noise and moves stand, so that a line starts without a click; a voice's first line starts its
    /// formants on the line's first sound.
    pub(crate) fn begin(&self, state: &mut ComputerState, spoken: Option<SpokenLine>) {
        let said = spoken.and_then(|spoken| {
            let at = usize::from(spoken.line);
            let line = self.built.lines.get(at).filter(|line| !line.frames.is_empty())?;
            Some((at, line, spoken.seconds))
        });
        state.line = said.map(|(at, ..)| at);
        state.squeeze = match said {
            Some((_, line, seconds)) if seconds > 0.0 => {
                let natural =
                    line.frames.len() as f64 * f64::from(FRAME_LENGTH) / MILLISECONDS_A_SECOND;
                (natural / seconds).max(1.0)
            }
            _ => 1.0,
        };
        state.position = 0.0;
        state.until_control = 0;
        if !state.is_started {
            state.moves = SpeechMoves::at_rest(self.rate);
            state.glottal_zero.tune(GLOTTAL_ZERO, self.rate);
            if let Some((_, line, _)) = said {
                let targets =
                    self.targets(line.frames.first(), self.built.gauges.size.value(), 1.0);
                self.land_formants(state, &targets);
            }
        }
        state.is_started = true;
    }

    /// Seed a voice's noise and its source's phase from the voice's own random number.
    pub(crate) fn free_run(state: &mut ComputerState, random: f64) {
        let share = random.abs().fract();
        state.noise = ((share * f64::from(u32::MAX)) as u64) | 1;
        state.phase = share;
    }

    #[inline]
    pub(crate) fn sample(&self, state: &mut ComputerState, note: SampledNote) -> OscillatorSample {
        let Some(line) = state.line.and_then(|line| self.built.lines.get(line)) else {
            return OscillatorSample::ending((0.0, true));
        };
        let moved = self.built.gauges.moved(&mut state.moves, &note);
        let place = state.position.floor() as usize;
        let frame = line.frames.get(place);
        if state.until_control == 0 {
            let targets = self.targets(frame, moved.size, moved.consonant_gain);
            self.control(state, &targets);
            state.until_control = CONTROL_SAMPLES;
        }
        state.until_control -= 1;
        let spoken = spoken_pitch(line, state.position);
        let voiced = self.voice_source(state, frequency_of(moved.pitch + spoken), &moved);
        let out = self.tract(state, voiced, &moved);
        let speed =
            if frame.is_some_and(|frame| frame.is_noisy) { moved.consonant_speed } else { 1.0 };
        let frames_a_second = MILLISECONDS_A_SECOND / f64::from(FRAME_LENGTH);
        state.position += frames_a_second * moved.pace_ratio * state.squeeze * speed / note.rate;
        let is_quiet = state.amplitudes.iter().all(|(_, ramp)| ramp.value.abs() < QUIET);
        OscillatorSample::ending((out, frame.is_none() && is_quiet && out.abs() < QUIET))
    }

    /// Where a frame puts the voice at a Size, in half steps, its noisy consonant's noise made louder or softer by a
    /// gain; past the line's end, silence. A formant a frame leaves unset, as a pause does, rests at the uniform tube's.
    fn targets(&self, frame: Option<&Frame>, size: f64, consonant_gain: f64) -> Targets {
        let scale = OCTAVE.powf(size / SEMITONES_AN_OCTAVE);
        let own: Option<FormantTargets> = frame.map(|frame| frame.formants);
        let noise_peak = frame.map_or(KLATT_PEAK, |frame| frame.noise.peak);
        let hertz =
            |formant: FormantTarget| (f64::from(formant.frequency), f64::from(formant.bandwidth));
        let mut formants = [(0.0, 0.0); FORMANTS];
        for (place, target) in formants.iter_mut().enumerate() {
            let set = own.and_then(|own| own.get(place).copied());
            let (frequency, bandwidth) = match set.filter(|formant| formant.frequency > OFF) {
                Some(formant) => hertz(formant),
                None if place < FORMANT_COUNT => RESTING_FORMANTS[place],
                None if place < NOISE_PEAK => FIXED_UPPER[place - FORMANT_COUNT],
                None if place == NOISE_PEAK => hertz(noise_peak),
                None => TOP[place - TOP_FROM],
            };
            let (frequency, bandwidth) = match self.built.voice.frequencies.get(place) {
                Some(share) => (frequency * share, bandwidth * self.built.voice.widths[place]),
                None => (frequency, bandwidth),
            };
            let highest = self.rate * HIGHEST_FORMANT_SHARE;
            *target = ((frequency * scale).min(highest), bandwidth.max(LEAST_BANDWIDTH) * scale);
        }
        let mut amplitudes = [0.0; AMPLITUDES];
        let mut nasal = (NASAL_AT_REST, NASAL_AT_REST);
        if let Some(frame) = frame {
            let noise_gain = if frame.is_noisy { consonant_gain } else { 1.0 };
            amplitudes[VOICING] = amplitude(frame.source.voicing);
            amplitudes[ASPIRATION] = amplitude(frame.source.aspiration) * noise_gain;
            amplitudes[FRICATION] = amplitude(frame.source.frication) * noise_gain;
            for (band, level) in amplitudes[SOURCE_AMPLITUDES..].iter_mut().zip(frame.noise.bands) {
                *band = amplitude(level);
            }
            nasal = frame.nasal.map_or(nasal, |own| (f64::from(own.pole), f64::from(own.zero)));
        }
        Targets { formants, nasal, amplitudes }
    }

    /// The formants and the nasal landing on their targets at once, as a voice's first line starts.
    fn land_formants(&self, state: &mut ComputerState, targets: &Targets) {
        for (formant, (frequency, bandwidth)) in state.formants.iter_mut().zip(targets.formants) {
            formant.frequency.land(frequency.ln());
            formant.bandwidth.land(bandwidth.ln());
        }
        state.nasal_pole.frequency.land(targets.nasal.0);
        state.nasal_zero.frequency.land(targets.nasal.1);
    }

    /// One control period: each formant follows its target, or lands on it with Glide off, and its filter ramps to
    /// where it then stands; the nasal's pole and zero follow theirs; the amplitudes follow theirs.
    fn control(&self, state: &mut ComputerState, targets: &Targets) {
        let formant_share = follower_share(FORMANT_SECONDS, self.rate);
        let amplitude_share = follower_share(AMPLITUDE_SECONDS, self.rate);
        let is_gliding = self.built.glide == SpeechGlide::Moves;
        for (place, (formant, (frequency, bandwidth))) in
            state.formants.iter_mut().zip(targets.formants).enumerate()
        {
            let (frequency, bandwidth) = if is_gliding && place != NOISE_PEAK {
                (
                    formant.frequency.follow(frequency.ln(), formant_share).exp(),
                    formant.bandwidth.follow(bandwidth.ln(), formant_share).exp(),
                )
            } else {
                (
                    formant.frequency.land(frequency.ln()).exp(),
                    formant.bandwidth.land(bandwidth.ln()).exp(),
                )
            };
            formant.gain.toward(integrator_gain(frequency, self.rate));
            formant.damping.toward(bandwidth / frequency);
        }
        let pole = state.nasal_pole.frequency.follow(targets.nasal.0, formant_share);
        let zero = state.nasal_zero.frequency.follow(targets.nasal.1, formant_share);
        state.nasal_pole.tune((pole, NASAL_BANDWIDTH), self.rate);
        state.nasal_zero.tune((zero, NASAL_BANDWIDTH), self.rate);
        for ((follower, ramp), target) in state.amplitudes.iter_mut().zip(targets.amplitudes) {
            ramp.toward(follower.follow(target, amplitude_share));
        }
    }

    /// The voice source's sample at a frequency, and the glottal flow there, from 0 closed to 1 most open: the LF pulse
    /// between the two nearest steps of Rd that Width stands between, a saw, or a pulse whose duty Width sets, each read
    /// from its table for the frequency's octave.
    fn voice_source(
        &self,
        state: &mut ComputerState,
        frequency: f64,
        moved: &MovedGauges,
    ) -> Voiced {
        state.phase += frequency / self.rate;
        if state.phase >= 1.0 {
            state.phase -= 1.0;
        }
        let band = band_of(frequency);
        let at = state.phase * TABLE_SIZE as f64;
        let rd_place = moved.width.clamp(0.0, 1.0) * (RD_STEPS - 1) as f64;
        let (lower, share) = (rd_place.floor() as usize, rd_place.fract());
        let upper = (lower + 1).min(RD_STEPS - 1);
        let flow =
            f64::from(self.sources.flows[rd_place.round() as usize][at as usize & TABLE_MASK]);
        let pulse = match self.built.source {
            VoiceSource::Glottal => {
                let below = read(&self.sources.pulses[lower][band], at);
                below + (read(&self.sources.pulses[upper][band], at) - below) * share
            }
            VoiceSource::Saw => read(&self.sources.saw[band], at) * SAW_LEVEL,
            VoiceSource::Pulse => {
                let duty =
                    NARROWEST_DUTY + moved.width.clamp(0.0, 1.0) * (SQUARE_DUTY - NARROWEST_DUTY);
                let shifted = at + duty * TABLE_SIZE as f64;
                (read(&self.sources.saw[band], at) - read(&self.sources.saw[band], shifted)) / 2.0
            }
        };
        Voiced { pulse: pulse * (EVEN_PITCH / frequency).sqrt(), flow }
    }

    /// One sample through the tract: the voice and breath, shaped by the glottal flow, with aspiration, through the
    /// nasal zero and pole and the cascade, F1 at its end; frication, first differenced, through the parallel formants
    /// with their signs alternating and the bypass; the sum through a soft guard, since narrow resonances on a pulse can
    /// peak high.
    fn tract(&self, state: &mut ComputerState, voiced: Voiced, moved: &MovedGauges) -> f64 {
        let Voiced { pulse, flow } = voiced;
        let mut levels = [0.0; AMPLITUDES];
        for (level, (_, ramp)) in levels.iter_mut().zip(state.amplitudes.iter_mut()) {
            *level = ramp.next();
        }
        let mut coefficients = [SvfCoefficients::default(); FORMANTS];
        for (coefficient, formant) in coefficients.iter_mut().zip(state.formants.iter_mut()) {
            *coefficient = SvfCoefficients::new(formant.gain.next(), formant.damping.next());
        }
        let random = signed_draw(&mut state.noise, NOISE_RESTART);
        state.held_noise = random + NOISE_HOLD * state.held_noise;
        let noise = state.held_noise * NOISE_SCALE;
        let breath = moved.breath * BREATH_LEVEL * levels[VOICING] * flow;
        let voice = state.glottal_zero.zero(pulse);
        let glottis = levels[VOICING] * voice + (levels[ASPIRATION] + breath) * noise;
        let mut cascade = state.nasal_pole.pole(state.nasal_zero.zero(glottis));
        for (filter, coefficient) in state.top.iter_mut().zip(&coefficients[TOP_FROM..]).rev() {
            cascade = filter.process(cascade, coefficient).low;
        }
        let sounding = self.built.formants.min(NOISE_PEAK);
        for place in (0..sounding).rev() {
            cascade = state.cascade[place].process(cascade, &coefficients[place]).low;
        }
        let radiation = unity_gain_at(RADIATION_UNITY, self.rate);
        let into = state.frication_into.next(levels[FRICATION] * noise, 1.0);
        let differenced = state.frication_out.next(into, radiation);
        let mut parallel = levels[BYPASS] * differenced;
        let mut sign = 1.0;
        for (place, filter) in state.parallel.iter_mut().enumerate() {
            let band = levels[SOURCE_AMPLITUDES + place];
            parallel += sign * band * filter.process(differenced, &coefficients[place + 1]).low;
            sign = -sign;
        }
        soft_limit((cascade + parallel) * LEVEL)
    }
}

/// The line's spoken pitch at a reading position, in half steps from the note, moving straight between frames.
fn spoken_pitch(line: &SaidFrames, position: f64) -> f64 {
    let place = position.floor() as usize;
    let here = line.pitches.get(place).copied().unwrap_or_default();
    let next = line.pitches.get(place + 1).copied().unwrap_or(here);
    here + (next - here) * position.fract()
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::{RATE, SECOND};
    use crate::synth::oscillators::{compiled, OscillatorState};
    use crate::synth::testing::part_of;

    const MIDDLE_C: f64 = 60.0;
    /// A pass longer than any line the tests say, in seconds.
    const ROOMY_PASS: f64 = 10.0;
    const FIRST_LINE: Option<SpokenLine> = Some(SpokenLine { line: 0, seconds: ROOMY_PASS });

    /// A second of the Computer saying a line among some lines.
    fn said(lines: &[&str], line: Option<SpokenLine>) -> Vec<f64> {
        let mut spec = part_of(spec::SPEECH, &[(spec::MODE, Data::text(spec::COMPUTER))]);
        spec.set(spec::WORDS, Data::List(lines.iter().map(|line| Data::text(line)).collect()));
        let part = compiled(&spec, RATE);
        let mut state = OscillatorState::default();
        part.begin(&mut state, MIDDLE_C, line);
        let (random, began) = (0.5, 0.0);
        part.free_run(&mut state, random, began);
        (0..SECOND)
            .map(|place| {
                let note =
                    SampledNote { seconds: place as f64 / RATE, ..SampledNote::unmoved(MIDDLE_C) };
                part.sample(&mut state, note).left
            })
            .collect()
    }

    fn loudness(samples: &[f64]) -> f64 {
        (samples.iter().map(|value| value * value).sum::<f64>() / samples.len() as f64).sqrt()
    }

    #[test]
    fn a_note_says_its_line() {
        let (heard, hello) = (0.01, "hello");
        let samples = said(&[hello], FIRST_LINE);
        assert!(samples.iter().all(|value| value.is_finite()));
        assert!(loudness(&samples) > heard, "{}", loudness(&samples));
    }

    #[test]
    fn a_note_with_no_line_or_an_empty_one_or_past_the_list_sounds_nothing() {
        let hello = "hello";
        let past_the_list = Some(SpokenLine { line: 1, seconds: ROOMY_PASS });
        for (lines, line) in
            [(&[hello][..], None), (&[""][..], FIRST_LINE), (&[hello][..], past_the_list)]
        {
            assert_eq!(loudness(&said(lines, line)), 0.0, "{lines:?} {line:?}");
        }
    }
}
