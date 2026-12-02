// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drifts as the song plays: one process for each
//! drift for the whole song, which every clip naming it in its chains hears. A drift's clock runs from the top of the song
//! or its run, triggering every so often, a bar unless set; at each trigger it picks new amounts and holds them until the
//! next. Its position between its versions A and B moves a step a trigger in its direction: numbers are blended between A's
//! and B's by the position, and a scale or root is B's with a chance equal to the position. What a trigger picks is worked
//! out once and cached, so every clip hears the same drift.

use std::collections::HashMap;

use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::file::data::Data;
use llamatron_model::schema::validation::{time_length, TimeLength};
use llamatron_names::{file_format, generator_names, name_templates};

/// The steps a drift takes from A to B where it names none; a pendulum's swing there and back, two lengths; and a
/// chance's hundred percent.
const DEFAULT_STEPS_TO_B: i128 = 16;
const THERE_AND_BACK: i128 = 2;
const CHANCE_PERCENT: f64 = 100.0;
/// The two ways a brownian drift steps at a trigger.
const STEP_TOWARD_A: i64 = -1;
const STEP_TOWARD_B: i64 = 1;

/// What the drifts a clip hears do to one step: added to its velocity, its probability and its degree, and the scale and
/// root that take the clip's place, or None.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepEffects {
    pub velocity: i64,
    pub probability: i64,
    pub degree: i64,
    pub scale: Option<String>,
    pub root: Option<String>,
}

/// What one drift picked at one trigger: its blended numbers, its degree's random part, and its scale and root overrides.
struct Trigger {
    velocity: i64,
    probability: i64,
    degree: i64,
    random_degree: i64,
    scale: Option<String>,
    root: Option<String>,
}

/// A drifting number as its two versions write it, A's and B's.
#[derive(Clone, Copy)]
struct Versions {
    a: i128,
    b: i128,
}

impl Versions {
    /// The number at a position from A toward B.
    fn blended(self, position: Rational) -> i64 {
        let from_a = Rational::whole(self.b - self.a) * position;
        (Rational::whole(self.a) + from_a).round() as i64
    }
}

/// A scale or a root as a drift's two versions write it, either or both unwritten.
struct Overrides {
    a: Option<String>,
    b: Option<String>,
}

/// How a drift moves between A and B from trigger to trigger.
enum DriftPath {
    Forward,
    Loop,
    Pendulum,
    Brownian,
}

impl DriftPath {
    /// The path a drift's Direction names; any word that is none of the others is brownian.
    fn named(direction: &str) -> DriftPath {
        match direction {
            file_format::Direction::FORWARD => DriftPath::Forward,
            file_format::DriftDirection::LOOP => DriftPath::Loop,
            file_format::Direction::PENDULUM => DriftPath::Pendulum,
            _ => DriftPath::Brownian,
        }
    }
}

/// A drift's settings as a set writes them, or none for a drift the set does not hold.
#[derive(Clone, Copy)]
struct DriftWritten<'d> {
    settings: Option<&'d Data>,
    bar: Rational,
}

impl DriftWritten<'_> {
    fn written(&self, setting: &str) -> Option<&Data> {
        let value = self.settings?.get(setting)?;
        (!value.is_null()).then_some(value)
    }

    /// How long one of the drift's triggers lasts, a bar where it says nothing.
    fn every(&self) -> Rational {
        let every = self.written(generator_names::EVERY);
        match every.and_then(|every| time_length(every).ok()) {
            Some(TimeLength::Bars(count)) => self.bar * Rational::whole(count as i128),
            Some(TimeLength::Length(length)) => length,
            None => self.bar,
        }
    }

    fn steps_to_b(&self) -> i128 {
        let steps = self.written(generator_names::STEPS_TO_B);
        let steps = steps.and_then(Data::as_whole);
        steps
            .filter(|steps| *steps != 0)
            .unwrap_or(DEFAULT_STEPS_TO_B)
    }

    fn path(&self) -> DriftPath {
        match self.written(file_format::ClipSlotSetting::DIRECTION) {
            Some(direction) => DriftPath::named(&direction.as_written()),
            None => DriftPath::Forward,
        }
    }

    fn version(&self, letter: &str, value: &str) -> Option<&Data> {
        self.written(&format!("{letter}_{value}"))
    }

    /// A drifting number's two versions, nothing where one is not written.
    fn versions(&self, value: &str) -> Versions {
        let a = self.version(file_format::DriftVersion::A, value);
        let b = self.version(file_format::DriftVersion::B, value);
        Versions {
            a: a.and_then(Data::as_whole).unwrap_or(0),
            b: b.and_then(Data::as_whole).unwrap_or(0),
        }
    }

    /// A scale's or a root's two versions.
    fn overrides(&self, value: &str) -> Overrides {
        let a = self.version(file_format::DriftVersion::A, value);
        let b = self.version(file_format::DriftVersion::B, value);
        Overrides {
            a: a.map(Data::as_written),
            b: b.map(Data::as_written),
        }
    }
}

