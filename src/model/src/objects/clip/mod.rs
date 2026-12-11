// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip as a set stores it: what a track plays in a scene, its settings each through a getter named for it, which
//! gives its default where the file leaves it out, and a setter `set_` and its name, which runs the setting's own
//! check and refuses a bad value with its text (rules OB2, OB3). Only this file knows the file's names for its
//! settings (OB8).

pub mod constants;
pub mod rows;

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::value::ValueAccess;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::file::constants::file_format::{
    ClipSlotSetting, RampPart, RampWay, Section, Shape, ShapePart, TrackSetting, VelocitySetting,
};
use crate::objects::built_ins::{built_in_of, with_built_in};
use crate::objects::generators::GeneratorSettings;
use crate::objects::holder::{in_table, passed_over, Holder};
use crate::objects::rename::Rename;
use crate::objects::song::built_ins_passed_over;
use crate::objects::track::Track;
use crate::schema::tables::defaults::{self, DEFAULT_MORPH_STYLE};
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;
use crate::schema::tables::settings::{Described, CLIP_SLOT, TEXT_DESCRIBED};
use crate::schema::validation::{number, time_length, Context, InvalidValue, TimeLength};

/// The fewest repeats a morph needs: its first pass all the clip's own pattern and its last all the target.
pub const MIN_MORPH_REPEAT: i64 = 2;

/// Refuse a morph without both its settings, or without enough repeats to go from the pattern to its target.
fn checked_morph(settings: &Holder) -> Result<(), InvalidValue> {
    if has_half_a_morph(settings) {
        return Err(InvalidValue::new(errors::ERR_MORPH_NEEDS_BOTH.to_string()));
    }
    if morphs_too_soon(settings) {
        return Err(InvalidValue::new(named(
            errors::ERR_MORPH_TOO_FEW_REPEATS,
            &[(fill::LOWEST, MIN_MORPH_REPEAT.into())],
        )));
    }
    Ok(())
}

/// Whether a clip names a pattern to morph into without a style, or a style without the pattern.
fn has_half_a_morph(settings: &Holder) -> bool {
    is_written(settings, ClipSlotSetting::MORPH_TO)
        != is_written(settings, ClipSlotSetting::MORPH_STYLE)
}

/// Whether a clip morphs over fewer repeats than a morph needs.
fn morphs_too_soon(settings: &Holder) -> bool {
    let repeat = settings
        .get(ClipSlotSetting::REPEAT)
        .and_then(Data::as_whole)
        .map_or(defaults::DEFAULT_REPEAT, |repeat| repeat as i64);
    is_written(settings, ClipSlotSetting::MORPH_TO) && repeat < MIN_MORPH_REPEAT
}

fn is_written(settings: &Holder, name: &str) -> bool {
    settings.get(name).is_some_and(|value| !value.is_null())
}

/// A clip's settings read from a file, the settings of a morph that cannot play left out to play their defaults: half a
/// morph's two, and a morph's with its Repeat where the repeats are too few.
fn leave_out_unplayable_morph(settings: &mut Holder) {
    let morph = [ClipSlotSetting::MORPH_TO, ClipSlotSetting::MORPH_STYLE];
    let left_out: &[&str] = if has_half_a_morph(settings) {
        &morph
    } else if morphs_too_soon(settings) {
        &[ClipSlotSetting::MORPH_TO, ClipSlotSetting::MORPH_STYLE, ClipSlotSetting::REPEAT]
    } else {
        &[]
    };
    for name in left_out {
        settings.put(name, None);
    }
}

/// What a track plays in a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipSlot {
    settings: Holder,
}

