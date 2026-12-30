// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures that the oscillator types share: one note's wave and its harmonics, from a run of the oscillators
//! alone; and how a chip's sweep moves a note's pitch.

use super::key_run::KeyRun;
use super::{
    frequency_of, range, text, tuning_cents, OscillatorSample, Suitability, OSCILLATORS_TYPE,
};
use crate::dsp::{CENTS_A_SEMITONE, HALF, SEMITONES_AN_OCTAVE};
use crate::pictures::measures::wave_curve;
use crate::pictures::text::{MSG_ONLY_CURVE, MSG_WAVE};
use crate::pictures::{
    AxisUnit, DrawFunction, DrawnSound, MovedBy, Picture, PictureAxis, PictureCurve, PictureEntry,
    PictureInputs, PictureRoom, PointsSource, SoundCourse, CURVE_POINTS,
};

/// The notes drawn, C2 for a type made for bass and C3 for any other.
const BASS_NOTE: f64 = 36.0;
const MIDDLE_NOTE: f64 = 48.0;
/// How many of the note's periods its wave is drawn over.
const DRAWN_PERIODS: f64 = 2.0;
/// How many shifts of a chip's noise register its wave is drawn over, and how many go by before them.
const DRAWN_SHIFTS: f64 = 64.0;
const SETTLING_SHIFTS: f64 = 512.0;
/// How many samples of the note its harmonics are read from, and how many for a type whose sound repeats slowly.
const HEARD: usize = 4_096;
const HEARD_LONGER: usize = 8_192;
/// How long a sweep is followed, in seconds, and the least pitch either way that its axis shows, in semitones.
const SWEPT_SECONDS: f64 = 1.0;
const LEAST_SWEPT: f64 = SEMITONES_AN_OCTAVE;

/// A note's wave and harmonics.
pub(crate) const fn note(moved_by: MovedBy) -> PictureEntry {
    sound_entry(moved_by, steady_note)
}

/// A note's wave and harmonics, for a type whose sound repeats slowly, with frequencies between its harmonics.
pub(crate) const fn long_note(moved_by: MovedBy) -> PictureEntry {
    sound_entry(moved_by, |inputs| drawn_note(inputs, HEARD_LONGER))
}

