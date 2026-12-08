// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene as a set stores it: its settings, each through a getter named for it, which gives its default where the
//! file leaves it out, and a setter `set_` and its name, which runs the setting's own check and refuses a bad value
//! with its text (rules OB2, OB3); and its clips by track. Only this file knows the file's names for its settings
//! (OB8).

pub mod rows;

use llamatron_description::refusal::Refusal;
use llamatron_description::value::Value;
use llamatron_math::rational::Rational;
use llamatron_names::file_format::{
    RampPart, RampWay, SceneSetting, Section, Shape, ShapePart, TrackSetting, VelocitySetting,
};
use llamatron_names::fill;
use llamatron_strings::{errors, named};

use crate::file::data::Data;
use crate::file::layout::OBJECT_SCENE_TRACKS;
use crate::objects::clip::ClipSlot;
use crate::objects::groove_choice::GrooveChoice;
use crate::objects::holder::{in_table, passed_over, Holder};
use crate::objects::named_list::copy_named;
use crate::objects::rename::{rename_named, Rename};
use crate::schema::tables::defaults::{self, DEFAULT_LAUNCH_TOGETHER};
use crate::schema::tables::settings::{Described, SCENE, TEXT_DESCRIBED};
use crate::schema::validation::{number, time_length, Context, InvalidValue, TimeLength};

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    settings: Holder,
    clip_slots: Option<Vec<(String, ClipSlot)>>,
}

impl Scene {
    pub fn from_data(data: &Data, names: &dyn Context) -> Result<Scene, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(
                errors::ERR_SCENE_EXPECTED_SETTINGS.to_string(),
            ));
        }
        let data = passed_over(data, &|name| {
            in_table(SCENE, name) || name == OBJECT_SCENE_TRACKS
        });
        let settings = Holder::read(SCENE, &data, Some(names), &[])?;
        let mut clip_slots = None;
        if let Some(tracks) = data.get(OBJECT_SCENE_TRACKS) {
            let mut read = Vec::new();
            for (track, clip_slot) in tracks.as_map().unwrap_or(&[]) {
                let track = track.as_written();
                if !names.has_track(&track) {
                    return Err(InvalidValue::new(named(
                        errors::ERR_NO_SUCH_TRACK,
                        &[(fill::TRACK, track.as_str().into())],
                    )));
                }
                read.push((
                    track.clone(),
                    ClipSlot::from_data(clip_slot, names, &track)?,
                ));
            }
            clip_slots = Some(read);
        }
        Ok(Scene {
            settings,
            clip_slots,
        })
    }

    fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    pub fn clip_slots(&self) -> &[(String, ClipSlot)] {
        self.clip_slots.as_deref().unwrap_or(&[])
    }

    pub fn to_data(&self) -> Data {
        let mut pairs = self.settings.written_without(&self.names_at_default());
        if let Some(clip_slots) = self.clip_slots.as_ref().filter(|slots| !slots.is_empty()) {
            pairs.push((
                Data::text(OBJECT_SCENE_TRACKS),
                Data::Map(
                    clip_slots
                        .iter()
                        .map(|(track, clip)| (Data::text(track), clip.to_data()))
                        .collect(),
                ),
            ));
        }
        Data::Map(pairs)
    }
}

impl Scene {
    pub fn repeat(&self) -> i64 {
        self.settings
            .whole_or(SceneSetting::REPEAT, defaults::DEFAULT_REPEAT)
    }

    pub fn scale_name(&self) -> Option<String> {
        self.stored_value(SceneSetting::SCALE)
            .and_then(Data::as_text)
    }

    /// A new scene of no clips, under a name.
    /// A scene with a name whose file lists no clips at all.
    pub(crate) fn named_without_clips(name: &str) -> Scene {
        Scene {
            clip_slots: None,
            ..Scene::named(name)
        }
    }

    pub(crate) fn named(name: &str) -> Scene {
        let mut settings = Holder::empty(SCENE);
        settings.put(SceneSetting::NAME, Some(Data::text(name)));
        Scene {
            settings,
            clip_slots: Some(Vec::new()),
        }
    }

