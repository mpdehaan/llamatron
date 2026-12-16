// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A voice's notes and CC values as a pattern's steps. Every note starts on a step: a note
//! lasting whole steps is its step and ties on the steps after it, as the piano roll writes one, and a note that doesn't is
//! its step with an exact gate. A clip plays one pattern some times, a note held over a pass a tie at the pattern's start,
//! silence on the first pass. A voice's CC lanes are read as the value in force at each step's start; a run of steps whose
//! values lie on a straight line, as a slide sends them, is one value with Slide on.

use llamatron_math::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::BASS_NOTES;
use llamatron_model::objects::pattern::rows::MAX_GATE;

use crate::keys::{degree_of, drum_note_of, MusicalKey};
use crate::voices::{ImportedLine, ImportedLineEvent};

const SCALE_DEGREES: i64 = 7;
const ROUNDING: f64 = 0.5;
const SLOPE_MARGIN: f64 = 1e-9;
/// Every second whole number, to which a half rounds.
const EVEN: i64 = 2;

/// What a step's degree row holds: a scale degree, or for a drum the letter of its note.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum StepDegree {
    Number(i64),
    Letter(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct NoteStep {
    pub(crate) degree: StepDegree,
    pub(crate) accidental: Option<&'static str>,
    pub(crate) octave: i64,
    pub(crate) chord: Option<&'static str>,
    pub(crate) gate: Option<Rational>,
    pub(crate) velocity: i64,
    pub(crate) inversion: i64,
    pub(crate) glide: bool,
    pub(crate) doubling: Option<&'static str>,
    pub(crate) omission: Option<&'static str>,
    pub(crate) bass: Option<&'static str>,
    pub(crate) bass_octave: bool,
    pub(crate) tension: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Step {
    Note(Box<NoteStep>),
    Tied,
}

/// A pass's CC values at one step: each lane's value or None, and whether they slide to the next.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ControlStep {
    pub(crate) values: Vec<Option<i64>>,
    pub(crate) slide: bool,
}

pub(crate) type ImportedSteps = Vec<Option<Step>>;
pub(crate) type ControlSteps = Vec<Option<ControlStep>>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SceneSteps {
    pub(crate) steps: ImportedSteps,
    pub(crate) gated: Vec<(i64, Rational)>,
    pub(crate) lanes: Vec<Vec<Option<i64>>>,
    pub(crate) changes: bool,
    pub(crate) lengths_changed: i64,
    pub(crate) too_low: i64,
}

fn rational_floor(value: Rational) -> i64 {
    value.floor() as i64
}

/// The steps a scene plays of a voice: from its first step to the step it ends before, each so long.
#[derive(Clone, Copy)]
pub(crate) struct SceneSpan {
    pub(crate) start: i64,
    pub(crate) end: i64,
    pub(crate) step_size: Rational,
}

impl SceneSpan {
    /// When one of the span's steps starts, counted from the song's start.
    fn time_of(&self, step: i64) -> Rational {
        self.step_size * Rational::whole(step as i128)
    }
}

/// A note as a step writes it: its degree, its sharp or flat, and its octave.
struct StoredNote {
    degree: StepDegree,
    accidental: Option<&'static str>,
    octave: i64,
}

/// A voice's steps over a scene's span, in a key.
pub(crate) fn scene_steps(voice: &ImportedLine, span: SceneSpan, key: &MusicalKey) -> SceneSteps {
    let SceneSpan { start, end, step_size } = span;
    let mut steps = held_on_steps(voice, span);
    let mut gated = Vec::new();
    let (mut lengths_changed, mut too_low) = (0, 0);
    for played in voice.played_between(span.time_of(start), span.time_of(end)) {
        let first = played.start / step_size;
        let place = rational_floor(first) - start;
        let written =
            if voice.drum {
                let (letter, accidental, octave) = drum_note_of(played.pitches[0]);
                Some(StoredNote { degree: StepDegree::Letter(letter), accidental, octave })
            } else {
                degree_of(played.written_pitch(), key).map(|(degree, accidental, octave)| {
                    StoredNote { degree: StepDegree::Number(degree), accidental, octave }
                })
            };
        let Some(written) = written else {
            too_low += 1;
            continue;
        };
        let length = (played.end - played.start) / step_size;
        let mut gate = None;
        if !length.is_whole() || played.rings {
            if played.end - played.start <= Rational::whole(i128::from(MAX_GATE)) {
                gate = Some(played.end - played.start);
                gated.push((place, Rational::whole(place as i128) + length));
            } else {
                lengths_changed += 1;
            }
        }
        let bass = if voice.drum { None } else { bass_note_of(played, key) };
        steps[place as usize] = Some(note_step(played, written, gate, bass));
        if gate.is_none() {
            let last = (place + rational_floor(length).max(1)).min(steps.len() as i64);
            for tied in place + 1..last {
                steps[tied as usize] = Some(Step::Tied);
            }
        }
    }
    let lanes: Vec<Vec<Option<i64>>> =
        voice.lanes.iter().map(|number| lane_values(voice, *number, span)).collect();
    let changes = voice.lanes.iter().zip(&lanes).any(|(number, values)| {
        lane_changes(values, value_before(voice, *number, span.time_of(start)))
    });
    SceneSteps { steps, gated, lanes, changes, lengths_changed, too_low }
}

fn note_step(
    played: &ImportedLineEvent,
    written: StoredNote,
    gate: Option<Rational>,
    bass: Option<&'static str>,
) -> Step {
    let StoredNote { degree, accidental, octave } = written;
    Step::Note(Box::new(NoteStep {
        degree,
        accidental,
        octave,
        chord: played.chord,
        gate,
        velocity: played.velocity,
        inversion: played.inversion,
        glide: played.glide,
        doubling: played.doubling,
        omission: played.omission,
        bass,
        bass_octave: played.bass_octave,
        tension: played.tension,
    }))
}

/// A chord's Bass as a scale note some steps above its root, off it by its sharp or flat, or None where it has none.
fn bass_note_of(played: &ImportedLineEvent, key: &MusicalKey) -> Option<&'static str> {
    let bass = played.bass?;
    let (root_degree, _, _) = degree_of(played.written_pitch(), key)?;
    let (bass_degree, bass_accidental, _) = degree_of(bass, key)?;
    let steps = (bass_degree - root_degree).rem_euclid(SCALE_DEGREES);
    let half = match bass_accidental {
        Some("#") => 1,
        Some(file_format::Accidental::FLAT) => -1,
        _ => 0,
    };
    BASS_NOTES
        .iter()
        .rev()
        .find(|(_, parts)| parts[0] == steps && parts[1] == half)
        .map(|(name, _)| *name)
}

