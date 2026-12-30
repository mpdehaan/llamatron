// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hits of a kit pattern: for each drum sound, a hit or nothing on each step. A sound is told by its General MIDI
//! number, so that a pattern plays the same drums whatever kit its track has.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_midi::{MAX_MIDI_NUMBER, MAX_VELOCITY, MIN_MIDI_NUMBER};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use llamatron_synthesis::constants::file_format::KitVoiceWords;

use crate::constants::problem_keys;
use crate::file::constants::file_format::PatternRowWords;
use crate::objects::pattern::step_checks::taken_step_at;

/// A sound's rows are checked as a drum pattern's are.
const ON_DRUMS: bool = true;

/// How loud a hit plays: at the Default velocity its track inherits, or at a velocity of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitVelocity {
    Default,
    Own(i64),
}

impl HitVelocity {
    /// The velocity the hit plays at, the Default velocity given for a hit with none of its own.
    pub fn or_default(self, default: i64) -> i64 {
        match self {
            HitVelocity::Default => default,
            HitVelocity::Own(velocity) => velocity,
        }
    }

    /// The velocity as a file writes it in the drum's place: `true` for the Default velocity, else its number.
    fn to_data(self) -> Data {
        match self {
            HitVelocity::Default => Data::Bool(true),
            HitVelocity::Own(velocity) => Data::whole(velocity),
        }
    }
}

/// One hit: its velocity, whether it is accented, and its chance of playing in percent, or None for always.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitHit {
    pub velocity: HitVelocity,
    pub accent: bool,
    pub chance: Option<i64>,
}

/// A hit put where none was: at the Default velocity, unaccented, always playing.
pub const NEW_HIT: KitHit = KitHit { velocity: HitVelocity::Default, accent: false, chance: None };

/// How hard a hit is, by the third of the velocities its own is in, softest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitStrength {
    Soft,
    Medium,
    Hard,
}

/// Every strength, softest first, a third of the velocities each.
const STRENGTHS: [HitStrength; 3] = [HitStrength::Soft, HitStrength::Medium, HitStrength::Hard];

impl KitHit {
    /// How hard the hit is, by the third of the velocities its own is in; hard for a hit at the Default velocity,
    /// whose lane's "?" tells it apart.
    pub fn strength(self) -> HitStrength {
        let HitVelocity::Own(velocity) = self.velocity else { return HitStrength::Hard };
        let thirds = STRENGTHS.len() as i64;
        let place = (velocity * thirds / (MAX_VELOCITY + 1)).clamp(0, thirds - 1);
        STRENGTHS[place as usize]
    }

    /// The hit's value on a row, as a step stores it; none where the hit has none of its own.
    pub(crate) fn row_value(self, row: &str) -> Option<Data> {
        match (row, self.velocity) {
            (PatternRowWords::VELOCITY, HitVelocity::Own(velocity)) => Some(Data::whole(velocity)),
            (PatternRowWords::ACCENT, _) => Some(Data::Bool(self.accent)),
            (PatternRowWords::PROBABILITY, _) => self.chance.map(Data::whole),
            _ => None,
        }
    }

    /// The hit with another value on a row, or with none of its own there.
    pub(crate) fn with_row_value(self, row: &str, value: Option<&Data>) -> KitHit {
        let number = value.and_then(Data::as_i64);
        match row {
            PatternRowWords::VELOCITY => {
                KitHit { velocity: number.map_or(HitVelocity::Default, HitVelocity::Own), ..self }
            }
            PatternRowWords::ACCENT => KitHit { accent: value.is_some_and(Data::is_true), ..self },
            PatternRowWords::PROBABILITY => KitHit { chance: number, ..self },
            _ => self,
        }
    }
}

/// One sound's hits, a step each.
#[derive(Clone, Debug, PartialEq)]
struct SoundHits {
    sound: i64,
    steps: Vec<Option<KitHit>>,
}

/// Every sound's hits, in the order the sounds were first hit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KitHits {
    sounds: Vec<SoundHits>,
}