    pub fn name(&self) -> Option<String> {
        self.stored_value(SceneSetting::NAME)
            .and_then(Data::as_text)
    }

    /// The kind of section the scene is marked as (verse, chorus), or None when it is not marked.
    pub fn section_kind(&self) -> Option<String> {
        self.stored_value(SceneSetting::SECTION)
            .and_then(Data::as_text)
    }

    pub fn clip_slot(&self, track: &str) -> Option<&ClipSlot> {
        self.clip_slots()
            .iter()
            .find(|(found, _)| found == track)
            .map(|(_, clip)| clip)
    }

    pub fn track_names(&self) -> Vec<&str> {
        self.clip_slots()
            .iter()
            .map(|(name, _)| name.as_str())
            .collect()
    }

    pub fn every_clip_loops(&self) -> bool {
        !self.clip_slots().is_empty() && self.clip_slots().iter().all(|(_, clip)| clip.loops())
    }
}

impl Scene {
    /// Takes a clip out of the scene's cell on a track, and hands it back.
    pub fn take_clip(&mut self, track: &str) -> Option<ClipSlot> {
        let clips = self.clip_slots.as_mut()?;
        let place = clips.iter().position(|(found, _)| found == track)?;
        Some(clips.remove(place).1)
    }

    /// Puts a clip in the scene's cell on a track in place of the one there, or after the scene's others where there is
    /// none.
    pub(crate) fn replace_or_add_clip(&mut self, track: &str, clip: ClipSlot) {
        let clips = self.clip_slots.get_or_insert_with(Vec::new);
        match clips.iter_mut().find(|(found, _)| found == track) {
            Some((_, held)) => *held = clip,
            None => clips.push((track.to_string(), clip)),
        }
    }

    /// Puts a clip in the scene's cell on a track, its clips kept in the order of the song's tracks.
    pub fn put_clip(&mut self, track: &str, clip: ClipSlot, order: &[String]) {
        let clips = self.clip_slots.get_or_insert_with(Vec::new);
        clips.retain(|(found, _)| found != track);
        let rank = |name: &str| {
            order
                .iter()
                .position(|each| each == name)
                .unwrap_or(usize::MAX)
        };
        let place = clips
            .iter()
            .position(|(found, _)| rank(found) > rank(track))
            .unwrap_or(clips.len());
        clips.insert(place, (track.to_string(), clip));
    }

    /// The clip in the scene's cell on a track, to change.
    pub fn clip_slot_mut(&mut self, track: &str) -> Option<&mut ClipSlot> {
        self.clip_slots
            .iter_mut()
            .flatten()
            .find(|(found, _)| found == track)
            .map(|(_, clip)| clip)
    }
}

/// A length as the file holds it: a whole count of bars as a number, any other length as written.
fn length_data(length: &str) -> Data {
    length
        .parse::<i64>()
        .map_or_else(|_| Data::text(length), Data::whole)
}

impl Scene {
    fn text(&self, name: &str) -> Option<String> {
        self.stored_value(name).and_then(Data::as_text)
    }

    fn whole(&self, name: &str) -> Option<i64> {
        self.stored_value(name).and_then(Data::as_i64)
    }