/// The steps a note carried into a scene from before holds, as ties.
fn held_on_steps(voice: &ImportedLine, span: SceneSpan) -> ImportedSteps {
    let SceneSpan { start, end, step_size } = span;
    let mut steps: ImportedSteps = vec![None; (end - start) as usize];
    if let Some(carried) = voice.carried_into(span.time_of(start)) {
        let reach = ((carried.end / step_size).ceil() as i64).min(end) - start;
        for tied in 0..reach.max(0) {
            steps[tied as usize] = Some(Step::Tied);
        }
    }
    steps
}

fn lane_changes(values: &[Option<i64>], before: Option<i64>) -> bool {
    std::iter::once(before)
        .chain(values.iter().copied())
        .zip(values)
        .any(|(earlier, later)| earlier != *later)
}

/// The value of a CC number in force just before a time.
fn value_before(voice: &ImportedLine, number: i64, time: Rational) -> Option<i64> {
    let mut value = None;
    for control in &voice.controls {
        if control.time >= time {
            break;
        }
        if control.number == number {
            value = Some(control.value);
        }
    }
    value
}

fn lane_values(voice: &ImportedLine, number: i64, span: SceneSpan) -> Vec<Option<i64>> {
    let sent: Vec<_> = voice.controls.iter().filter(|control| control.number == number).collect();
    (span.start..span.end)
        .map(|step| {
            let time = span.time_of(step);
            let place = sent.partition_point(|control| control.time <= time);
            (place > 0).then(|| sent[place - 1].value)
        })
        .collect()
}

fn has_a_value(values: &[Option<i64>]) -> bool {
    values.iter().any(Option::is_some)
}