impl ClipSlot {
    pub fn from_data(
        data: &Data,
        names: &dyn Context,
        track: &str,
    ) -> Result<ClipSlot, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_CLIP_SLOT_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let mut data = built_ins_passed_over(
            &passed_over(data, &|name| {
                in_table(CLIP_SLOT, name) || name == ClipSlotSetting::PATTERN
            }),
            ClipSlotSetting::BUILT_IN,
        );
        // One pattern, as a file names it, is read as a list of one.
        if let Some(pattern) = data.get(ClipSlotSetting::PATTERN).cloned() {
            if data.get(ClipSlotSetting::PATTERNS).is_some() {
                return Err(InvalidValue::new(errors::ERR_PATTERN_AND_PATTERNS.to_string()));
            }
            data = Data::Map(
                data.as_map()
                    .unwrap_or(&[])
                    .iter()
                    .map(|(key, value)| {
                        if key.as_str() == Some(ClipSlotSetting::PATTERN) {
                            (
                                Data::text(ClipSlotSetting::PATTERNS),
                                Data::List(vec![pattern.clone()]),
                            )
                        } else {
                            (key.clone(), value.clone())
                        }
                    })
                    .collect(),
            );
        }
        let mut settings = Holder::read(CLIP_SLOT, &data, Some(names), &[]);
        if settings.get(ClipSlotSetting::GRAB_TRACK).and_then(Data::as_str) == Some(track) {
            settings.put(ClipSlotSetting::GRAB_TRACK, None);
        }
        if settings.get(ClipSlotSetting::PATTERNS).is_none() {
            return Err(InvalidValue::new(errors::ERR_NEEDS_PATTERN.to_string()));
        }
        leave_out_unplayable_morph(&mut settings);
        Ok(ClipSlot { settings })
    }

    fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    /// The clip as a file holds it: one pattern named as pattern, several listed as patterns.
    pub fn to_data(&self) -> Data {
        let pairs = self
            .settings
            .written_without(&self.names_at_default())
            .into_iter()
            .map(|(key, value)| match (&value, key.as_str()) {
                (Data::List(items), Some(ClipSlotSetting::PATTERNS)) if items.len() == 1 => {
                    (Data::text(ClipSlotSetting::PATTERN), items[0].clone())
                }
                _ => (key, value),
            })
            .collect();
        Data::Map(pairs)
    }
}

impl ClipSlot {
    /// A new clip playing one pattern once.
    pub fn playing(pattern: &str) -> ClipSlot {
        let mut settings = Holder::empty(CLIP_SLOT);
        let patterns = Data::List(vec![Data::text(pattern)]);
        settings.put(ClipSlotSetting::PATTERNS, Some(patterns));
        ClipSlot { settings }
    }

    /// Plays other patterns in place of its own, each its new name; the pattern it morphs into stays.
    pub fn play_renamed_patterns(&mut self, renamed: &dyn Fn(&str) -> String) {
        let Some(Data::List(names)) = self.settings.value_mut(ClipSlotSetting::PATTERNS) else {
            return;
        };
        for name in names.iter_mut() {
            if let Some(held) = name.as_str() {
                *name = Data::text(&renamed(held));
            }
        }
    }

    pub fn pattern_names(&self) -> Vec<String> {
        self.stored_value(ClipSlotSetting::PATTERNS)
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .map(Data::as_written)
            .collect()
    }

    pub fn first_pattern_name(&self) -> String {
        self.pattern_names().into_iter().next().unwrap_or_default()
    }

    /// The built-in generators the clip plays through on its track, in the order their tabs run, each its kind and
    /// its settings: of each kind the clip's own where it is switched on, otherwise the track's where that is.
    pub fn built_ins_played(&self, track: &Track) -> Vec<(&'static str, GeneratorSettings)> {
        let mut kinds: Vec<_> =
            GENERATOR_REGISTRY.iter().filter(|entry| entry.built_in_place.is_some()).collect();
        kinds.sort_by_key(|entry| entry.built_in_place);
        kinds.into_iter().filter_map(|entry| self.built_in_played(track, entry.name)).collect()
    }

    /// The clip's own built-in generator of a kind where it is switched on, otherwise its track's where that is.
    fn built_in_played(
        &self,
        track: &Track,
        kind: &'static str,
    ) -> Option<(&'static str, GeneratorSettings)> {
        let own = self.built_in(kind).filter(GeneratorSettings::is_switched_on);
        let played =
            own.or_else(|| track.built_in(kind).filter(GeneratorSettings::is_switched_on))?;
        Some((kind, played))
    }

    /// The clip's own name, else its one pattern's, else its first pattern's with a count of the others.
    pub fn display_name(&self) -> String {
        if let Some(name) = self
            .stored_value(ClipSlotSetting::NAME)
            .and_then(Data::as_text)
            .filter(|name| !name.is_empty())
        {
            return name;
        }
        let names = self.pattern_names();
        if names.len() == 1 {
            return names[0].clone();
        }
        named(
            llamatron_strings::marks::MSG_CLIP_PATTERNS_COUNTED,
            &[
                (fill::NAME, names[0].as_str().into()),
                (fill::MORE, ((names.len() - 1) as i64).into()),
            ],
        )
    }