    fn rational(&self, name: &str) -> Option<Rational> {
        self.stored_value(name).and_then(|value| number(value).ok())
    }

    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        self.settings
            .put_checked(name, value)
            .map_err(Refusal::from)
    }

    pub fn set_name(&mut self, name: Option<String>) -> Result<(), Refusal> {
        self.put(SceneSetting::NAME, Data::optional_text(name))
    }

    pub fn set_section(&mut self, section: Option<String>) -> Result<(), Refusal> {
        self.put(SceneSetting::SECTION, Data::optional_text(section))
    }

    pub fn set_repeat(&mut self, repeat: Option<i64>) -> Result<(), Refusal> {
        self.put(SceneSetting::REPEAT, Data::optional_whole(repeat))
    }

    /// Whether the scene's clips launch together: they do where the file leaves it out.
    pub fn launches_together(&self) -> bool {
        self.stored_value(SceneSetting::LAUNCH_TOGETHER)
            .map_or(DEFAULT_LAUNCH_TOGETHER, Data::is_true)
    }

    pub fn set_launch_together(&mut self, together: Option<bool>) -> Result<(), Refusal> {
        self.put(SceneSetting::LAUNCH_TOGETHER, together.map(Data::Bool))
    }

    pub fn set_scale(&mut self, scale: Option<String>) -> Result<(), Refusal> {
        self.put(SceneSetting::SCALE, Data::optional_text(scale))
    }

    /// The groove the scene plays with: a groove by its name, or none; None where it plays the song's.
    pub fn groove(&self) -> Option<GrooveChoice> {
        GrooveChoice::from_data(self.stored_value(SceneSetting::GROOVE)?)
    }

    pub fn set_groove(&mut self, groove: Option<GrooveChoice>) -> Result<(), Refusal> {
        self.put(SceneSetting::GROOVE, groove.map(|groove| groove.to_data()))
    }

    /// The scene's tempo as a percentage of the song's; None where it plays at the song's.
    pub fn tempo_percent(&self) -> Option<Rational> {
        self.rational(SceneSetting::TEMPO)
    }

    pub fn set_tempo_percent(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(SceneSetting::TEMPO, Data::optional_exact(percent))
    }

    /// Where the scene's tempo ramp in starts, as a percentage of the song's tempo; None where blank.
    pub fn tempo_in_start(&self) -> Option<Rational> {
        self.rational(SceneSetting::TEMPO_IN_START)
    }

    pub fn set_tempo_in_start(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(SceneSetting::TEMPO_IN_START, Data::optional_exact(percent))
    }

    /// Where the scene's tempo ramp in ends, as a percentage of the song's tempo; None where blank.
    pub fn tempo_in_end(&self) -> Option<Rational> {
        self.rational(SceneSetting::TEMPO_IN_END)
    }

    pub fn set_tempo_in_end(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(SceneSetting::TEMPO_IN_END, Data::optional_exact(percent))
    }

    /// The bars the scene's tempo ramp in takes; None where the scene has no such ramp.
    pub fn tempo_in_over(&self) -> Option<i64> {
        self.whole(SceneSetting::TEMPO_IN_OVER)
    }

    pub fn set_tempo_in_over(&mut self, bars: Option<i64>) -> Result<(), Refusal> {
        self.put(SceneSetting::TEMPO_IN_OVER, Data::optional_whole(bars))
    }

    /// Where the scene's tempo ramp out starts, as a percentage of the song's tempo; None where blank.
    pub fn tempo_out_start(&self) -> Option<Rational> {
        self.rational(SceneSetting::TEMPO_OUT_START)
    }

    pub fn set_tempo_out_start(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(SceneSetting::TEMPO_OUT_START, Data::optional_exact(percent))
    }

    /// Where the scene's tempo ramp out ends, as a percentage of the song's tempo; None where blank.
    pub fn tempo_out_end(&self) -> Option<Rational> {
        self.rational(SceneSetting::TEMPO_OUT_END)
    }

    pub fn set_tempo_out_end(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(SceneSetting::TEMPO_OUT_END, Data::optional_exact(percent))
    }

    /// The bars the scene's tempo ramp out takes; None where the scene has no such ramp.
    pub fn tempo_out_over(&self) -> Option<i64> {
        self.whole(SceneSetting::TEMPO_OUT_OVER)
    }

    pub fn set_tempo_out_over(&mut self, bars: Option<i64>) -> Result<(), Refusal> {
        self.put(SceneSetting::TEMPO_OUT_OVER, Data::optional_whole(bars))
    }

    /// Names written as a list in a setting, in order; none where the file leaves the setting out.
    fn names(&self, name: &str) -> Vec<String> {
        self.stored_value(name)
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .map(Data::as_written)
            .collect()
    }

    /// The chains every clip of the scene plays through, by their names, in order.
    pub fn chains(&self) -> Vec<String> {
        self.names(SceneSetting::CHAINS)
    }

    /// The chains the scene holds, by their names; None where it holds none.
    pub fn own_chains(&self) -> Option<Vec<String>> {
        Some(self.chains()).filter(|chains| !chains.is_empty())
    }

    pub fn set_chains(&mut self, chains: Option<Vec<String>>) -> Result<(), Refusal> {
        self.put(SceneSetting::CHAINS, Data::listed(chains))
    }

    /// The draws the scene starts again the first time it plays, by their names.
    pub fn draws_reset(&self) -> Vec<String> {
        self.names(SceneSetting::RESET_DRAWS)
    }

    /// The draws the scene holds to start again, by their names; None where it holds none.
    pub fn own_draws_reset(&self) -> Option<Vec<String>> {
        Some(self.draws_reset()).filter(|draws| !draws.is_empty())
    }

    pub fn set_draws_reset(&mut self, draws: Option<Vec<String>>) -> Result<(), Refusal> {
        self.put(SceneSetting::RESET_DRAWS, Data::listed(draws))
    }

    /// Where the scene's density shape starts, as a percentage; None where blank.
    pub fn density_start(&self) -> Option<Rational> {
        self.rational(SceneSetting::DENSITY_START)
    }

    pub fn set_density_start(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(SceneSetting::DENSITY_START, Data::optional_exact(percent))
    }

    /// Where the scene's density shape ends, as a percentage; None where blank.
    pub fn density_end(&self) -> Option<Rational> {
        self.rational(SceneSetting::DENSITY_END)
    }

    pub fn set_density_end(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(SceneSetting::DENSITY_END, Data::optional_exact(percent))
    }

    /// How long the scene's density shape takes to go from start to end; None where it takes the whole scene.
    pub fn density_over(&self) -> Option<TimeLength> {
        self.stored_value(SceneSetting::DENSITY_OVER)
            .and_then(|over| time_length(over).ok())
    }

    /// What the scene's density shape does after it ends: holds, repeats or bounces; None where blank.
    pub fn density_then(&self) -> Option<String> {
        self.text(SceneSetting::DENSITY_THEN)
            .filter(|then| !then.is_empty())
    }

    pub fn set_density_then(&mut self, then: Option<String>) -> Result<(), Refusal> {
        self.put(SceneSetting::DENSITY_THEN, Data::optional_text(then))
    }

    /// Where the scene's articulate shape starts, as a percentage; None where blank.
    pub fn articulate_start(&self) -> Option<Rational> {
        self.rational(SceneSetting::ARTICULATE_START)
    }

    pub fn set_articulate_start(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(
            SceneSetting::ARTICULATE_START,
            Data::optional_exact(percent),
        )
    }

    /// Where the scene's articulate shape ends, as a percentage; None where blank.
    pub fn articulate_end(&self) -> Option<Rational> {
        self.rational(SceneSetting::ARTICULATE_END)
    }

    pub fn set_articulate_end(&mut self, percent: Option<Rational>) -> Result<(), Refusal> {
        self.put(SceneSetting::ARTICULATE_END, Data::optional_exact(percent))
    }

    /// How long the scene's articulate shape takes to go from start to end; None where it takes the whole scene.
    pub fn articulate_over(&self) -> Option<TimeLength> {
        self.stored_value(SceneSetting::ARTICULATE_OVER)
            .and_then(|over| time_length(over).ok())
    }

    /// What the scene's articulate shape does after it ends: holds, repeats or bounces; None where blank.
    pub fn articulate_then(&self) -> Option<String> {
        self.text(SceneSetting::ARTICULATE_THEN)
            .filter(|then| !then.is_empty())
    }

    pub fn set_articulate_then(&mut self, then: Option<String>) -> Result<(), Refusal> {
        self.put(SceneSetting::ARTICULATE_THEN, Data::optional_text(then))
    }

    /// Follows a rename through the scene: its scale, its groove, its chains, for a track renamed its built-in generators,
    /// and its clips.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        if rename.is_in(Section::SCALES) {
            self.settings.follow_rename(SceneSetting::SCALE, rename);
        }
        if rename.is_in(Section::GROOVES) {
            self.settings.follow_rename(SceneSetting::GROOVE, rename);
        }
        if rename.is_of_generators() {
            self.settings.follow_rename(SceneSetting::CHAINS, rename);
        }
        if rename.is_in(Section::TRACKS) {
            if let Some(built_ins) = self.settings.value_mut(TrackSetting::BUILT_IN) {
                rename.follow_in_built_ins(built_ins);
            }
        }
        for (_, clip) in self.clip_slots.iter_mut().flatten() {
            clip.follow_rename(rename);
        }
    }

    /// Takes a generator or a chain out of the scene's chains and its clips'.
    pub(crate) fn forget_generator(&mut self, name: &str) {
        self.settings.forget_listed(SceneSetting::CHAINS, name);
        for (_, clip) in self.clip_slots.iter_mut().flatten() {
            clip.forget_generator(name);
        }
    }

    /// Adds a copy of a track's clip for another track, where the track has one.
    pub(crate) fn copy_clip(&mut self, track: &str, new: &str) {
        if let Some(clips) = self.clip_slots.as_mut() {
            copy_named(clips, track, new);
        }
    }

    /// Takes a track's clip out, and every clip that grabbed from the track grabs no more.
    pub(crate) fn forget_track(&mut self, track: &str) {
        let Some(clips) = self.clip_slots.as_mut() else {
            return;
        };
        clips.retain(|(each, _)| each != track);
        for (_, clip) in clips.iter_mut() {
            clip.forget_grab(track);
        }
    }

    /// Keeps a track's clip under the track's new name, in its place.
    pub(crate) fn rename_clip_track(&mut self, old: &str, new: &str) {
        if let Some(clips) = self.clip_slots.as_mut() {
            rename_named(clips, old, new);
        }
    }

    /// Whether the scene plays in one of the set's scales, by its name.
    pub fn names_scale(&self, name: &str) -> bool {
        self.scale_name().as_deref() == Some(name)
    }

    /// Whether the scene plays with one of the set's grooves, by its name.
    pub fn names_groove(&self, name: &str) -> bool {
        matches!(self.groove(), Some(GrooveChoice::Named(groove)) if groove == name)
    }

    /// Whether the scene's chains name a chain or a generator, by its name.
    pub fn names_in_chains(&self, name: &str) -> bool {
        self.chains().iter().any(|chain| chain == name)
    }

    /// How many times the scene holds that it plays; None where the file leaves it out.
    pub fn own_repeat(&self) -> Option<i64> {
        self.whole(SceneSetting::REPEAT)
    }

    /// Whether the scene holds that its clips launch together; None where the file leaves it out.
    pub fn own_launch_together(&self) -> Option<bool> {
        match self.stored_value(SceneSetting::LAUNCH_TOGETHER)? {
            Data::Bool(together) => Some(*together),
            _ => None,
        }
    }

    /// How long the scene's density shape takes, as the file writes it: bars or a length; None where blank.
    pub fn own_density_over(&self) -> Option<String> {
        self.stored_value(SceneSetting::DENSITY_OVER)
            .filter(|over| !over.is_null())
            .map(Data::as_written)
    }

    pub fn set_density_over(&mut self, over: Option<String>) -> Result<(), Refusal> {
        self.put(
            SceneSetting::DENSITY_OVER,
            over.map(|over| length_data(&over)),
        )
    }

    /// How long the scene's articulate shape takes, as the file writes it: bars or a length; None where blank.
    pub fn own_articulate_over(&self) -> Option<String> {
        self.stored_value(SceneSetting::ARTICULATE_OVER)
            .filter(|over| !over.is_null())
            .map(Data::as_written)
    }

    pub fn set_articulate_over(&mut self, over: Option<String>) -> Result<(), Refusal> {
        self.put(
            SceneSetting::ARTICULATE_OVER,
            over.map(|over| length_data(&over)),
        )
    }

    /// The scene's loudness as a percentage of its clips'; None where it leaves them as they are.
    pub fn velocity_percent(&self) -> Option<i64> {
        self.whole(TrackSetting::VELOCITY)
    }

    pub fn set_velocity_percent(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.put(TrackSetting::VELOCITY, Data::optional_whole(percent))
    }

    /// Where the scene's fade-in starts, as a percentage of its loudness; None where it does not fade in.
    pub fn velocity_in_start(&self) -> Option<i64> {
        self.whole(VelocitySetting::IN_START)
    }

    pub fn set_velocity_in_start(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::IN_START, Data::optional_whole(percent))
    }

    pub fn velocity_in_end(&self) -> Option<i64> {
        self.whole(VelocitySetting::IN_END)
    }

    pub fn set_velocity_in_end(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::IN_END, Data::optional_whole(percent))
    }

    /// The bars the fade-in takes.
    pub fn velocity_in_over(&self) -> Option<i64> {
        self.whole(VelocitySetting::IN_OVER)
    }

    pub fn set_velocity_in_over(&mut self, bars: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::IN_OVER, Data::optional_whole(bars))
    }

    /// Where the scene's fade-out starts, as a percentage of its loudness; None where it does not fade out.
    pub fn velocity_out_start(&self) -> Option<i64> {
        self.whole(VelocitySetting::OUT_START)
    }

    pub fn set_velocity_out_start(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::OUT_START, Data::optional_whole(percent))
    }

    pub fn velocity_out_end(&self) -> Option<i64> {
        self.whole(VelocitySetting::OUT_END)
    }

    pub fn set_velocity_out_end(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::OUT_END, Data::optional_whole(percent))
    }

    /// The bars the fade-out takes, counted back from the scene's end.
    pub fn velocity_out_over(&self) -> Option<i64> {
        self.whole(VelocitySetting::OUT_OVER)
    }

    pub fn set_velocity_out_over(&mut self, bars: Option<i64>) -> Result<(), Refusal> {
        self.put(VelocitySetting::OUT_OVER, Data::optional_whole(bars))
    }
}