/// A row of a sound's steps from a file, each value as its row takes it, or None where the file leaves the row out.
fn taken_row(
    voice: &Data,
    row: &str,
    step_count: usize,
) -> Result<Option<Vec<Data>>, NearestValueError> {
    let Some(values) = voice.get(row).filter(|values| !values.is_null()) else {
        return Ok(None);
    };
    let Some(steps) = values.as_list() else {
        let words = [
            (problem_keys::ROW, row.into()),
            (fill::STEPS, (step_count as i64).into()),
            (fill::VALUE, values.into()),
        ];
        return Err(NearestValueError::new(named(errors::ERR_ROW_WRONG_LENGTH, &words)));
    };
    Ok(Some((0..step_count).map(|step| taken_step_at(row, steps, step, ON_DRUMS)).collect()))
}

fn value_at(row: Option<&[Data]>, step: usize) -> Option<&Data> {
    row?.get(step).filter(|value| !value.is_null())
}

fn sound_of(voice: &Data) -> Result<i64, NearestValueError> {
    let sound = voice.get(KitVoiceWords::SOUND).and_then(Data::as_i64);
    let sound = sound.filter(|sound| (MIN_MIDI_NUMBER..=MAX_MIDI_NUMBER).contains(sound));
    sound.ok_or_else(|| {
        let words = [(fill::DATA, voice.into())];
        NearestValueError::new(named(errors::ERR_KIT_VOICE_EXPECTED, &words))
    })
}

impl SoundHits {
    fn from_data(voice: &Data, step_count: usize) -> Result<SoundHits, NearestValueError> {
        let sound = sound_of(voice)?;
        let written = voice.get(PatternRowWords::VELOCITY).and_then(Data::as_list);
        let velocities = taken_row(voice, PatternRowWords::VELOCITY, step_count)?;
        let accents = taken_row(voice, PatternRowWords::ACCENT, step_count)?;
        let chances = taken_row(voice, PatternRowWords::PROBABILITY, step_count)?;
        let velocity = |step: usize| {
            if value_at(written, step).is_some_and(Data::is_true) {
                return Some(HitVelocity::Default);
            }
            value_at(velocities.as_deref(), step)?.as_i64().map(HitVelocity::Own)
        };
        let hit = |step: usize| {
            let velocity = velocity(step)?;
            Some(KitHit {
                velocity,
                accent: value_at(accents.as_deref(), step).is_some_and(Data::is_true),
                chance: value_at(chances.as_deref(), step).and_then(Data::as_i64),
            })
        };
        let steps = (0..step_count).map(hit).collect();
        Ok(SoundHits { sound, steps })
    }

    fn has_hits(&self) -> bool {
        self.steps.iter().any(Option::is_some)
    }

    fn row(&self, value: impl Fn(&KitHit) -> Data, blank: &Data) -> Data {
        let mut row = Vec::with_capacity(self.steps.len());
        for hit in &self.steps {
            row.push(hit.as_ref().map_or(blank.clone(), &value));
        }
        Data::List(row)
    }

    fn to_data(&self) -> Data {
        let velocities = self.row(|hit| hit.velocity.to_data(), &Data::Null);
        let mut pairs = vec![
            (KitVoiceWords::SOUND, Data::whole(self.sound)),
            (PatternRowWords::VELOCITY, velocities),
        ];
        let hits = || self.steps.iter().flatten();
        if hits().any(|hit| hit.accent) {
            let accents = self.row(|hit| Data::Bool(hit.accent), &Data::Bool(false));
            pairs.push((PatternRowWords::ACCENT, accents));
        }
        if hits().any(|hit| hit.chance.is_some()) {
            let chance = |hit: &KitHit| hit.chance.map_or(Data::Null, Data::whole);
            let chances = self.row(chance, &Data::Null);
            pairs.push((PatternRowWords::PROBABILITY, chances));
        }
        Data::map_of(pairs)
    }
}

impl KitHits {
    /// The hits a file writes, every list as long as the pattern.
    pub(crate) fn from_data(
        voices: Option<&Data>,
        step_count: usize,
    ) -> Result<KitHits, NearestValueError> {
        let listed = voices.and_then(Data::as_list).unwrap_or(&[]);
        let mut sounds = Vec::with_capacity(listed.len());
        for voice in listed {
            sounds.push(SoundHits::from_data(voice, step_count)?);
        }
        Ok(KitHits { sounds })
    }