    pub fn loops(&self) -> bool {
        self.stored_value(ClipSlotSetting::LOOP).is_some_and(Data::is_truthy)
    }

    pub fn repeat(&self) -> i64 {
        self.settings.whole_or(ClipSlotSetting::REPEAT, defaults::DEFAULT_REPEAT)
    }

    pub fn direction(&self) -> Option<String> {
        self.stored_value(ClipSlotSetting::DIRECTION).and_then(Data::as_text)
    }

    pub fn scale_name(&self) -> Option<String> {
        self.stored_value(ClipSlotSetting::SCALE).and_then(Data::as_text)
    }

    pub fn pattern_order(&self) -> Option<String> {
        self.stored_value(ClipSlotSetting::PATTERN_ORDER)
            .and_then(Data::as_text)
            .filter(|order| !order.is_empty())
    }
}

/// A length as the file holds it: a whole count of bars as a number, any other length as written.
fn length_data(length: &str) -> Data {
    length.parse::<i64>().map_or_else(|_| Data::text(length), Data::whole)
}

impl ClipSlot {
    fn text(&self, name: &str) -> Option<String> {
        self.stored_value(name).and_then(Data::as_text)
    }

    fn whole(&self, name: &str) -> Option<i64> {
        self.stored_value(name).and_then(Data::as_i64)
    }

    fn rational(&self, name: &str) -> Option<Rational> {
        self.stored_value(name).and_then(|value| number(value).ok())
    }