/// Every field of the scene, in the order the enum lists them.
const EVERY_FIELD: [SceneField; 30] = [
    SceneField::Name,
    SceneField::Section,
    SceneField::Repeat,
    SceneField::LaunchTogether,
    SceneField::Scale,
    SceneField::Groove,
    SceneField::Tempo,
    SceneField::TempoInStart,
    SceneField::TempoInEnd,
    SceneField::TempoInOver,
    SceneField::TempoOutStart,
    SceneField::TempoOutEnd,
    SceneField::TempoOutOver,
    SceneField::Velocity,
    SceneField::VelocityInStart,
    SceneField::VelocityInEnd,
    SceneField::VelocityInOver,
    SceneField::VelocityOutStart,
    SceneField::VelocityOutEnd,
    SceneField::VelocityOutOver,
    SceneField::DensityStart,
    SceneField::DensityEnd,
    SceneField::DensityOver,
    SceneField::DensityThen,
    SceneField::ArticulateStart,
    SceneField::ArticulateEnd,
    SceneField::ArticulateOver,
    SceneField::ArticulateThen,
    SceneField::Chains,
    SceneField::ResetDraws,
];

/// Each of a scene's settings, by which a page names it: a typed key, never the setting's name in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneField {
    Name,
    Section,
    Repeat,
    LaunchTogether,
    Scale,
    Groove,
    Tempo,
    TempoInStart,
    TempoInEnd,
    TempoInOver,
    TempoOutStart,
    TempoOutEnd,
    TempoOutOver,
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
    Chains,
    ResetDraws,
}