/// One drift as the song plays: its settings, read once, its draws, and what each trigger so far picked.
struct Drift {
    every: Rational,
    steps_to_b: i128,
    path: DriftPath,
    velocity: Versions,
    probability: Versions,
    degree: Versions,
    degree_random: Versions,
    scale_chance: Versions,
    root_chance: Versions,
    scale: Overrides,
    root: Overrides,
    chooser: MersenneTwister,
    /// A brownian drift's place at each trigger so far.
    walk: Vec<i64>,
    triggers: HashMap<i128, Trigger>,
}

impl Drift {
    /// A drift from its settings, which draws from its own seed, the song's and its name.
    fn of(written: DriftWritten<'_>, name: &str, seed: Option<i64>) -> Drift {
        let chooser = match seed {
            Some(seed) => {
                let text = name_templates::drift_seed(&seed.to_string(), name);
                MersenneTwister::new(Seed::Text(&text))
            }
            None => MersenneTwister::unseeded(),
        };
        Drift {
            every: written.every(),
            steps_to_b: written.steps_to_b(),
            path: written.path(),
            velocity: written.versions(file_format::DriftValue::VELOCITY),
            probability: written.versions(file_format::DriftValue::PROBABILITY),
            degree: written.versions(file_format::DriftValue::DEGREE),
            degree_random: written.versions(file_format::DriftValue::DEGREE_RANDOM),
            scale_chance: written.versions(file_format::DriftValue::SCALE_PROBABILITY),
            root_chance: written.versions(file_format::DriftValue::ROOT_PROBABILITY),
            scale: written.overrides(file_format::SongSetting::SCALE),
            root: written.overrides(file_format::ScaleSetting::ROOT),
            chooser,
            walk: vec![0],
            triggers: HashMap::new(),
        }
    }

    /// What the drift picked at a trigger, picked the first time it is asked.
    fn picked(&mut self, trigger: i128) -> &Trigger {
        if !self.triggers.contains_key(&trigger) {
            let picked = self.pick(trigger);
            self.triggers.insert(trigger, picked);
        }
        &self.triggers[&trigger]
    }

    /// How far the drift is from A toward B at a trigger, by its direction.
    fn position(&mut self, trigger: i128) -> Rational {
        let steps = self.steps_to_b;
        let place = match self.path {
            DriftPath::Forward => trigger.min(steps),
            DriftPath::Loop => trigger.rem_euclid(steps + 1),
            DriftPath::Pendulum => {
                let place = trigger.rem_euclid(THERE_AND_BACK * steps);
                if place > steps {
                    THERE_AND_BACK * steps - place
                } else {
                    place
                }
            }
            DriftPath::Brownian => self.walked(trigger),
        };
        Rational::new(place, steps)
    }

    /// A brownian drift's place at a trigger: a step up or down from the one before, held between A and B.
    fn walked(&mut self, trigger: i128) -> i128 {
        while self.walk.len() as i128 <= trigger {
            let step = *self.chooser.choice(&[STEP_TOWARD_A, STEP_TOWARD_B]);
            let last = *self.walk.last().unwrap_or(&0);
            self.walk
                .push((last + step).clamp(0, self.steps_to_b as i64));
        }
        self.walk[trigger.max(0) as usize] as i128
    }