    /// The sounds that have a hit, as a file writes them, or None where none has.
    pub(crate) fn to_data(&self) -> Option<Data> {
        let hit = self.sounds.iter().filter(|sound| sound.has_hits());
        let voices: Vec<Data> = hit.map(SoundHits::to_data).collect();
        (!voices.is_empty()).then_some(Data::List(voices))
    }

    /// The sounds that have a hit, by their numbers.
    pub fn sounds(&self) -> Vec<i64> {
        let hit = self.sounds.iter().filter(|sound| sound.has_hits());
        hit.map(|sound| sound.sound).collect()
    }

    pub fn at(&self, sound: i64, step: usize) -> Option<KitHit> {
        let held = self.sounds.iter().find(|held| held.sound == sound)?;
        held.steps.get(step).copied().flatten()
    }

    /// Every hit of a step, with its sound.
    pub fn on_step(&self, step: usize) -> Vec<(i64, KitHit)> {
        let mut hits = Vec::new();
        for held in &self.sounds {
            if let Some(hit) = held.steps.get(step).copied().flatten() {
                hits.push((held.sound, hit));
            }
        }
        hits
    }

    /// Put a hit on a step of a pattern of so many steps, or take it out with None.
    pub(super) fn set(&mut self, place: HitPlace, hit: Option<KitHit>) {
        let found = self.sounds.iter().position(|held| held.sound == place.sound);
        let index = found.unwrap_or_else(|| {
            self.sounds.push(SoundHits { sound: place.sound, steps: vec![None; place.step_count] });
            self.sounds.len() - 1
        });
        self.sounds[index].steps[place.step] = hit;
    }

    pub(super) fn clear_step(&mut self, step: usize) {
        for held in &mut self.sounds {
            held.steps[step] = None;
        }
    }

    pub(super) fn set_steps(&mut self, step_count: usize) {
        for held in &mut self.sounds {
            held.steps.resize(step_count, None);
        }
    }

    pub(super) fn insert_step(&mut self, step: usize) {
        for held in &mut self.sounds {
            held.steps.insert(step, None);
        }
    }

    pub(super) fn remove_step(&mut self, step: usize) {
        for held in &mut self.sounds {
            held.steps.remove(step);
        }
    }

    pub(super) fn take_steps(&mut self, order: &[usize]) {
        for held in &mut self.sounds {
            held.steps = order.iter().map(|step| held.steps[*step]).collect();
        }
    }
}

/// A step of a sound, in a pattern of so many steps.
#[derive(Clone, Copy)]
pub(super) struct HitPlace {
    pub(super) sound: i64,
    pub(super) step: usize,
    pub(super) step_count: usize,
}

#[cfg(test)]
mod tests {
    use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};

    use super::*;

    fn strength_at(velocity: i64) -> HitStrength {
        KitHit { velocity: HitVelocity::Own(velocity), ..NEW_HIT }.strength()
    }

    #[test]
    fn a_hit_in_the_lowest_third_of_the_velocities_is_soft() {
        let top_of_soft = 42;
        assert_eq!(strength_at(MIN_VELOCITY), HitStrength::Soft);
        assert_eq!(strength_at(top_of_soft), HitStrength::Soft);
    }

    #[test]
    fn a_hit_in_the_middle_third_of_the_velocities_is_medium() {
        let (bottom_of_medium, top_of_medium) = (43, 85);
        assert_eq!(strength_at(bottom_of_medium), HitStrength::Medium);
        assert_eq!(strength_at(top_of_medium), HitStrength::Medium);
    }

    #[test]
    fn a_hit_in_the_highest_third_of_the_velocities_is_hard() {
        let bottom_of_hard = 86;
        assert_eq!(strength_at(bottom_of_hard), HitStrength::Hard);
        assert_eq!(strength_at(MAX_VELOCITY), HitStrength::Hard);
    }

    #[test]
    fn a_hit_at_the_default_velocity_is_hard() {
        assert_eq!(NEW_HIT.strength(), HitStrength::Hard);
    }
}
