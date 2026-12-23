// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The bucket-brigade lines the chorus circuits are made of: one input stage and one delay memory that every line
//! reads, and each line's clock, which sets its delay by the time its stages take to pass a sample, with its chip's
//! gentle curve, its hiss and its dark output filter.
//!
//! A line's delay is not a read head moved by a sweep: it is the time the clock takes to count the line's stored
//! samples out after one enters, so that the pitch at any moment is the clock's rate now over its rate when the sample
//! entered, and every turn of a sweep is rounded over exactly the line's transit time. The chip's curve is Raffel and
//! Smith's, "Practical Modeling of Bucket-Brigade Device Circuits" (DAFx-10), its strength growing with the stages.

use crate::dsp::delay_line::DelayLine;
use crate::dsp::edited_filter::{EditedFilter, SampleFilter};
use crate::dsp::hiss::Hiss;
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::saturation::{AntialiasedCurve, SOFT_LIMIT};
use crate::dsp::weather::Weather;
use crate::dsp::{Biquad, Random};

/// The input amplifier's headroom, and the line's: what each limits softly at, well above a sound at full scale.
const HEADROOM: f64 = 2.0;
/// The chip whose curve Raffel and Smith fit, by its stages, and the fit's coefficients, `x - a x² - b x³` within ±1.
const FITTED_STAGES: f64 = 1024.0;
const CURVE_SQUARE: f64 = 1.0 / 8.0;
const CURVE_CUBE: f64 = 1.0 / 18.0;
/// The antiderivatives of a square and a cube divide by three and by four.
const MEAN_SQUARE_DIVISOR: f64 = 3.0;
const MEAN_CUBE_DIVISOR: f64 = 4.0;
/// A chip's stages pass one stored sample each two of them.
const STAGES_A_STORED_SAMPLE: f64 = 2.0;
/// Where the copy's slow offset is taken out, in hertz.
const DC_HERTZ: f64 = 10.0;
/// How far a line's clock strays from the circuit's for good, a share either way, and how far it wanders, its spread
/// as a share: both at the circuit's own age.
const CLOCK_SPREAD: f64 = 0.02;
const WANDER_SHARE: f64 = 0.003;
/// How far the chip's bias trimmer sits off its middle, at most, as a share of the curve's even part at the circuit's
/// own age.
const LEAN: f64 = 0.3;
const SEED: u64 = 9_173;

/// One low-pass section of a line's filters: its corner in hertz, and its Q, or none for a first-order section.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LowPassSection {
    pub(crate) hertz: f64,
    pub(crate) quality: Option<f64>,
}

/// A cascade of low-pass sections, every corner scaled by one factor: how a line's filters darken its copy.
#[derive(Clone)]
pub(crate) struct LowPassCascade {
    sections: Vec<Biquad>,
}

impl LowPassCascade {
    /// The sections given, every corner multiplied by a scale, at a sample rate.
    pub(crate) fn new(sections: &[LowPassSection], scale: f64, rate: f64) -> LowPassCascade {
        let built = |section: &LowPassSection| match section.quality {
            Some(quality) => Biquad::low_pass(section.hertz * scale, quality, rate),
            None => Biquad::first_order_low_pass(section.hertz * scale, rate),
        };
        LowPassCascade { sections: sections.iter().map(built).collect() }
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        self.sections.iter_mut().fold(input, |sample, section| section.process(sample))
    }

    /// Flush every state too small to hear.
    #[inline]
    pub(crate) fn flush(&mut self) {
        self.sections.iter_mut().for_each(Biquad::flush);
    }

    pub(crate) fn reset(&mut self) {
        self.sections.iter_mut().for_each(Biquad::reset);
    }
}

impl SampleFilter for LowPassCascade {
    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        LowPassCascade::process(self, input)
    }

    /// Go on from where another cascade of the same sections stands, at this one's own corners.
    fn carry(&mut self, from: &LowPassCascade) {
        for (section, old) in self.sections.iter_mut().zip(&from.sections) {
            section.carry(old);
        }
    }

    fn copy_from(&mut self, from: &LowPassCascade) {
        for (section, old) in self.sections.iter_mut().zip(&from.sections) {
            *section = *old;
        }
    }

    fn has_same_response(&self, other: &LowPassCascade) -> bool {
        let same = |(own, theirs): (&Biquad, &Biquad)| own.has_same_coefficients(theirs);
        self.sections.len() == other.sections.len()
            && self.sections.iter().zip(&other.sections).all(same)
    }

    fn reset(&mut self) {
        LowPassCascade::reset(self);
    }
}

/// The stage every line shares: the sides' mono sum limited softly as the input amplifier does, low-passed, and
/// written into one delay memory, which each line reads at its own delay.
pub(crate) struct LineInput {
    limit: AntialiasedCurve,
    filter: EditedFilter<LowPassCascade>,
    memory: DelayLine,
}