/// The CC steps of one pass from begin, each lane's value at the pass's first step and each change, a run lying on a straight
/// line one value with Slide on, ramping to the run's end.
fn pass_controls(lanes: &[Vec<Option<i64>>], begin: usize, length: usize) -> ControlSteps {
    if lanes.is_empty() {
        return vec![None; length];
    }
    let mut points: Vec<Vec<Option<i64>>> =
        lanes.iter().map(|values| changes(values, begin, length)).collect();
    let mut slides = vec![false; length];
    for place in 0..length {
        let holding: Vec<usize> =
            (0..lanes.len()).filter(|lane| points[*lane][place].is_some()).collect();
        let runs: Vec<(usize, Option<usize>)> = holding
            .iter()
            .map(|lane| (*lane, straight_run(&lanes[*lane], begin + place, begin + length - 1)))
            .collect();
        let steady = runs
            .iter()
            .filter(|(lane, run)| run.is_none() && !has_a_value(&points[*lane][place + 1..]))
            .count();
        let running = runs.iter().filter(|(_, run)| run.is_some()).count();
        if running == 0 || steady + running < holding.len() {
            continue;
        }
        for (lane, run) in &runs {
            let Some(run) = run else {
                continue;
            };
            for point in &mut points[*lane][place + 1..run - begin] {
                *point = None;
            }
            points[*lane][run - begin] = lanes[*lane][*run];
        }
        slides[place] = true;
    }
    (0..length)
        .map(|place| {
            let values: Vec<Option<i64>> =
                (0..lanes.len()).map(|lane| points[lane][place]).collect();
            (!values.iter().all(Option::is_none))
                .then_some(ControlStep { values, slide: slides[place] })
        })
        .collect()
}

/// A lane's values over the steps of a pass from begin where they change: its value at the pass's first step, and each
/// value unlike the step's before.
fn changes(values: &[Option<i64>], begin: usize, length: usize) -> Vec<Option<i64>> {
    (0..length)
        .map(|place| {
            let value = values[begin + place];
            value.filter(|_| place == 0 || values[begin + place - 1] != value)
        })
        .collect()
}

/// The furthest step a slide from begin reaches on a straight line, rounded to whole numbers, or None.
fn straight_run(values: &[Option<i64>], begin: usize, last: usize) -> Option<usize> {
    let runs = runs_of(values, begin, last);
    let reach = furthest_reach(values, begin, &runs);
    let mut end = reach;
    while end > begin + 1 {
        if values[end].is_some()
            && values[end] != values[begin]
            && run_ends(&runs, end).iter().all(|step| on_the_line(begin, end, values, *step))
        {
            return Some(end);
        }
        end -= 1;
    }
    None
}

fn runs_of(values: &[Option<i64>], begin: usize, last: usize) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut first = begin;
    for step in begin + 1..=last {
        if values[step] != values[step - 1] {
            runs.push((first, step - 1));
            first = step;
        }
    }
    runs.push((first, last));
    runs
}

fn furthest_reach(values: &[Option<i64>], begin: usize, runs: &[(usize, usize)]) -> usize {
    let (mut low, mut high) = (f64::NEG_INFINITY, f64::INFINITY);
    let start = values[begin].unwrap_or(0) as f64;
    for (first, final_step) in runs {
        for step in [*first, *final_step] {
            if step == begin {
                continue;
            }
            let gap = (step - begin) as f64;
            let value = values[step].map(|value| value as f64).unwrap_or(f64::NAN);
            low = low.max((value - start - ROUNDING) / gap - SLOPE_MARGIN);
            high = high.min((value - start + ROUNDING) / gap + SLOPE_MARGIN);
            if low > high {
                return step;
            }
        }
    }
    runs[runs.len() - 1].1
}

fn run_ends(runs: &[(usize, usize)], end: usize) -> Vec<usize> {
    let mut ends = Vec::new();
    for (first, final_step) in runs {
        if *first > end {
            break;
        }
        ends.push(*first);
        ends.push((*final_step).min(end));
    }
    ends
}