impl SceneField {
    /// The setting's value through the scene's own getters and setter.
    pub fn value(self) -> Value<Scene> {
        match self {
            SceneField::Name => Value::held(Scene::name, Scene::set_name),
            SceneField::Section => Value::held(Scene::section_kind, Scene::set_section),
            SceneField::Repeat => Value::of(Scene::own_repeat, Scene::set_repeat, Scene::repeat),
            SceneField::LaunchTogether => Value::of(
                Scene::own_launch_together,
                Scene::set_launch_together,
                Scene::launches_together,
            ),
            SceneField::Scale => Value::held(Scene::scale_name, Scene::set_scale),
            SceneField::Groove => Value::held(Scene::groove, Scene::set_groove),
            SceneField::Tempo => Value::held(Scene::tempo_percent, Scene::set_tempo_percent),
            SceneField::TempoInStart => {
                Value::held(Scene::tempo_in_start, Scene::set_tempo_in_start)
            }
            SceneField::TempoInEnd => Value::held(Scene::tempo_in_end, Scene::set_tempo_in_end),
            SceneField::TempoInOver => Value::held(Scene::tempo_in_over, Scene::set_tempo_in_over),
            SceneField::TempoOutStart => {
                Value::held(Scene::tempo_out_start, Scene::set_tempo_out_start)
            }
            SceneField::TempoOutEnd => Value::held(Scene::tempo_out_end, Scene::set_tempo_out_end),
            SceneField::TempoOutOver => {
                Value::held(Scene::tempo_out_over, Scene::set_tempo_out_over)
            }
            SceneField::Velocity => {
                Value::held(Scene::velocity_percent, Scene::set_velocity_percent)
            }
            SceneField::VelocityInStart => {
                Value::held(Scene::velocity_in_start, Scene::set_velocity_in_start)
            }
            SceneField::VelocityInEnd => {
                Value::held(Scene::velocity_in_end, Scene::set_velocity_in_end)
            }
            SceneField::VelocityInOver => {
                Value::held(Scene::velocity_in_over, Scene::set_velocity_in_over)
            }
            SceneField::VelocityOutStart => {
                Value::held(Scene::velocity_out_start, Scene::set_velocity_out_start)
            }
            SceneField::VelocityOutEnd => {
                Value::held(Scene::velocity_out_end, Scene::set_velocity_out_end)
            }
            SceneField::VelocityOutOver => {
                Value::held(Scene::velocity_out_over, Scene::set_velocity_out_over)
            }
            SceneField::DensityStart => Value::held(Scene::density_start, Scene::set_density_start),
            SceneField::DensityEnd => Value::held(Scene::density_end, Scene::set_density_end),
            SceneField::DensityOver => {
                Value::held(Scene::own_density_over, Scene::set_density_over)
            }
            SceneField::DensityThen => Value::held(Scene::density_then, Scene::set_density_then),
            SceneField::ArticulateStart => {
                Value::held(Scene::articulate_start, Scene::set_articulate_start)
            }
            SceneField::ArticulateEnd => {
                Value::held(Scene::articulate_end, Scene::set_articulate_end)
            }
            SceneField::ArticulateOver => {
                Value::held(Scene::own_articulate_over, Scene::set_articulate_over)
            }
            SceneField::ArticulateThen => {
                Value::held(Scene::articulate_then, Scene::set_articulate_then)
            }
            SceneField::Chains => Value::held(Scene::own_chains, Scene::set_chains),
            SceneField::ResetDraws => Value::held(Scene::own_draws_reset, Scene::set_draws_reset),
        }
    }