    fn names(&self, name: &str) -> Option<Vec<String>> {
        let names: Vec<String> = self
            .stored_value(name)
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .map(Data::as_written)
            .collect();
        Some(names).filter(|names| !names.is_empty())
    }

    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        self.settings.put_checked(name, value).map_err(Refusal::from)
    }

    /// A change to the clip's settings, given back where the clip's morph would no longer hold together.
    fn put_morphing(
        &mut self,
        change: impl FnOnce(&mut ClipSlot) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let before = self.settings.clone();
        let changed =
            change(self).and_then(|()| checked_morph(&self.settings).map_err(Refusal::from));
        if changed.is_err() {
            self.settings = before;
        }
        changed
    }

    /// The clip's own name; None where it takes its pattern's.
    pub fn name(&self) -> Option<String> {
        self.text(ClipSlotSetting::NAME)
    }

    pub fn set_name(&mut self, name: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::NAME, Data::optional_text(name))
    }

    /// The patterns the clip plays, in order; None where it names none.
    pub fn own_patterns(&self) -> Option<Vec<String>> {
        self.names(ClipSlotSetting::PATTERNS)
    }

    /// Refuses to leave the clip with no pattern, as the file reader does.
    pub fn set_patterns(&mut self, patterns: Option<Vec<String>>) -> Result<(), Refusal> {
        if patterns.as_ref().is_none_or(Vec::is_empty) {
            return Err(Refusal::new(errors::ERR_NEEDS_PATTERN.to_string()));
        }
        self.put(ClipSlotSetting::PATTERNS, Data::listed(patterns))
    }

    /// The chains the clip holds, by their names; None where it holds none.
    pub fn own_chains(&self) -> Option<Vec<String>> {
        self.names(ClipSlotSetting::CHAINS)
    }

    pub fn set_chains(&mut self, chains: Option<Vec<String>>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::CHAINS, Data::listed(chains))
    }

    /// Whether the clip holds that it loops; None where the file leaves it out.
    pub fn own_loop(&self) -> Option<bool> {
        match self.stored_value(ClipSlotSetting::LOOP)? {
            Data::Bool(loops) => Some(*loops),
            _ => None,
        }
    }

    pub fn set_loop(&mut self, loops: Option<bool>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::LOOP, loops.map(Data::Bool))
    }

    pub fn set_pattern_order(&mut self, order: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::PATTERN_ORDER, Data::optional_text(order))
    }

    /// How many times the clip holds that it plays; None where the file leaves it out.
    pub fn own_repeat(&self) -> Option<i64> {
        self.whole(ClipSlotSetting::REPEAT)
    }

    /// A clip that no longer repeats cannot morph, so taking its repeat out takes its morph out too; refused where a
    /// morph would be left with too few repeats.
    pub fn set_repeat(&mut self, repeat: Option<i64>) -> Result<(), Refusal> {
        self.put_morphing(|clip| {
            if repeat.is_none() {
                clip.put(ClipSlotSetting::MORPH_TO, None)?;
                clip.put(ClipSlotSetting::MORPH_STYLE, None)?;
            }
            clip.put(ClipSlotSetting::REPEAT, Data::optional_whole(repeat))
        })
    }

    pub fn set_direction(&mut self, direction: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::DIRECTION, Data::optional_text(direction))
    }

    /// The pattern the clip morphs into across its repeats; None where it does not morph.
    pub fn morph_to(&self) -> Option<String> {
        self.text(ClipSlotSetting::MORPH_TO)
    }

    /// The morph's target and direction go together: setting a target keeps the clip's direction, or takes the
    /// default, and taking it out takes the direction out too; refused where the clip repeats too few times.
    pub fn set_morph_to(&mut self, pattern: Option<String>) -> Result<(), Refusal> {
        let direction =
            pattern.as_ref().map(|_| self.morph_style().unwrap_or(DEFAULT_MORPH_STYLE.to_string()));
        self.put_morphing(|clip| {
            clip.put(ClipSlotSetting::MORPH_TO, Data::optional_text(pattern))?;
            clip.put(ClipSlotSetting::MORPH_STYLE, Data::optional_text(direction))
        })
    }

    /// How the clip morphs into its target; None where it does not morph.
    pub fn morph_style(&self) -> Option<String> {
        self.text(ClipSlotSetting::MORPH_STYLE)
    }

    /// Refused where it would leave a morph's target without a direction, or a direction without a target.
    pub fn set_morph_style(&mut self, style: Option<String>) -> Result<(), Refusal> {
        self.put_morphing(|clip| clip.put(ClipSlotSetting::MORPH_STYLE, Data::optional_text(style)))
    }

    /// The track whose last note the clip's Grab plays; None where it grabs none.
    pub fn grab_track(&self) -> Option<String> {
        self.text(ClipSlotSetting::GRAB_TRACK)
    }

    pub fn set_grab_track(&mut self, track: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::GRAB_TRACK, Data::optional_text(track))
    }

    /// What the clip does when it ends; None where it does what the set says.
    pub fn follow_action(&self) -> Option<String> {
        self.text(ClipSlotSetting::FOLLOW_ACTION)
    }

    pub fn set_follow_action(&mut self, action: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::FOLLOW_ACTION, Data::optional_text(action))
    }

    pub fn set_scale(&mut self, scale: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::SCALE, Data::optional_text(scale))
    }

    /// Takes a generator or a chain out of the clip's chains.
    pub(crate) fn forget_generator(&mut self, name: &str) {
        self.settings.forget_listed(ClipSlotSetting::CHAINS, name);
    }

    /// Stops grabbing from a track that goes.
    pub(crate) fn forget_grab(&mut self, track: &str) {
        self.settings.forget_name(ClipSlotSetting::GRAB_TRACK, track);
    }

    /// Follows a rename through the clip: its patterns and the one it morphs into, the track it grabs, its scale, its
    /// chains, and, for a track renamed, its built-in generators.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        if rename.is_in(Section::PATTERNS) {
            for name in
                [ClipSlotSetting::PATTERN, ClipSlotSetting::PATTERNS, ClipSlotSetting::MORPH_TO]
            {
                self.settings.follow_rename(name, rename);
            }
        }
        if rename.is_in(Section::SCALES) {
            self.settings.follow_rename(ClipSlotSetting::SCALE, rename);
        }
        if rename.is_of_generators() {
            self.settings.follow_rename(ClipSlotSetting::CHAINS, rename);
        }
        if rename.is_in(Section::TRACKS) {
            self.settings.follow_rename(ClipSlotSetting::GRAB_TRACK, rename);
            if let Some(built_ins) = self.settings.value_mut(ClipSlotSetting::BUILT_IN) {
                rename.follow_in_built_ins(built_ins);
            }
        }
    }

    /// Whether the clip plays a pattern, by its name: one of its own, or the one it morphs into.
    pub fn plays_pattern(&self, name: &str) -> bool {
        let own = self.pattern_names().iter().any(|pattern| pattern == name);
        own || self.morph_to().as_deref() == Some(name)
    }

    /// Whether the clip names a track, a scale, a chain or a generator: a track it grabs, the scale it plays in, a
    /// chain or a generator in its chains.
    pub fn names_track(&self, name: &str) -> bool {
        self.grab_track().as_deref() == Some(name)
    }

    pub fn names_scale(&self, name: &str) -> bool {
        self.scale_name().as_deref() == Some(name)
    }

    pub fn names_in_chains(&self, name: &str) -> bool {
        self.own_chains().unwrap_or_default().iter().any(|chain| chain == name)
    }

    /// The settings of the generator of a kind built into the clip; None where the clip builds in none.
    pub fn built_in(&self, kind: &str) -> Option<GeneratorSettings> {
        built_in_of(self.stored_value(ClipSlotSetting::BUILT_IN), kind)
    }

    /// Stores the settings of the generator of a kind built into the clip, or takes it out with None.
    pub fn set_built_in(
        &mut self,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), Refusal> {
        let built_ins = self.stored_value(ClipSlotSetting::BUILT_IN);
        let changed = with_built_in(built_ins, kind, settings);
        self.put(ClipSlotSetting::BUILT_IN, changed)
    }

    /// The draws the clip starts again when it starts; none where it holds none.
    pub fn draws_reset(&self) -> Vec<String> {
        self.own_draws_reset().unwrap_or_default()
    }

    pub fn own_draws_reset(&self) -> Option<Vec<String>> {
        self.names(ClipSlotSetting::RESET_DRAWS)
    }

    pub fn set_draws_reset(&mut self, draws: Option<Vec<String>>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::RESET_DRAWS, Data::listed(draws))
    }

    pub fn velocity_percent(&self) -> Option<i64> {
        self.whole(TrackSetting::VELOCITY)
    }

    pub fn set_velocity_percent(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(TrackSetting::VELOCITY, Data::optional_whole(value))
    }

    pub fn velocity_in_start(&self) -> Option<i64> {
        self.whole(VelocitySetting::IN_START)
    }

    pub fn set_velocity_in_start(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::IN_START, Data::optional_whole(value))
    }

    pub fn velocity_in_end(&self) -> Option<i64> {
        self.whole(VelocitySetting::IN_END)
    }

    pub fn set_velocity_in_end(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::IN_END, Data::optional_whole(value))
    }

    pub fn velocity_in_over(&self) -> Option<i64> {
        self.whole(VelocitySetting::IN_OVER)
    }

    pub fn set_velocity_in_over(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::IN_OVER, Data::optional_whole(value))
    }

    pub fn velocity_out_start(&self) -> Option<i64> {
        self.whole(VelocitySetting::OUT_START)
    }

    pub fn set_velocity_out_start(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::OUT_START, Data::optional_whole(value))
    }

    pub fn velocity_out_end(&self) -> Option<i64> {
        self.whole(VelocitySetting::OUT_END)
    }

    pub fn set_velocity_out_end(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::OUT_END, Data::optional_whole(value))
    }

    pub fn velocity_out_over(&self) -> Option<i64> {
        self.whole(VelocitySetting::OUT_OVER)
    }

    pub fn set_velocity_out_over(&mut self, value: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::OUT_OVER, Data::optional_whole(value))
    }

    pub fn density_start(&self) -> Option<Rational> {
        self.rational(ClipSlotSetting::DENSITY_START)
    }

    pub fn set_density_start(&mut self, value: Option<Rational>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::DENSITY_START, Data::optional_exact(value))
    }

    pub fn density_end(&self) -> Option<Rational> {
        self.rational(ClipSlotSetting::DENSITY_END)
    }

    pub fn set_density_end(&mut self, value: Option<Rational>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::DENSITY_END, Data::optional_exact(value))
    }

    pub fn articulate_start(&self) -> Option<Rational> {
        self.rational(ClipSlotSetting::ARTICULATE_START)
    }

    pub fn set_articulate_start(&mut self, value: Option<Rational>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::ARTICULATE_START, Data::optional_exact(value))
    }

    pub fn articulate_end(&self) -> Option<Rational> {
        self.rational(ClipSlotSetting::ARTICULATE_END)
    }

    pub fn set_articulate_end(&mut self, value: Option<Rational>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::ARTICULATE_END, Data::optional_exact(value))
    }

    pub fn density_then(&self) -> Option<String> {
        self.text(ClipSlotSetting::DENSITY_THEN).filter(|then| !then.is_empty())
    }

    pub fn set_density_then(&mut self, value: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::DENSITY_THEN, Data::optional_text(value))
    }

    pub fn articulate_then(&self) -> Option<String> {
        self.text(ClipSlotSetting::ARTICULATE_THEN).filter(|then| !then.is_empty())
    }

    pub fn set_articulate_then(&mut self, value: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::ARTICULATE_THEN, Data::optional_text(value))
    }

    /// How long the clip's density shape takes to go from start to end; None where it takes the whole clip.
    pub fn density_over(&self) -> Option<TimeLength> {
        self.stored_value(ClipSlotSetting::DENSITY_OVER).and_then(|over| time_length(over).ok())
    }

    /// How long the clip's density shape takes, as the file writes it: bars or a length; None where blank.
    pub fn own_density_over(&self) -> Option<String> {
        self.stored_value(ClipSlotSetting::DENSITY_OVER)
            .filter(|over| !over.is_null())
            .map(Data::as_written)
    }

    pub fn set_density_over(&mut self, over: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::DENSITY_OVER, over.map(|over| length_data(&over)))
    }

    /// How long the clip's articulate shape takes to go from start to end; None where it takes the whole clip.
    pub fn articulate_over(&self) -> Option<TimeLength> {
        self.stored_value(ClipSlotSetting::ARTICULATE_OVER).and_then(|over| time_length(over).ok())
    }

    /// How long the clip's articulate shape takes, as the file writes it: bars or a length; None where blank.
    pub fn own_articulate_over(&self) -> Option<String> {
        self.stored_value(ClipSlotSetting::ARTICULATE_OVER)
            .filter(|over| !over.is_null())
            .map(Data::as_written)
    }

    pub fn set_articulate_over(&mut self, over: Option<String>) -> Result<(), Refusal> {
        self.put(ClipSlotSetting::ARTICULATE_OVER, over.map(|over| length_data(&over)))
    }
}