impl LineInput {
    /// An input stage through its filter, its memory as long as a number of samples.
    pub(crate) fn new(filter: EditedFilter<LowPassCascade>, longest: usize) -> LineInput {
        LineInput { limit: AntialiasedCurve::default(), filter, memory: DelayLine::new(longest) }
    }

    /// One sample of the mono sum in.
    #[inline]
    pub(crate) fn push(&mut self, mono: f64) {
        let limited = self.limit.process(&SOFT_LIMIT, mono / HEADROOM) * HEADROOM;
        self.memory.push(self.filter.process(limited));
    }

    /// What came in some samples ago, between samples by a cubic.
    #[inline]
    pub(crate) fn read(&self, delay: f64) -> f64 {
        self.memory.read(delay)
    }

    pub(crate) fn reset(&mut self) {
        self.memory.reset();
        self.filter.reset();
        self.limit = AntialiasedCurve::default();
    }

    /// Take another input stage's memory over whole and go on from its filter and curve.
    pub(crate) fn carry(&mut self, from: &mut LineInput) {
        std::mem::swap(&mut self.memory, &mut from.memory);
        self.filter.carry(&from.filter);
        self.limit = from.limit;
    }
}

/// A line's clock counted at control rate: the ticks of each control step a while back, from which the delay is the
/// time the line's stored samples took to pass.
struct LineClock {
    ticks: Vec<f64>,
    latest: usize,
    stored: f64,
    control_samples: f64,
}

impl LineClock {
    /// A clock that has run steadily at some ticks a sample, remembering enough control steps for a delay as long as a
    /// number of samples.
    fn new(stored: f64, ticks_a_sample: f64, longest: usize, control_samples: usize) -> LineClock {
        let steps = longest / control_samples + 1 + 1;
        let control_samples = control_samples as f64;
        LineClock {
            ticks: vec![ticks_a_sample * control_samples; steps],
            latest: 0,
            stored,
            control_samples,
        }
    }

    /// The next control step's ticks a sample, and the delay at its end, in samples: back from now, whole steps until
    /// the stored samples are counted, then the share of one.
    fn advance(&mut self, ticks_a_sample: f64) -> f64 {
        let steps = self.ticks.len();
        self.latest = (self.latest + 1) % steps;
        self.ticks[self.latest] = ticks_a_sample * self.control_samples;
        let mut left = self.stored;
        let mut delay = 0.0;
        for back in 0..steps {
            let ticks = self.ticks[(self.latest + steps - back) % steps];
            if ticks >= left {
                return delay + self.control_samples * left / ticks;
            }
            left -= ticks;
            delay += self.control_samples;
        }
        delay
    }

    fn carry(&mut self, from: &LineClock) {
        if self.ticks.len() == from.ticks.len() {
            self.ticks.copy_from_slice(&from.ticks);
            self.latest = from.latest;
        }
    }
}

/// How a line's clock strays from the circuit's: a share drawn once for the instrument, and the weather's slow, smooth
/// wander about it, read at the time since the line started, each in proportion to the device's age.
struct LineDrift {
    spread: f64,
    weather: Weather,
    seconds: f64,
    step_seconds: f64,
}

impl LineDrift {
    fn new(control_rate: f64) -> LineDrift {
        LineDrift {
            spread: 0.0,
            weather: Weather::new(SEED),
            seconds: 0.0,
            step_seconds: 1.0 / control_rate,
        }
    }

    /// The share the clock runs fast or slow by in the next control step, at an age (one the circuit's own).
    fn advance(&mut self, age: f64) -> f64 {
        self.seconds += self.step_seconds;
        age * (self.spread + WANDER_SHARE * self.weather.at(self.seconds))
    }
}

/// The chip's curve `x - a x² - b x³` averaged over the span from one input to the next, which is its antiderivative's
/// difference over the span worked out in closed form, so that it never divides by a span near nothing: the span's
/// mean, `(x0 + x1)/2`, less `a` times its mean square, `(x0² + x0 x1 + x1²)/3`, less `b` times its mean cube,
/// `(x0 + x1)(x0² + x1²)/4`. Inputs are held within ±1, where the fit holds.
#[inline]
fn chip_curve(last: f64, now: f64, square: f64, cube: f64) -> f64 {
    let (last, now) = (last.clamp(-1.0, 1.0), now.clamp(-1.0, 1.0));
    let sum = last + now;
    let squares = last * last + now * now;
    let mean = sum / 2.0;
    let mean_square = (squares + last * now) / MEAN_SQUARE_DIVISOR;
    let mean_cube = sum * squares / MEAN_CUBE_DIVISOR;
    mean - square * mean_square - cube * mean_cube
}

/// What a line is made of: its chip's stages, its output filter's sections and how loud it hisses, as a share of the
/// tape's loudest hiss.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineDesign {
    pub(crate) stages: f64,
    pub(crate) output: &'static [LowPassSection],
    pub(crate) hiss: f64,
}