    /// What a trigger picks, its draws in this order: its place, its degree's random part, its scale and its root.
    fn pick(&mut self, trigger: i128) -> Trigger {
        let position = self.position(trigger);
        let spread = self.degree_random.blended(position);
        let random_degree = if spread != 0 {
            self.chooser.randint(-spread as i128, spread as i128) as i64
        } else {
            0
        };
        let scale_chance = self.scale_chance.blended(position);
        let scale = overridden(&mut self.chooser, &self.scale, scale_chance, position);
        let root_chance = self.root_chance.blended(position);
        let root = overridden(&mut self.chooser, &self.root, root_chance, position);
        Trigger {
            velocity: self.velocity.blended(position),
            probability: self.probability.blended(position),
            degree: self.degree.blended(position),
            random_degree,
            scale,
            root,
        }
    }
}

/// The scale or root a trigger overrides with, or None: B's with a chance of the position, else A's, and only with the
/// override's chance. An override neither version writes draws nothing, and one whose choice is unwritten draws once.
fn overridden(
    chooser: &mut MersenneTwister,
    versions: &Overrides,
    chance: i64,
    position: Rational,
) -> Option<String> {
    if versions.a.is_none() && versions.b.is_none() {
        return None;
    }
    let mut choice = versions.a.as_ref();
    if Rational::from_float(chooser.random()) < position {
        choice = versions.b.as_ref();
    }
    let choice = choice?;
    if chooser.random() * CHANCE_PERCENT >= chance as f64 {
        return None;
    }
    Some(choice.clone())
}

/// Every drift of a song as it plays, worked out a trigger at a time and remembered.
pub struct DriftPlay {
    seed: Option<i64>,
    bar: Rational,
    settings: HashMap<String, Data>,
    /// The drifts heard so far, each read from its settings the first time a clip hears it.
    drifts: HashMap<String, Drift>,
}

impl DriftPlay {
    pub fn new(seed: Option<i64>, bar: Rational, settings: HashMap<String, Data>) -> DriftPlay {
        DriftPlay {
            seed,
            bar,
            settings,
            drifts: HashMap::new(),
        }
    }

    /// A drift's settings as the set writes them, or none for a drift the set does not hold.
    fn written(&self, name: &str) -> DriftWritten<'_> {
        DriftWritten {
            settings: self.settings.get(name),
            bar: self.bar,
        }
    }

    /// How long one of a drift's triggers lasts.
    pub fn every(&self, name: &str) -> Rational {
        match self.drifts.get(name) {
            Some(drift) => drift.every,
            None => self.written(name).every(),
        }
    }

    /// A drift by its name, read from its settings the first time it is asked for.
    fn drift(&mut self, name: &str) -> Option<&mut Drift> {
        if !self.drifts.contains_key(name) {
            let drift = Drift::of(self.written(name), name, self.seed);
            self.drifts.insert(name.to_string(), drift);
        }
        self.drifts.get_mut(name)
    }

    /// What the drifts named do to a step at a song time, their numbers added and the last one's overrides winning; origins
    /// gives where each drift's clock starts.
    pub fn effects(
        &mut self,
        names: &[String],
        time: Rational,
        origins: &[(String, Rational)],
    ) -> StepEffects {
        let mut effects = StepEffects::default();
        for name in names {
            let origin = origins.iter().find(|(found, _)| found == name);
            let origin = origin.map(|(_, origin)| *origin).unwrap_or(Rational::ZERO);
            let Some(drift) = self.drift(name) else {
                continue;
            };
            let trigger = ((time - origin) / drift.every).floor();
            let picked = drift.picked(trigger);
            effects.velocity += picked.velocity;
            effects.probability += picked.probability;
            effects.degree += picked.degree + picked.random_degree;
            if picked.scale.is_some() {
                effects.scale.clone_from(&picked.scale);
            }
            if picked.root.is_some() {
                effects.root.clone_from(&picked.root);
            }
        }
        effects
    }
}