/// Every field of the clip, in the order the enum lists them.
const EVERY_FIELD: [ClipField; 28] = [
    ClipField::Name,
    ClipField::Patterns,
    ClipField::Chains,
    ClipField::Loop,
    ClipField::PatternOrder,
    ClipField::Repeat,
    ClipField::Direction,
    ClipField::MorphTo,
    ClipField::MorphStyle,
    ClipField::GrabTrack,
    ClipField::FollowAction,
    ClipField::Scale,
    ClipField::Velocity,
    ClipField::VelocityInStart,
    ClipField::VelocityInEnd,
    ClipField::VelocityInOver,
    ClipField::VelocityOutStart,
    ClipField::VelocityOutEnd,
    ClipField::VelocityOutOver,
    ClipField::DensityStart,
    ClipField::DensityEnd,
    ClipField::DensityOver,
    ClipField::DensityThen,
    ClipField::ArticulateStart,
    ClipField::ArticulateEnd,
    ClipField::ArticulateOver,
    ClipField::ArticulateThen,
    ClipField::ResetDraws,
];

/// Each of a clip's settings a page names: a typed key, never the setting's name in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipField {
    Name,
    Patterns,
    Chains,
    Loop,
    PatternOrder,
    Repeat,
    Direction,
    MorphTo,
    MorphStyle,
    GrabTrack,
    FollowAction,
    Scale,
    Velocity,
    VelocityInStart,
    VelocityInEnd,
    VelocityInOver,
    VelocityOutStart,
    VelocityOutEnd,
    VelocityOutOver,
    DensityStart,
    DensityEnd,
    DensityOver,
    DensityThen,
    ArticulateStart,
    ArticulateEnd,
    ArticulateOver,
    ArticulateThen,
    ResetDraws,
}

