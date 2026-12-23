// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the Chorus: the circuit Circuit chooses, which makes the copies from one input stage and one short delay
//! memory, then Width's network on the copies, and the dry sound where the circuit mixes one in.

use llamatron_core::editing::described::HasSettings;

use super::ensemble::Ensemble;
use super::settings::{ChorusCircuit, ChorusEffect};
use super::two_lines::{self, TwoLines};
use super::CIRCUIT;
use crate::dsp::clocked_line::{LowPassCascade, LowPassSection};
use crate::dsp::edited_filter::SampleFilter;
use crate::dsp::hiss::TAIL_SECONDS;
use crate::dsp::resample::StereoPair;
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::dsp::BUTTERWORTH_FOUR_Q;

/// The memory's length, longer than any line's delay, in seconds.
pub(super) const LONGEST_SECONDS: f64 = 0.016;
/// How often the lines' delays are worked out, in samples, each moving in a straight line between.
pub(super) const CONTROL_SAMPLES: usize = 16;
/// How long Depth and Age take to glide to where they are set, in seconds, so that a change while sounding never jumps
/// the lines' delays.
pub(super) const SETTING_GLIDE_SECONDS: f64 = 0.2;
/// Where Width's widest setting takes the copies' middle out above, in hertz, leaving their bass in the mono sum.
const WIDE_ABOVE_HERTZ: f64 = 480.0;
const WIDE_BASS: [LowPassSection; 2] = [
    LowPassSection { hertz: WIDE_ABOVE_HERTZ, quality: Some(BUTTERWORTH_FOUR_Q[0]) },
    LowPassSection { hertz: WIDE_ABOVE_HERTZ, quality: Some(BUTTERWORTH_FOUR_Q[1]) },
];

/// The circuit's lines, each circuit its own.
enum ChorusLines {
    Ensemble(Ensemble),
    Slow(TwoLines),
}

/// Width's network on the copies: from both sides alike, through the circuit's own, to copies whose middle leaves the
/// mono sum above a corner, a four-pole Butterworth low-pass keeping their bass.
struct ChorusWidth {
    width: Smoother,
    bass: LowPassCascade,
}

impl ChorusWidth {
    /// The copies through the network: below the middle of Width their difference shrinks to nothing, above it their
    /// middle's treble is taken out of both sides.
    #[inline]
    fn process(&mut self, copies: StereoPair) -> StereoPair {
        self.width.advance();
        let width = self.width.value() * 2.0 - 1.0;
        let (narrowing, widening) = ((-width).max(0.0), width.max(0.0));
        let side = (copies.left - copies.right) / 2.0 * narrowing;
        let (left, right) = (copies.left - side, copies.right + side);
        // The low-pass runs only while it is heard; it starts again from where it stopped, its first samples weighed
        // by a Width that glides up from nothing, so they are never heard as a step.
        if widening == 0.0 {
            return StereoPair { left, right };
        }
        let middle = (left + right) / 2.0;
        let treble = (middle - self.bass.process(middle)) * widening;
        self.bass.flush();
        StereoPair { left: left - treble, right: right - treble }
    }
}

pub(crate) struct Chorus {
    lines: ChorusLines,
    width: ChorusWidth,
    tail: usize,
}

impl Chorus {
    /// A chorus from its object, at a sample rate.
    pub(crate) fn compiled(effect: &ChorusEffect, rate: f64) -> Chorus {
        let lines = match effect.get(&CIRCUIT) {
            ChorusCircuit::Ensemble1 => ChorusLines::Ensemble(Ensemble::new(effect, rate)),
            ChorusCircuit::Slow => ChorusLines::Slow(TwoLines::new(effect, rate)),
        };
        let width = ChorusWidth {
            width: Smoother::at(effect.width_share(), GLIDE_SECONDS, rate),
            bass: LowPassCascade::new(&WIDE_BASS, 1.0, rate),
        };
        Chorus { lines, width, tail: (TAIL_SECONDS * rate) as usize }
    }

    /// Move the circuit's lines on by a control step, and give the delay that each then reads at, in samples.
    pub(super) fn step_delays(&mut self) -> Vec<f64> {
        match &mut self.lines {
            ChorusLines::Ensemble(ensemble) => ensemble.step_delays().to_vec(),
            ChorusLines::Slow(lines) => lines.step_delays().to_vec(),
        }
    }