impl LineDesign {
    /// How many samples the line holds at once: one each two stages.
    pub(crate) fn stored(&self) -> f64 {
        self.stages / STAGES_A_STORED_SAMPLE
    }
}

/// One bucket-brigade line: its clock and drift, the delay it reads at and how far that moves a sample, its chip's
/// curve and lean, its hiss, its dark output filter and what takes the lean's offset back out.
pub(crate) struct ClockedLine {
    clock: LineClock,
    drift: LineDrift,
    delay: f64,
    delay_step: f64,
    longest: f64,
    square: f64,
    cube: f64,
    last_in: f64,
    lean: f64,
    hiss: Hiss,
    output: EditedFilter<LowPassCascade>,
    offset: OnePoleHighpass,
}

/// When a line runs: the sample rate, the control rate its clock is counted at as a number of samples a step, and
/// the longest its delay may be, in samples, the shared memory's length.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineTiming {
    pub(crate) rate: f64,
    pub(crate) control_samples: usize,
    pub(crate) longest: usize,
}

impl ClockedLine {
    /// A line of a design, its clock having run steadily at some ticks a sample, its filter's corners scaled by a
    /// factor.
    pub(crate) fn new(
        design: &LineDesign,
        ticks_a_sample: f64,
        tone: f64,
        timing: LineTiming,
    ) -> ClockedLine {
        let LineTiming { rate, control_samples, longest } = timing;
        let mut clock = LineClock::new(design.stored(), ticks_a_sample, longest, control_samples);
        let delay = clock.advance(ticks_a_sample);
        ClockedLine {
            clock,
            drift: LineDrift::new(rate / control_samples as f64),
            delay,
            delay_step: 0.0,
            longest: longest as f64,
            square: CURVE_SQUARE * design.stages / FITTED_STAGES,
            cube: CURVE_CUBE * design.stages / FITTED_STAGES,
            last_in: 0.0,
            lean: 0.0,
            hiss: Hiss::new(design.hiss, rate),
            output: EditedFilter::new(LowPassCascade::new(design.output, tone, rate), rate),
            offset: OnePoleHighpass::new(DC_HERTZ, rate),
        }
    }

    /// Draw the line's own spread, wander, lean and hiss for an instrument and the line's place.
    pub(crate) fn seed(&mut self, number: u64) {
        let mut random = Random::new(SEED.wrapping_add(number));
        self.drift.spread = CLOCK_SPREAD * random.between(-1.0, 1.0);
        self.drift.weather = Weather::new(random.next_u64());
        self.lean = LEAN * random.between(-1.0, 1.0);
        self.hiss.seed(number);
    }

    /// Set the clock for the next control step at some ticks a sample, strayed by its drift at an age, and move the
    /// delay toward where the clock leaves it, in a straight line across the step's samples.
    pub(crate) fn clock_at(&mut self, ticks_a_sample: f64, age: f64) {
        let ticks = ticks_a_sample * (1.0 + self.drift.advance(age));
        let target = self.clock.advance(ticks).min(self.longest);
        self.delay_step = (target - self.delay) / self.clock.control_samples;
    }

    /// Move the delay the whole way to where the clock leaves it, and give it, in samples.
    pub(crate) fn step_delay(&mut self) -> f64 {
        self.delay += self.delay_step * self.clock.control_samples;
        self.delay
    }

    /// The delay the line reads at now, in samples.
    #[cfg(test)]
    pub(crate) fn delay(&self) -> f64 {
        self.delay
    }

    /// One sample of the line's copy: read from the shared memory, through the chip's curve, whose even part leans as
    /// its bias trimmer leaves it, more with age; its hiss added at a gain while the sound heard plays; then darkened
    /// by its output filter, and the even part's slow offset taken out.
    #[inline]
    pub(crate) fn process(&mut self, input: &LineInput, heard: f64, age: f64) -> f64 {
        self.delay += self.delay_step;
        let read = input.read(self.delay) / HEADROOM;
        let last = std::mem::replace(&mut self.last_in, read);
        let chip = chip_curve(last, read, self.square * (1.0 + self.lean * age), self.cube);
        let copy = self.output.process(chip * HEADROOM + self.hiss.process(heard) * age);
        self.output.filter_mut().flush();
        self.offset.process(copy)
    }

    pub(crate) fn reset(&mut self) {
        self.last_in = 0.0;
        self.hiss.reset();
        self.output.reset();
        self.offset.reset();
    }

    /// Go on from where another line stands: its clock's count, its delay, drift, curve, hiss and filters, at this
    /// line's own corners.
    pub(crate) fn carry(&mut self, from: &mut ClockedLine) {
        self.clock.carry(&from.clock);
        std::mem::swap(&mut self.drift, &mut from.drift);
        self.delay = from.delay;
        self.delay_step = from.delay_step;
        self.last_in = from.last_in;
        self.lean = from.lean;
        std::mem::swap(&mut self.hiss, &mut from.hiss);
        self.output.carry(&from.output);
        self.offset = from.offset;
    }
}