impl ClipField {
    /// The setting's value through the clip's own getters and setter.
    pub fn value(self) -> ValueAccess<ClipSlot> {
        match self {
            ClipField::Name => ValueAccess::held(ClipSlot::name, ClipSlot::set_name),
            ClipField::Patterns => {
                ValueAccess::held(ClipSlot::own_patterns, ClipSlot::set_patterns)
            }
            ClipField::Chains => ValueAccess::held(ClipSlot::own_chains, ClipSlot::set_chains),
            ClipField::Loop => {
                ValueAccess::of(ClipSlot::own_loop, ClipSlot::set_loop, ClipSlot::loops)
            }
            ClipField::PatternOrder => {
                ValueAccess::held(ClipSlot::pattern_order, ClipSlot::set_pattern_order)
            }
            ClipField::Repeat => {
                ValueAccess::of(ClipSlot::own_repeat, ClipSlot::set_repeat, ClipSlot::repeat)
            }
            ClipField::Direction => ValueAccess::held(ClipSlot::direction, ClipSlot::set_direction),
            ClipField::MorphTo => ValueAccess::held(ClipSlot::morph_to, ClipSlot::set_morph_to),
            ClipField::MorphStyle => {
                ValueAccess::held(ClipSlot::morph_style, ClipSlot::set_morph_style)
            }
            ClipField::GrabTrack => {
                ValueAccess::held(ClipSlot::grab_track, ClipSlot::set_grab_track)
            }
            ClipField::FollowAction => {
                ValueAccess::held(ClipSlot::follow_action, ClipSlot::set_follow_action)
            }
            ClipField::Scale => ValueAccess::held(ClipSlot::scale_name, ClipSlot::set_scale),
            ClipField::Velocity => {
                ValueAccess::held(ClipSlot::velocity_percent, ClipSlot::set_velocity_percent)
            }
            ClipField::VelocityInStart => {
                ValueAccess::held(ClipSlot::velocity_in_start, ClipSlot::set_velocity_in_start)
            }
            ClipField::VelocityInEnd => {
                ValueAccess::held(ClipSlot::velocity_in_end, ClipSlot::set_velocity_in_end)
            }
            ClipField::VelocityInOver => {
                ValueAccess::held(ClipSlot::velocity_in_over, ClipSlot::set_velocity_in_over)
            }
            ClipField::VelocityOutStart => {
                ValueAccess::held(ClipSlot::velocity_out_start, ClipSlot::set_velocity_out_start)
            }
            ClipField::VelocityOutEnd => {
                ValueAccess::held(ClipSlot::velocity_out_end, ClipSlot::set_velocity_out_end)
            }
            ClipField::VelocityOutOver => {
                ValueAccess::held(ClipSlot::velocity_out_over, ClipSlot::set_velocity_out_over)
            }
            ClipField::DensityStart => {
                ValueAccess::held(ClipSlot::density_start, ClipSlot::set_density_start)
            }
            ClipField::DensityEnd => {
                ValueAccess::held(ClipSlot::density_end, ClipSlot::set_density_end)
            }
            ClipField::DensityOver => {
                ValueAccess::held(ClipSlot::own_density_over, ClipSlot::set_density_over)
            }
            ClipField::DensityThen => {
                ValueAccess::held(ClipSlot::density_then, ClipSlot::set_density_then)
            }
            ClipField::ArticulateStart => {
                ValueAccess::held(ClipSlot::articulate_start, ClipSlot::set_articulate_start)
            }
            ClipField::ArticulateEnd => {
                ValueAccess::held(ClipSlot::articulate_end, ClipSlot::set_articulate_end)
            }
            ClipField::ArticulateOver => {
                ValueAccess::held(ClipSlot::own_articulate_over, ClipSlot::set_articulate_over)
            }
            ClipField::ArticulateThen => {
                ValueAccess::held(ClipSlot::articulate_then, ClipSlot::set_articulate_then)
            }
            ClipField::ResetDraws => {
                ValueAccess::held(ClipSlot::own_draws_reset, ClipSlot::set_draws_reset)
            }
        }
    }