/// Whether a step's value lies on the straight line from begin to end, rounded to the nearest whole number, a half to the
/// even one, worked out in whole numbers.
fn on_the_line(begin: usize, end: usize, values: &[Option<i64>], step: usize) -> bool {
    let span = (end - begin) as i64;
    let (Some(first), Some(last)) = (values[begin], values[end]) else {
        return false;
    };
    let total = first * span + (last - first) * (step - begin) as i64;
    let (mut whole, remainder) = (total.div_euclid(span), total.rem_euclid(span));
    let doubled = remainder + remainder;
    if doubled > span || (doubled == span && whole.rem_euclid(EVEN) != 0) {
        whole += 1;
    }
    values[step] == Some(whole)
}

/// A slide from a value at a start to a target at an end, as a step's slide sends it.
struct Slide {
    start: Rational,
    value: i64,
    end: Rational,
    target: i64,
}

impl Slide {
    /// Whether a lane's sent values, their times and values, stray from the slide at any of its steps along the way.
    fn strays_from(&self, sent: &(Vec<Rational>, Vec<i64>), step: Rational) -> bool {
        let (times, values) = sent;
        let mut now = self.start + step;
        while now < self.end {
            let found = times.partition_point(|time| *time <= now);
            if found == 0 || values[found - 1] != self.value_at(now) {
                return true;
            }
            now = now + step;
        }
        false
    }

    /// The value the slide passes through at a time, rounded, as an export sends it.
    fn value_at(&self, now: Rational) -> i64 {
        (Rational::whole(self.value as i128)
            + Rational::whole((self.target - self.value) as i128) * (now - self.start)
                / (self.end - self.start))
            .round() as i64
    }
}

/// A CC value a voice sends, as the pattern's steps place it: its lane, its place in steps, and its value.
struct PlacedControl {
    lane: usize,
    place: Rational,
    value: i64,
}

const SLIDE_STEP: (i128, i128) = (1, 64);

/// How many of a voice's CC messages from start to end a pattern's CC steps don't send where and as the file does.
pub(crate) fn controls_between_steps(
    voice: &ImportedLine,
    span: SceneSpan,
    controls: &ControlSteps,
) -> i64 {
    let step_size = span.step_size;
    let length = controls.len() as i128;
    let begin = span.time_of(span.start);
    let finish = span.time_of(span.end);
    let mut count = 0;
    for control in &voice.controls {
        if !(begin <= control.time && control.time < finish) {
            continue;
        }
        let offset = (control.time - begin) / step_size;
        if offset.is_whole() {
            continue;
        }
        let place = offset - Rational::whole(offset.floor().div_euclid(length) * length);
        let lane = voice.lanes.iter().position(|number| *number == control.number).unwrap_or(0);
        let sent = PlacedControl { lane, place, value: control.value };
        if !on_a_slide(controls, &sent, step_size) {
            count += 1;
        }
    }
    count + slides_astray(voice, span, controls)
}

fn slides_astray(voice: &ImportedLine, span: SceneSpan, controls: &ControlSteps) -> i64 {
    let SceneSpan { start, end, .. } = span;
    let length = controls.len();
    let held: Vec<(Vec<Rational>, Vec<i64>)> = voice
        .lanes
        .iter()
        .map(|number| {
            let sent: Vec<_> =
                voice.controls.iter().filter(|control| control.number == *number).collect();
            (
                sent.iter().map(|control| control.time).collect(),
                sent.iter().map(|control| control.value).collect(),
            )
        })
        .collect();
    let slide_step = Rational::new(SLIDE_STEP.0, SLIDE_STEP.1);
    let mut count = 0;
    let mut pass_start = start;
    while pass_start < end {
        for (lane, slide) in pass_slides(controls, span, pass_start) {
            if slide.strays_from(&held[lane], slide_step) {
                count += 1;
            }
        }
        pass_start += length as i64;
    }
    count
}

/// Each slide a pass of a pattern's CC steps sends, from its first step at a step of the span, with its lane.
fn pass_slides(controls: &ControlSteps, span: SceneSpan, pass_start: i64) -> Vec<(usize, Slide)> {
    let lane_value =
        |step: usize, lane: usize| controls[step].as_ref().and_then(|step| step.values[lane]);
    let mut slides = Vec::new();
    for (place, step) in controls.iter().enumerate() {
        let Some(step) = step.as_ref().filter(|step| step.slide) else {
            continue;
        };
        for (lane, value) in step.values.iter().enumerate() {
            let following =
                (place + 1..controls.len()).find(|later| lane_value(*later, lane).is_some());
            let (Some(value), Some(following)) = (value, following) else {
                continue;
            };
            let slide = Slide {
                start: span.time_of(pass_start + place as i64),
                value: *value,
                end: span.time_of(pass_start + following as i64),
                target: lane_value(following, lane).unwrap_or(0),
            };
            slides.push((lane, slide));
        }
    }
    slides
}