    /// The scene's loudness level, or one part of its ramp in or out, by the file format's way and part.
    pub fn loudness(ramp: Option<(&str, &str)>) -> Option<SceneField> {
        let Some((way, part)) = ramp else {
            return Some(SceneField::Velocity);
        };
        let ways = [RampWay::IN, RampWay::OUT];
        let parts = [RampPart::START, RampPart::END, RampPart::OVER];
        let fields = [
            [
                SceneField::VelocityInStart,
                SceneField::VelocityInEnd,
                SceneField::VelocityInOver,
            ],
            [
                SceneField::VelocityOutStart,
                SceneField::VelocityOutEnd,
                SceneField::VelocityOutOver,
            ],
        ];
        let way = ways.iter().position(|each| *each == way)?;
        let part = parts.iter().position(|each| *each == part)?;
        Some(fields[way][part])
    }

    /// One part of the scene's tempo ramp in or out, by the file format's way and part.
    pub fn tempo_ramp(way: &str, part: &str) -> Option<SceneField> {
        let ways = [RampWay::IN, RampWay::OUT];
        let parts = [RampPart::START, RampPart::END, RampPart::OVER];
        let fields = [
            [
                SceneField::TempoInStart,
                SceneField::TempoInEnd,
                SceneField::TempoInOver,
            ],
            [
                SceneField::TempoOutStart,
                SceneField::TempoOutEnd,
                SceneField::TempoOutOver,
            ],
        ];
        let way = ways.iter().position(|each| *each == way)?;
        let part = parts.iter().position(|each| *each == part)?;
        Some(fields[way][part])
    }