    /// Draw what strays and hisses in each line for an instrument, so that two instruments' choruses differ.
    pub(crate) fn seed(&mut self, number: u64) {
        match &mut self.lines {
            ChorusLines::Ensemble(ensemble) => ensemble.seed(number),
            ChorusLines::Slow(lines) => lines.seed(number),
        }
    }

    /// How many samples it sounds after its input ends: as long as its hiss follows the sound.
    pub(crate) fn tail_samples(&self) -> usize {
        self.tail
    }

    pub(crate) fn reset(&mut self) {
        match &mut self.lines {
            ChorusLines::Ensemble(ensemble) => ensemble.reset(),
            ChorusLines::Slow(lines) => lines.reset(),
        }
        self.width.bass.reset();
    }

    /// Go on from the chorus an edit replaces, where both are of one circuit, so that a change of a setting while
    /// sounding never jumps; Width glides from where it stood.
    pub(crate) fn carry(&mut self, from: &mut Chorus) {
        match (&mut self.lines, &mut from.lines) {
            (ChorusLines::Ensemble(ensemble), ChorusLines::Ensemble(old)) => ensemble.carry(old),
            (ChorusLines::Slow(lines), ChorusLines::Slow(old)) => lines.carry(old),
            _ => {}
        }
        self.width.width.carry(&from.width.width);
        self.width.bass.carry(&from.width.bass);
    }