    /// The clip's loudness level, or one part of its ramp in or out, by the file format's way and part.
    pub fn loudness(ramp: Option<(&str, &str)>) -> Option<ClipField> {
        let Some((way, part)) = ramp else {
            return Some(ClipField::Velocity);
        };
        let ways = [RampWay::IN, RampWay::OUT];
        let parts = [RampPart::START, RampPart::END, RampPart::OVER];
        let fields = [
            [ClipField::VelocityInStart, ClipField::VelocityInEnd, ClipField::VelocityInOver],
            [ClipField::VelocityOutStart, ClipField::VelocityOutEnd, ClipField::VelocityOutOver],
        ];
        let way = ways.iter().position(|each| *each == way)?;
        let part = parts.iter().position(|each| *each == part)?;
        Some(fields[way][part])
    }

    /// One part of one of the clip's shapes (density or articulation), by the file format's shape and part.
    pub fn shape(shape: &str, part: &str) -> Option<ClipField> {
        let shapes = [Shape::DENSITY, Shape::ARTICULATE];
        let parts = [RampPart::START, RampPart::END, RampPart::OVER, ShapePart::THEN];
        let fields = [
            [
                ClipField::DensityStart,
                ClipField::DensityEnd,
                ClipField::DensityOver,
                ClipField::DensityThen,
            ],
            [
                ClipField::ArticulateStart,
                ClipField::ArticulateEnd,
                ClipField::ArticulateOver,
                ClipField::ArticulateThen,
            ],
        ];
        let shape = shapes.iter().position(|each| *each == shape)?;
        let part = parts.iter().position(|each| *each == part)?;
        Some(fields[shape][part])
    }