/// How far the file's CC values stray from what a scene's steps send, the most of any message.
pub(crate) fn control_error(voice: &ImportedLine, span: SceneSpan, found: &SceneSteps) -> i64 {
    let begin = span.time_of(span.start);
    let finish = span.time_of(span.end);
    let mut error = 0;
    for control in &voice.controls {
        if begin <= control.time && control.time < finish {
            let step = ((control.time - begin) / span.step_size).floor() as usize;
            let lane = voice.lanes.iter().position(|number| *number == control.number).unwrap_or(0);
            let held = found.lanes[lane][step].unwrap_or(control.value);
            error = error.max((control.value - held).abs());
        }
    }
    error
}

/// Whether a CC value the voice sends lies on a slide of the pattern's CC steps, as the slide sends it.
fn on_a_slide(controls: &ControlSteps, sent: &PlacedControl, step_size: Rational) -> bool {
    let PlacedControl { lane, place, value } = *sent;
    let first = place.floor() as usize;
    let holds =
        |step: usize| controls[step].as_ref().is_some_and(|step| step.values[lane].is_some());
    let Some(start) = (0..=first).rev().find(|step| holds(*step)) else {
        return false;
    };
    if !controls[start].as_ref().is_some_and(|step| step.slide) {
        return false;
    }
    let Some(end) = (first + 1..controls.len()).find(|step| holds(*step)) else {
        return false;
    };
    let time = (place - Rational::whole(start as i128)) * step_size;
    if !(time / Rational::new(SLIDE_STEP.0, SLIDE_STEP.1)).is_whole() {
        return false;
    }
    let lane_value =
        |step: usize| controls[step].as_ref().and_then(|step| step.values[lane]).unwrap_or(0);
    let slide = Slide {
        start: Rational::ZERO,
        value: lane_value(start),
        end: Rational::whole((end - start) as i128) * step_size,
        target: lane_value(end),
    };
    slide.value_at(time) == value
}

fn leading_ties_cleared(steps: &[Option<Step>]) -> ImportedSteps {
    let mut cleared = steps.to_vec();
    for step in cleared.iter_mut() {
        if *step != Some(Step::Tied) {
            break;
        }
        *step = None;
    }
    cleared
}

fn gate_crosses_a_pass(gated: &[(i64, Rational)], length: i64) -> bool {
    gated.iter().any(|(begin, finish)| {
        *finish > Rational::whole(((begin.div_euclid(length) + 1) * length) as i128)
    })
}

/// The shortest pattern the steps repeat, its CC steps, and how many times it plays: every pass but the first the same
/// steps, the first the same with the ties at its start left empty, and no gate running past a pass's end.
pub(crate) fn repeated_pattern(
    steps: &[Option<Step>],
    gated: &[(i64, Rational)],
    lanes: &[Vec<Option<i64>>],
) -> ((ImportedSteps, ControlSteps), i64) {
    let count = steps.len();
    for length in 1..=count {
        if !count.is_multiple_of(length) || gate_crosses_a_pass(gated, length as i64) {
            continue;
        }
        let passes: Vec<&[Option<Step>]> = steps.chunks(length).collect();
        let controls: Vec<ControlSteps> =
            (0..count).step_by(length).map(|at| pass_controls(lanes, at, length)).collect();
        let pattern = if passes.len() > 1 { passes[1] } else { passes[0] };
        let pattern_controls = if controls.len() > 1 { &controls[1] } else { &controls[0] };
        if passes[1..].iter().all(|each| *each == pattern)
            && passes[0] == leading_ties_cleared(pattern).as_slice()
            && controls.iter().all(|each| each == pattern_controls)
        {
            return ((pattern.to_vec(), pattern_controls.clone()), passes.len() as i64);
        }
    }
    ((steps.to_vec(), pass_controls(lanes, 0, count)), 1)
}