    /// One sample through the circuit, the copies through Width's network, and the dry sound added at the circuit's
    /// share of it.
    #[inline]
    pub(crate) fn process(&mut self, input: StereoPair) -> StereoPair {
        let (copies, dry) = match &mut self.lines {
            ChorusLines::Ensemble(ensemble) => (ensemble.process(input), 0.0),
            ChorusLines::Slow(lines) => (lines.process(input), two_lines::DRY_SHARE),
        };
        let widened = self.width.process(copies);
        StereoPair {
            left: widened.left + input.left * dry,
            right: widened.right + input.right * dry,
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::dsp::testing::{decibels, rms, saw, sine, RATE, SECOND, TENTH_SECOND, TWO_SECONDS};
    use crate::effects::chorus::constants;

    const TONE_HERTZ: f64 = 1_000.0;
    /// Depth at its most, in percent.
    const FULL_DEPTH: i64 = 100;

    /// The chorus with the settings given, the others at their defaults, seeded for one instrument.
    fn chorus(pairs: &[(&str, Data)]) -> Chorus {
        let spec =
            Data::Map(pairs.iter().map(|(key, value)| ((*key).into(), value.clone())).collect());
        let mut chorus = Chorus::compiled(&ChorusEffect::from_data(&spec), RATE);
        let seed = 1;
        chorus.seed(seed);
        chorus
    }

    fn slow() -> (&'static str, Data) {
        (constants::CIRCUIT, Data::text(constants::SLOW))
    }

    /// A signal through the chorus on both sides.
    fn through(chorus: &mut Chorus, signal: &[f64]) -> Vec<StereoPair> {
        signal
            .iter()
            .map(|sample| chorus.process(StereoPair { left: *sample, right: *sample }))
            .collect()
    }

    /// A 1 kHz sine at full scale for some samples.
    fn tone(samples: usize) -> Vec<f64> {
        (0..samples).map(|place| sine(TONE_HERTZ, 1.0, place)).collect()
    }

    /// A held C major chord of saws for some samples.
    fn chord(samples: usize) -> Vec<f64> {
        let (c4, e4, g4, level) = (261.6, 329.6, 392.0, 0.3);
        (0..samples)
            .map(|place| saw(c4, level, place) + saw(e4, level, place) + saw(g4, level, place))
            .collect()
    }

    fn lefts(sides: &[StereoPair]) -> Vec<f32> {
        sides.iter().map(|pair| pair.left as f32).collect()
    }

    fn rights(sides: &[StereoPair]) -> Vec<f32> {
        sides.iter().map(|pair| pair.right as f32).collect()
    }

    /// The loudness of some samples by the root of their mean square, in decibels.
    fn loudness(samples: &[f64]) -> f64 {
        decibels(rms(&samples.iter().map(|sample| *sample as f32).collect::<Vec<f32>>()))
    }

    /// How many times a side crosses zero upward, from a tenth of a second on.
    fn crossings_of(side: &[f32]) -> usize {
        let pair = 2;
        side[TENTH_SECOND..].windows(pair).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
    }

    /// A click comes back from every circuit's lines as long after it as the delays that the picture draws, within what
    /// the filters round a line add.
    #[test]
    fn a_click_comes_back_as_late_as_the_lines_are_drawn() {
        let (settling, filters_seconds, dry_gone) = (SECOND, 0.001, 24);
        for circuit in constants::CIRCUITS {
            let pairs = [(constants::CIRCUIT, Data::text(circuit))];
            let mut drawn = chorus(&pairs);
            for _ in 0..settling / CONTROL_SAMPLES {
                let _ = drawn.step_delays();
            }
            let delays = drawn.step_delays();
            let mut signal = vec![0.0; settling + TENTH_SECOND];
            signal[settling] = 1.0;
            let played = through(&mut chorus(&pairs), &signal);
            let copies = &played[settling + dry_gone..];
            let level = |pair: &StereoPair| pair.left.abs().max(pair.right.abs());
            let loudest = (0..copies.len())
                .max_by(|one, other| level(&copies[*one]).total_cmp(&level(&copies[*other])))
                .map_or(0, |place| place + dry_gone);
            let late = |delay: &f64| (loudest as f64 - delay) / RATE;
            assert!(
                delays.iter().any(|delay| (0.0..filters_seconds).contains(&late(delay))),
                "{circuit}: {loudest} against {delays:?}"
            );
        }
    }

    /// Each circuit's pitch is centered: over seconds, each side of a 1 kHz tone crosses zero as often as the tone
    /// does, the sweeps bending it up and down by as much.
    #[test]
    fn every_circuits_pitch_is_centered_on_the_tones() {
        let seconds = 4;
        let settled_seconds = seconds as f64 - TENTH_SECOND as f64 / RATE;
        let expected = TONE_HERTZ * settled_seconds;
        let stray = 3.0;
        for circuit in constants::CIRCUITS {
            let mut chorus = chorus(&[
                (constants::CIRCUIT, Data::text(circuit)),
                (constants::DEPTH, Data::whole(FULL_DEPTH)),
            ]);
            let sides = through(&mut chorus, &tone(SECOND * seconds));
            for side in [lefts(&sides), rights(&sides)] {
                let heard = crossings_of(&side) as f64;
                assert!((heard - expected).abs() <= stray, "{circuit}: {heard} against {expected}");
            }
        }
    }

    /// The Ensemble's two sides differ, each mixing its own outer line with the middle one, and both stay as loud as
    /// the tone within a few decibels.
    #[test]
    fn the_ensembles_sides_differ_and_keep_the_tones_level() {
        let mut chorus = chorus(&[]);
        let sides = through(&mut chorus, &tone(TWO_SECONDS));
        let apart: Vec<f32> =
            lefts(&sides).iter().zip(rights(&sides)).map(|(left, right)| left - right).collect();
        let tone_rms = std::f64::consts::FRAC_1_SQRT_2;
        let (least_apart, near) = (0.01, 0.5);
        assert!(rms(&apart) > least_apart * tone_rms);
        for side in [lefts(&sides), rights(&sides)] {
            let ratio = rms(&side) / tone_rms;
            assert!((ratio - 1.0).abs() < near, "{ratio:.2}");
        }
    }

    /// Every circuit sounds apart from the other effects that move a sound's pitch, the Rotary and Wow & Flutter,
    /// each at its defaults and full Mix, and from every other circuit: a saw through each differs from another's by
    /// more than its own level.
    #[test]
    fn every_circuit_sounds_apart_from_the_others_and_the_effects_that_move_pitch() {
        let saw_hertz = 220.0;
        let heard = |pairs: &[(&str, Data)]| {
            let mut effect = crate::effects::compiled_effect(pairs);
            effect.seed(1);
            let mut left: Vec<f32> =
                (0..SECOND).map(|place| saw(saw_hertz, 1.0, place) as f32).collect();
            let mut right = left.clone();
            effect.apply_stereo(&mut left, &mut right);
            left.into_iter().map(f64::from).collect::<Vec<f64>>()
        };
        let effect = |name: &str| (crate::constants::spec::EFFECT, Data::text(name));
        let circuits: Vec<Vec<f64>> = constants::CIRCUITS
            .iter()
            .map(|circuit| {
                heard(&[effect(constants::NAME), (constants::CIRCUIT, Data::text(circuit))])
            })
            .collect();
        let others = [crate::constants::spec::ROTARY, crate::effects::wow_flutter::constants::NAME];
        let least_apart = 0.0;
        for (place, circuit) in circuits.iter().enumerate() {
            let mut apart_from: Vec<Vec<f64>> =
                others.iter().map(|other| heard(&[effect(other)])).collect();
            apart_from.extend(circuits[place + 1..].iter().cloned());
            for other in &apart_from {
                let apart = crate::dsp::testing::difference_decibels(circuit, other);
                assert!(apart > least_apart, "{}: {apart:.1} dB", constants::CIRCUITS[place]);
            }
        }
    }

    /// Silence in gives silence out in every circuit, hiss and all, at the most Age.
    #[test]
    fn silence_stays_silent() {
        let most_age = 100;
        for circuit in constants::CIRCUITS {
            let mut chorus = chorus(&[
                (constants::CIRCUIT, Data::text(circuit)),
                (constants::DEPTH, Data::whole(FULL_DEPTH)),
                (constants::AGE, Data::whole(most_age)),
            ]);
            let silent = through(&mut chorus, &vec![0.0; SECOND]);
            assert!(silent.iter().all(|pair| pair.left == 0.0 && pair.right == 0.0), "{circuit}");
        }
    }

    /// Every circuit keeps the level of what comes in: a held C major chord of saws at the circuit's own settings and
    /// full Mix leaves each side within 1 dB of its loudness in, by the root of the mean square. Before its lines were
    /// made up, the Ensemble's left side lost 2.1 dB.
    #[test]
    fn every_circuit_keeps_the_level() {
        let chord = chord(TWO_SECONDS);
        let coming_in = loudness(&chord[SECOND..]);
        let most_apart = 1.0;
        for circuit in constants::CIRCUITS {
            let mut chorus = chorus(&[(constants::CIRCUIT, Data::text(circuit))]);
            let sides = through(&mut chorus, &chord);
            for side in [lefts(&sides), rights(&sides)] {
                let going_out = loudness(
                    &side[SECOND..].iter().map(|sample| f64::from(*sample)).collect::<Vec<f64>>(),
                );
                assert!(
                    (going_out - coming_in).abs() < most_apart,
                    "{circuit}: {going_out:.2} against {coming_in:.2}"
                );
            }
        }
    }

    /// Width at its lowest leaves left and right alike, in every circuit.
    #[test]
    fn the_least_width_makes_the_sides_alike() {
        for circuit in constants::CIRCUITS {
            let mut chorus = chorus(&[
                (constants::CIRCUIT, Data::text(circuit)),
                (constants::WIDTH, Data::whole(0)),
            ]);
            let sides = through(&mut chorus, &chord(SECOND));
            let rounding = 1e-12;
            assert!(
                sides.iter().all(|pair| (pair.left - pair.right).abs() < rounding),
                "{circuit}"
            );
        }
    }

    /// Width at its highest takes the copies out of the mono sum above its corner: Slow's sides summed are the dry sound
    /// within 1 dB above 1 kHz, the copies' part of it at least 20 dB down there.
    #[test]
    fn the_most_width_leaves_the_mono_sum_dry_above_the_bass() {
        let widest = 100;
        let mut chorus = chorus(&[slow(), (constants::WIDTH, Data::whole(widest))]);
        let signal = tone(TWO_SECONDS);
        let sides = through(&mut chorus, &signal);
        let dry = two_lines::DRY_SHARE;
        let left_over: Vec<f64> = sides
            .iter()
            .zip(&signal)
            .map(|(pair, sample)| (pair.left + pair.right) / 2.0 - sample * dry)
            .collect();
        let dry_level =
            loudness(&signal[SECOND..].iter().map(|sample| sample * dry).collect::<Vec<f64>>());
        let least_down = 20.0;
        assert!(dry_level - loudness(&left_over[SECOND..]) > least_down);
    }

    /// Slow's copies move in pitch against each other, so that summed to mono the left and right copies' bends mostly
    /// cancel: one line's delay grows while the other's shrinks, by as much.
    #[test]
    fn slows_lines_sweep_against_each_other() {
        let mut chorus = chorus(&[slow()]);
        let ChorusLines::Slow(lines) = &mut chorus.lines else { unreachable!("Slow was chosen") };
        let mut largest_sum: f64 = 0.0;
        let mut largest_one: f64 = 0.0;
        let middle = lines.delays().iter().sum::<f64>();
        for _ in 0..TWO_SECONDS {
            lines.process(StereoPair::default());
            let [first, second] = lines.delays();
            largest_one = largest_one.max((first - middle / 2.0).abs());
            largest_sum = largest_sum.max((first + second - middle).abs());
        }
        let quarter = 0.25;
        assert!(largest_sum < largest_one * quarter, "{largest_sum:.2} against {largest_one:.2}");
    }

    /// Slow summed to mono keeps the level of the dry sound within 3 dB over a whole sweep: a held chord's mono sum,
    /// measured over each of two whole sweeps, strays no further from the chord's own level. A tenth of a second at a
    /// time it measured 0.5 to 3.4 dB under, as the two copies' combs slide against each other.
    #[test]
    fn slow_in_mono_keeps_the_level_over_its_sweep() {
        let sweep = 2 * SECOND;
        let sweeps = 2;
        let signal = chord(SECOND + sweep * sweeps);
        let mut chorus = chorus(&[slow()]);
        let sides = through(&mut chorus, &signal);
        let mono: Vec<f64> = sides.iter().map(|pair| (pair.left + pair.right) / 2.0).collect();
        let most_apart = 3.0;
        for start in (SECOND..signal.len()).step_by(sweep) {
            let window = start..start + sweep;
            let apart = loudness(&mono[window.clone()]) - loudness(&signal[window]);
            assert!(apart.abs() < most_apart, "{apart:.2} dB at sample {start}");
        }
    }

    /// The level of a sine's copy on one side of Slow, the dry sound taken out, in decibels.
    fn copy_level(pairs: &[(&str, Data)], hertz: f64) -> f64 {
        let mut chorus = chorus(pairs);
        let signal: Vec<f64> = (0..SECOND).map(|place| sine(hertz, 1.0, place)).collect();
        let sides = through(&mut chorus, &signal);
        let copy: Vec<f64> = sides
            .iter()
            .zip(&signal)
            .map(|(pair, sample)| pair.left - sample * two_lines::DRY_SHARE)
            .collect();
        loudness(&copy[TENTH_SECOND..])
    }

    /// Slow's copies are darker than the dry sound, which passes no filter: against a 1 kHz tone's copy, a 10 kHz
    /// tone's is at least 3 dB down and a 20 kHz tone's at least 20 dB; Tone darkens them at its lowest and brightens
    /// them at its highest.
    #[test]
    fn slows_copies_are_dark_and_tone_moves_how_dark() {
        let (low, high, top) = (1_000.0, 10_000.0, 20_000.0);
        let at = |tone: i64, hertz: f64| {
            copy_level(&[slow(), (constants::TONE, Data::whole(tone))], hertz)
                - copy_level(&[slow()], low)
        };
        let own = 50;
        let (high_down, top_down) = (3.0, 20.0);
        assert!(at(own, high) < -high_down, "{:.1} dB at 10 kHz", at(own, high));
        assert!(at(own, top) < -top_down, "{:.1} dB at 20 kHz", at(own, top));
        let (darkest, brightest) = (0, 100);
        assert!(at(darkest, high) < at(own, high) && at(own, high) < at(brightest, high));
    }

    /// The difference between two instruments' Slow on one held chord, by the root of its mean square, in decibels.
    fn instruments_apart(age: i64) -> f64 {
        let signal = chord(SECOND);
        let pairs = [slow(), (constants::AGE, Data::whole(age))];
        let heard = |seed: u64| {
            let spec = Data::Map(
                pairs.iter().map(|(key, value)| ((*key).into(), value.clone())).collect(),
            );
            let mut chorus = Chorus::compiled(&ChorusEffect::from_data(&spec), RATE);
            chorus.seed(seed);
            through(&mut chorus, &signal)
        };
        let (one_seed, other_seed) = (1, 2);
        let (first, second) = (heard(one_seed), heard(other_seed));
        let apart: Vec<f64> =
            first.iter().zip(&second).map(|(one, other)| one.left - other.left).collect();
        loudness(&apart)
    }

    /// Age is what makes two instruments' Slow differ: at no Age nothing drawn for an instrument is heard, so two sound
    /// alike sample for sample, and more Age sets them further apart, hiss, spread and wander together.
    #[test]
    fn age_sets_two_instruments_apart() {
        let (none, own, most) = (0, 50, 100);
        assert_eq!(instruments_apart(none), f64::NEG_INFINITY);
        assert!(instruments_apart(own) < instruments_apart(most));
        assert!(instruments_apart(own).is_finite());
    }

    /// The largest step from one sample to the next of a side, in a range of samples.
    fn largest_step(side: &[f64]) -> f64 {
        let pair = 2;
        side.windows(pair).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f64::max)
    }

    /// Moving any setting of Slow while a chord sounds never clicks: the chorus an edit makes goes on from the one it
    /// replaces, and its largest step from one sample to the next stays within the steady chord's.
    #[test]
    fn moving_a_setting_while_sounding_never_clicks() {
        let signal = chord(TWO_SECONDS);
        let mut steady = chorus(&[slow()]);
        let steady_step = largest_step(
            &lefts(&through(&mut steady, &signal))
                .iter()
                .map(|sample| f64::from(*sample))
                .collect::<Vec<f64>>(),
        );
        let (lowest, highest) = (0, 100);
        for setting in
            [constants::SPEED, constants::DEPTH, constants::TONE, constants::AGE, constants::WIDTH]
        {
            for moved_to in [lowest, highest] {
                let mut before = chorus(&[slow()]);
                let mut sides = through(&mut before, &signal[..SECOND]);
                let mut after = chorus(&[slow(), (setting, Data::whole(moved_to))]);
                after.carry(&mut before);
                sides.extend(through(&mut after, &signal[SECOND..]));
                let left: Vec<f64> = sides.iter().map(|pair| pair.left).collect();
                let near = 1.1;
                let step = largest_step(&left[SECOND - TENTH_SECOND..SECOND + TENTH_SECOND]);
                assert!(
                    step < steady_step * near,
                    "{setting} to {moved_to}: {step:.3} against {steady_step:.3}"
                );
            }
        }
    }

    /// Slow bends each copy's pitch steadily, flat while its delay grows and sharp while it shrinks, by about 6.5 cents
    /// at its own depth, as the two-line chorus's slow mode does: the bend over the middle of each half of the sweep
    /// stays within a cent of its average.
    #[test]
    fn slow_detunes_each_copy_steadily_by_about_six_and_a_half_cents() {
        let mut chorus = chorus(&[slow()]);
        let ChorusLines::Slow(lines) = &mut chorus.lines else { unreachable!("Slow was chosen") };
        let cents_an_octave = 1200.0;
        let mut bends = Vec::new();
        let seconds = 4;
        for _ in 0..(SECOND * seconds) {
            let [before, _] = lines.delays();
            lines.process(StereoPair::default());
            let [now, _] = lines.delays();
            bends.push((cents_an_octave * (1.0 - (now - before)).log2()).abs());
        }
        // The sweep's turns, where the bend passes through nothing, are left out.
        let turning = 3.0;
        let steady: Vec<f64> =
            bends[SECOND..].iter().copied().filter(|bend| *bend > turning).collect();
        let average = steady.iter().sum::<f64>() / steady.len() as f64;
        let (least, most) = (5.5, 7.5);
        assert!((least..most).contains(&average), "{average:.2} cents");
        let held = steady.iter().filter(|bend| (*bend - average).abs() < 1.0).count();
        let mostly = 0.9;
        assert!(held as f64 > steady.len() as f64 * mostly, "{held} of {}", steady.len());
    }
}