    /// One part of one of the scene's shapes (density or articulation), by the file format's shape and part.
    pub fn shape(shape: &str, part: &str) -> Option<SceneField> {
        let shapes = [Shape::DENSITY, Shape::ARTICULATE];
        let parts = [
            RampPart::START,
            RampPart::END,
            RampPart::OVER,
            ShapePart::THEN,
        ];
        let fields = [
            [
                SceneField::DensityStart,
                SceneField::DensityEnd,
                SceneField::DensityOver,
                SceneField::DensityThen,
            ],
            [
                SceneField::ArticulateStart,
                SceneField::ArticulateEnd,
                SceneField::ArticulateOver,
                SceneField::ArticulateThen,
            ],
        ];
        let shape = shapes.iter().position(|each| *each == shape)?;
        let part = parts.iter().position(|each| *each == part)?;
        Some(fields[shape][part])
    }

    /// What the schema says of the setting: its kind, its limits and its choices.
    pub fn described(self) -> &'static Described {
        let name = self.file_name();
        let found = SCENE.iter().find(|setting| setting.name == name);
        found.map_or(&TEXT_DESCRIBED, |setting| &setting.described)
    }

    fn file_name(self) -> &'static str {
        match self {
            SceneField::Name => SceneSetting::NAME,
            SceneField::Section => SceneSetting::SECTION,
            SceneField::Repeat => SceneSetting::REPEAT,
            SceneField::LaunchTogether => SceneSetting::LAUNCH_TOGETHER,
            SceneField::Scale => SceneSetting::SCALE,
            SceneField::Groove => SceneSetting::GROOVE,
            SceneField::Tempo => SceneSetting::TEMPO,
            SceneField::TempoInStart => SceneSetting::TEMPO_IN_START,
            SceneField::TempoInEnd => SceneSetting::TEMPO_IN_END,
            SceneField::TempoInOver => SceneSetting::TEMPO_IN_OVER,
            SceneField::TempoOutStart => SceneSetting::TEMPO_OUT_START,
            SceneField::TempoOutEnd => SceneSetting::TEMPO_OUT_END,
            SceneField::TempoOutOver => SceneSetting::TEMPO_OUT_OVER,
            SceneField::Velocity => TrackSetting::VELOCITY,
            SceneField::VelocityInStart => VelocitySetting::IN_START,
            SceneField::VelocityInEnd => VelocitySetting::IN_END,
            SceneField::VelocityInOver => VelocitySetting::IN_OVER,
            SceneField::VelocityOutStart => VelocitySetting::OUT_START,
            SceneField::VelocityOutEnd => VelocitySetting::OUT_END,
            SceneField::VelocityOutOver => VelocitySetting::OUT_OVER,
            SceneField::DensityStart => SceneSetting::DENSITY_START,
            SceneField::DensityEnd => SceneSetting::DENSITY_END,
            SceneField::DensityOver => SceneSetting::DENSITY_OVER,
            SceneField::DensityThen => SceneSetting::DENSITY_THEN,
            SceneField::ArticulateStart => SceneSetting::ARTICULATE_START,
            SceneField::ArticulateEnd => SceneSetting::ARTICULATE_END,
            SceneField::ArticulateOver => SceneSetting::ARTICULATE_OVER,
            SceneField::ArticulateThen => SceneSetting::ARTICULATE_THEN,
            SceneField::Chains => SceneSetting::CHAINS,
            SceneField::ResetDraws => SceneSetting::RESET_DRAWS,
        }
    }
}

impl Scene {
    /// A copy holding only the scene's own settings, none of what it holds under it, for working out what
    /// its settings play: no setting's default depends on what it holds.
    pub fn with_settings_only(&self) -> Scene {
        Scene {
            settings: self.settings.clone(),
            clip_slots: None,
        }
    }

    /// The names in the file of the settings held at the value the object plays with them left out, judged on a copy of
    /// its settings alone, whose defaults its children do not change.
    fn names_at_default(&self) -> Vec<&'static str> {
        let settings_only = self.with_settings_only();
        EVERY_FIELD
            .iter()
            .filter(|field| field.value().is_at_default(&settings_only))
            .map(|field| field.file_name())
            .collect()
    }
}