pub(crate) const fn sound_entry(
    moved_by: MovedBy,
    draw: fn(&PictureInputs<'_>) -> DrawnSound,
) -> PictureEntry {
    PictureEntry {
        heading: MSG_WAVE,
        source: PointsSource::Measured,
        moved_by,
        room: PictureRoom::Tile,
        draw: DrawFunction::Sound(draw),
    }
}

/// How a chip's sweep moves the note's pitch.
pub(crate) const fn sweep(
    moved_by: MovedBy,
    draw: fn(&PictureInputs<'_>) -> Picture,
) -> PictureEntry {
    PictureEntry {
        heading: text::MSG_SWEEP_PICTURE,
        source: PointsSource::Formula,
        moved_by,
        room: PictureRoom::Tile,
        draw: DrawFunction::Curves(draw),
    }
}

/// The pitch of the note that a type's part is drawn playing, its tuning included.
pub(crate) fn drawn_pitch(inputs: &PictureInputs<'_>) -> f64 {
    let kind = OSCILLATORS_TYPE.value_in(inputs.part);
    let written = if range(&kind) == Suitability::Bass { BASS_NOTE } else { MIDDLE_NOTE };
    written + tuning_cents(inputs.part) / CENTS_A_SEMITONE
}

/// The wave and the harmonics of a note whose sound repeats every period.
pub(crate) fn steady_note(inputs: &PictureInputs<'_>) -> DrawnSound {
    DrawnSound { course: SoundCourse::Repeats, ..drawn_note(inputs, HEARD) }
}

/// The wave and every frequency of a chip's noise, whose register shifts some times in each cycle of the note. The
/// register starts almost empty and changes slowly at first, so the noise is drawn from after its first shifts.
pub(crate) fn drawn_noise(inputs: &PictureInputs<'_>, shifts_a_cycle: f64) -> DrawnSound {
    let samples_a_shift = inputs.rate / (frequency_of(drawn_pitch(inputs)) * shifts_a_cycle);
    let first = (SETTLING_SHIFTS * samples_a_shift) as usize;
    let sounding: Vec<f64> = drawn_run(inputs)
        .take(first + HEARD_LONGER)
        .take_while(|sample| !sample.is_over)
        .map(middle)
        .collect();
    // A chip's sweep can silence the note before then: its last samples are drawn.
    let first = first.min(sounding.len().saturating_sub(HEARD_LONGER));
    drawn_sound(sounding[first..].to_vec(), DRAWN_SHIFTS * samples_a_shift, inputs.rate)
}

fn drawn_note(inputs: &PictureInputs<'_>, heard: usize) -> DrawnSound {
    let samples = drawn_run(inputs).take(heard).map(middle).collect();
    let period = inputs.rate / frequency_of(drawn_pitch(inputs));
    drawn_sound(samples, DRAWN_PERIODS * period, inputs.rate)
}

/// The samples of the note that a type's part is drawn playing.
fn drawn_run(inputs: &PictureInputs<'_>) -> impl Iterator<Item = OscillatorSample> {
    let mut run = KeyRun::new(inputs.part, &[drawn_pitch(inputs)], 0.0, inputs.rate).past_swell();
    std::iter::from_fn(move || run.next_samples().next())
}

/// Some samples, with the picture of the first of them.
fn drawn_sound(samples: Vec<f64>, drawn: f64, rate: f64) -> DrawnSound {
    let drawn = &samples[..samples.len().min(drawn as usize)];
    let highest = drawn.iter().map(|sample| sample.abs()).fold(1.0, f64::max);
    let across = PictureAxis::time(drawn.len() as f64 / rate);
    let curve = wave_curve(MSG_ONLY_CURVE, drawn, rate);
    let picture = Picture::new(across, PictureAxis::wave(highest), vec![curve]);
    DrawnSound { picture, samples, rate, course: SoundCourse::Changes }
}

/// What a sample's two sides add up to in the middle.
pub(crate) fn middle(sample: OscillatorSample) -> f64 {
    HALF * (sample.left + sample.right)
}

/// The axis of a pitch as far below the note as above it, in semitones, an octave at least.
pub(crate) fn pitch_axis(semitones: impl Iterator<Item = f64>) -> PictureAxis {
    let reach = semitones.map(f64::abs).fold(LEAST_SWEPT, f64::max);
    PictureAxis::even(text::MSG_PITCH_AXIS, AxisUnit::Semitones, -reach, reach)
}

/// The picture of a note's pitch under a sweep, from its frequency at each moment, the line ending where the chip
/// silences the note.
pub(crate) fn sweep_picture(pitch: f64, mut hertz_at: impl FnMut(f64) -> Option<f64>) -> Picture {
    let across = PictureAxis::time(SWEPT_SECONDS);
    let semitones = |hertz: f64| SEMITONES_AN_OCTAVE * (hertz / frequency_of(pitch)).log2();
    let moved = |seconds: f64| Some((seconds, semitones(hertz_at(seconds)?)));
    let points: Vec<(f64, f64)> = across.places(CURVE_POINTS).map_while(moved).collect();
    let up = pitch_axis(points.iter().map(|(_, semitones)| *semitones));
    Picture::new(across, up, vec![PictureCurve::line(MSG_ONLY_CURVE, points)])
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::word::ClosedSet as _;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::testing::RATE;
    use crate::synth::oscillators::chip::SweepDirection;
    use crate::synth::oscillators::REGISTRY;

    /// A drawn note of a type at some settings, as it plays: its samples, up to where the type ends it.
    struct PlayedNote {
        picture: Picture,
        hertz: f64,
        samples: Vec<f64>,
    }

    /// What the picture of a note's pitch says of a stretch of it.
    enum DrawnStretch {
        Silent,
        Steady(f64),
        Moving,
    }

    impl PlayedNote {
        /// The note of a type whose pitch one of its pictures draws, for as long as the picture is.
        fn new(kind: &str, settings: &[(&str, Data)]) -> PlayedNote {
            let typed = [(spec::TYPE, Data::text(kind))];
            let part = Data::map_of(typed.iter().chain(settings).cloned().collect());
            let inputs = PictureInputs::testing(&part);
            let entry = REGISTRY.iter().find(|entry| entry.name == kind).expect("a type");
            let pictures =
                entry.pictures.entries().iter().flat_map(|entry| entry.pictures(&inputs));
            let mut of_pitch =
                pictures.filter(|drawn| drawn.picture.up.unit == AxisUnit::Semitones);
            let picture = of_pitch.next().expect("a picture of its pitch").picture;
            let pitch = drawn_pitch(&inputs);
            let mut run = KeyRun::new(&part, &[pitch], 0.0, RATE);
            let samples = std::iter::from_fn(|| run.next_samples().next())
                .take((picture.across.high * RATE) as usize)
                .take_while(|sample| !sample.is_over)
                .map(middle)
                .collect();
            PlayedNote { picture, hertz: frequency_of(pitch), samples }
        }

        /// What the picture says from one time to another, read a point further each way.
        fn drawn(&self, from: f64, to: f64) -> DrawnStretch {
            let points = &self.picture.curves[0].points;
            let gap = points.get(1).map_or(0.0, |second| second.0 - points[0].0);
            let near = |place: &&(f64, f64)| (from - gap..=to + gap).contains(&place.0);
            let stretch: Vec<(f64, f64)> = points.iter().filter(near).copied().collect();
            let (Some(first), Some(last)) = (stretch.first(), stretch.last()) else {
                return DrawnStretch::Silent;
            };
            let spans = ((last.0 - first.0) / gap).round() as usize;
            let is_whole = first.0 <= from && last.0 > to - gap && stretch.len() == spans + 1;
            let is_played = to <= self.picture.across.high;
            if is_played && is_whole && stretch.iter().all(|point| point.1 == first.1) {
                DrawnStretch::Steady(first.1)
            } else {
                DrawnStretch::Moving
            }
        }

        /// How many samples the sound from a sample on takes to repeat, near a length of some samples.
        fn repeats_after(&self, from: usize, near: usize, reach: usize) -> Option<usize> {
            let sample = |place: usize| self.samples.get(place).copied();
            let window: Vec<f64> = (from..from + near).map_while(sample).collect();
            let likeness = |later: usize| {
                let moved: Vec<f64> =
                    (from + later..from + later + window.len()).map_while(sample).collect();
                let (mut both, mut power) = (0.0, f64::MIN_POSITIVE);
                for (one, other) in window.iter().zip(&moved) {
                    both += one * other;
                    power += other * other;
                }
                both / power.sqrt()
            };
            let likely = (near - reach..=near + reach).map(|later| (later, likeness(later)));
            let (later, likeness) = likely.max_by(|one, other| one.1.total_cmp(&other.1))?;
            (likeness > 0.0).then_some(later)
        }

        /// How many samples one cycle of the pitch drawn at a time takes; one sample where no steady pitch is drawn.
        fn drawn_cycle(&self, at: f64) -> f64 {
            match self.drawn(at, at) {
                DrawnStretch::Steady(semitones) => {
                    RATE / (self.hertz * (semitones / SEMITONES_AN_OCTAVE).exp2())
                }
                DrawnStretch::Silent | DrawnStretch::Moving => 1.0,
            }
        }

        /// Whether the sound from a time on is as the picture says: at the drawn pitch, or silent where nothing is
        /// drawn, else how it is not; none where the drawn pitch moves, which is not compared.
        fn compared_at(&self, from: f64) -> Option<Result<(), String>> {
            let (least_lag, windows, reach_share, reach_cycles) = (300.0, 2.04, 0.04, 0.4);
            let start = (from * RATE) as usize;
            let cycle = self.drawn_cycle(from);
            let lag = (least_lag / cycle).ceil() * cycle;
            let fault = match self.drawn(from, from + windows * lag / RATE) {
                DrawnStretch::Steady(_) => {
                    let reach = (lag * reach_share).min(cycle * reach_cycles);
                    let heard = self.repeats_after(start, lag.round() as usize, reach as usize);
                    let is_apart = heard.is_none_or(|heard| (heard as f64 - lag).abs() > 1.0);
                    is_apart.then(|| format!("{from:.2} s: {lag:.1} drawn, {heard:?} played"))
                }
                DrawnStretch::Silent => {
                    let is_heard = self.samples.get(start).is_some_and(|heard| *heard != 0.0);
                    is_heard.then(|| format!("{from:.2} s: silent as drawn, played"))
                }
                DrawnStretch::Moving => return None,
            };
            Some(fault.map_or(Ok(()), Err))
        }

        /// Each time of the picture that is compared, a hundredth of a second apart, with how it went.
        fn compared(&self) -> Vec<Result<(), String>> {
            let every = 0.01;
            let count = (self.picture.across.high / every) as u32;
            (0..count).filter_map(|step| self.compared_at(f64::from(step) * every)).collect()
        }
    }

    /// Asserts that a type's note is played at the pitch it is drawn at, and silent where nothing is drawn.
    fn assert_played_as_drawn(kind: &str, settings: &[(&str, Data)]) {
        let compared = PlayedNote::new(kind, settings).compared();
        assert!(!compared.is_empty(), "{kind} {settings:?}: nothing compared");
        let apart: Vec<String> = compared.into_iter().filter_map(Result::err).collect();
        assert!(apart.is_empty(), "{kind} {settings:?}: {apart:#?}");
    }

    /// The settings of every chip's sweep that is tried: from off to slow, by small and larger steps, up and down.
    fn tried_sweeps() -> Vec<Vec<(&'static str, Data)>> {
        let (paces, steps) = ([0, 4, 7], [1, 3, 7]);
        let mut tried = Vec::new();
        for pace in paces {
            for step in steps {
                tried.extend(SweepDirection::ALL.iter().map(|direction| {
                    vec![
                        (spec::SWEEP_PACE, Data::whole(pace)),
                        (spec::SWEEP_STEP, Data::whole(step)),
                        (spec::SWEEP_DIRECTION, Data::text(direction.word())),
                    ]
                }));
            }
        }
        tried
    }

    /// Each chip's sweep moves a playing note's pitch as it is drawn to, up and down, by its smallest and its larger
    /// steps, to where the chip silences the note.
    #[test]
    fn a_chips_sweep_moves_a_playing_note_as_it_is_drawn() {
        for kind in [spec::POCKET, spec::POWER_CART] {
            for settings in tried_sweeps() {
                assert_played_as_drawn(kind, &settings);
            }
        }
    }

    /// The chips' other pitched voices play the pitch they are drawn at, the wave channel swept and the triangle not.
    #[test]
    fn a_chips_wave_and_triangle_play_the_pitch_they_are_drawn_at() {
        let slowest = 7;
        let slowest = (spec::SWEEP_PACE, Data::whole(slowest));
        for (kind, voice) in [(spec::POCKET, spec::WAVE), (spec::POWER_CART, spec::TRIANGLE)] {
            let settings = [(spec::CHIP_VOICE, Data::text(voice)), slowest.clone()];
            assert_played_as_drawn(kind, &settings);
        }
    }

    /// A SID's arpeggio plays the steps it is drawn with, silent on a blank one.
    #[test]
    fn an_arpeggio_plays_the_steps_it_is_drawn_with() {
        let (fifth, fourth_down, speed) = (7, -5, 4);
        let steps = vec![Data::whole(0), Data::whole(fifth), Data::Null, Data::whole(fourth_down)];
        let settings =
            [(spec::ARPEGGIO, Data::List(steps)), (spec::ARPEGGIO_SPEED, Data::whole(speed))];
        assert_played_as_drawn(spec::SID, &settings);
    }
}