    /// What the schema says of the setting: its kind, its limits and its choices.
    pub fn described(self) -> &'static Described {
        let name = self.file_name();
        let found = CLIP_SLOT.iter().find(|setting| setting.name == name);
        found.map_or(&TEXT_DESCRIBED, |setting| &setting.described)
    }

    fn file_name(self) -> &'static str {
        match self {
            ClipField::Name => ClipSlotSetting::NAME,
            ClipField::Patterns => ClipSlotSetting::PATTERNS,
            ClipField::Chains => ClipSlotSetting::CHAINS,
            ClipField::Loop => ClipSlotSetting::LOOP,
            ClipField::PatternOrder => ClipSlotSetting::PATTERN_ORDER,
            ClipField::Repeat => ClipSlotSetting::REPEAT,
            ClipField::Direction => ClipSlotSetting::DIRECTION,
            ClipField::MorphTo => ClipSlotSetting::MORPH_TO,
            ClipField::MorphStyle => ClipSlotSetting::MORPH_STYLE,
            ClipField::GrabTrack => ClipSlotSetting::GRAB_TRACK,
            ClipField::FollowAction => ClipSlotSetting::FOLLOW_ACTION,
            ClipField::Scale => ClipSlotSetting::SCALE,
            ClipField::Velocity => TrackSetting::VELOCITY,
            ClipField::VelocityInStart => VelocitySetting::IN_START,
            ClipField::VelocityInEnd => VelocitySetting::IN_END,
            ClipField::VelocityInOver => VelocitySetting::IN_OVER,
            ClipField::VelocityOutStart => VelocitySetting::OUT_START,
            ClipField::VelocityOutEnd => VelocitySetting::OUT_END,
            ClipField::VelocityOutOver => VelocitySetting::OUT_OVER,
            ClipField::DensityStart => ClipSlotSetting::DENSITY_START,
            ClipField::DensityEnd => ClipSlotSetting::DENSITY_END,
            ClipField::DensityOver => ClipSlotSetting::DENSITY_OVER,
            ClipField::DensityThen => ClipSlotSetting::DENSITY_THEN,
            ClipField::ArticulateStart => ClipSlotSetting::ARTICULATE_START,
            ClipField::ArticulateEnd => ClipSlotSetting::ARTICULATE_END,
            ClipField::ArticulateOver => ClipSlotSetting::ARTICULATE_OVER,
            ClipField::ArticulateThen => ClipSlotSetting::ARTICULATE_THEN,
            ClipField::ResetDraws => ClipSlotSetting::RESET_DRAWS,
        }
    }
}

impl ClipSlot {
    /// The names in the file of the settings held at the value the object plays with them left out, judged on a copy of
    /// its settings alone, whose defaults its children do not change.
    fn names_at_default(&self) -> Vec<&'static str> {
        let settings_only = ClipSlot { settings: self.settings.clone() };
        EVERY_FIELD
            .iter()
            .filter(|field| field.value().is_at_default(&settings_only))
            .map(|field| field.file_name())
            .collect()
    }
}
