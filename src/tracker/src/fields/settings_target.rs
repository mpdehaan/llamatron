// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What settings are read from and written to: the set, a scale of it by its name, the current song, a track of it by
//! its name, a scene by its place, or a clip by its scene's place and its track. Each is a type of its own that says
//! which thing is meant and holds none of its settings, which stay in the set. Each reads and writes its settings the one way, whichever page asks,
//! knows the schema's description of each, and says how each is presented. A holder is a track, a scene or a clip, for
//! what holds generators whichever it is.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{ClipSlot, Scene, Song, Track};
use llamatron_model::schema::tables::settings::{
    Described, Setting, CLIP_SLOT, INSTRUMENT, NAMED_SCALE, SCENE, SETLIST, SONG, TRACK,
};
use llamatron_names::file_format::{ClipSlotSetting, SceneSetting, Section, TrackSetting};

use crate::document::history::Renames;
use crate::document::Document;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::setting_specs;
use crate::page_core::app::App;
use crate::page_core::page::follow_name;

/// The set as an edit changes it, with the name of its current song.
pub struct EditedSet<'a> {
    pub setlist: &'a mut Setlist,
    pub song: &'a str,
}

impl EditedSet<'_> {
    /// The current song, to change.
    pub fn song(&mut self) -> Option<&mut Song> {
        self.setlist.song_mut(self.song)
    }
}

/// A reference to what settings a page shows are read from and written to in the set, which says what the schema and
/// its presentation say of each.
pub trait SettingsTarget: Clone + 'static {
    /// The schema's table of the target's settings.
    fn schema(&self) -> &'static [Setting];

    /// How the target's settings are presented, each one whose presentation is more than its schema says.
    fn setting_specs(&self) -> &'static [SettingSpec<Self>];

    /// A setting as the target writes it, where it holds one.
    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data>;

    /// Write a setting of the target in the set being edited, or take it out of the file with None.
    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>);

    /// Whether the target is still in the set, which an undo or a delete can take away.
    fn exists(&self, document: &Document) -> bool;

    /// The schema's description of one of the target's settings: its kind, its range, its choices and its default.
    fn described(&self, setting: &str) -> Option<&'static Described> {
        let found = self.schema().iter().find(|each| each.name == setting)?;
        Some(&found.described)
    }

    /// How one of the target's settings is presented: its own entry, or the setting's name alone as its label.
    fn setting_spec(&self, setting: &'static str) -> SettingSpec<Self> {
        let entries = self.setting_specs().iter();
        let found = entries.copied().find(|each| each.setting == setting);
        found.unwrap_or(SettingSpec::of(setting, setting))
    }

    /// Write a setting of the target, or take it out of the file with None, as one edit of the set.
    fn write(&self, app: &mut App, setting: &str, value: Option<Data>) {
        self.write_all(app, vec![(setting, value)]);
    }

    /// Write several settings of the target, each taken out of the file with None, as one edit of the set.
    fn write_all(&self, app: &mut App, written: Vec<(&str, Option<Data>)>) {
        let song = app.document.current_song_name().to_string();
        app.document.change_set(|setlist| {
            let mut edited = EditedSet {
                setlist,
                song: &song,
            };
            for (setting, value) in written {
                self.write_in(&mut edited, setting, value);
            }
        });
    }
}

/// The set itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TheSet;

/// A scale of the set, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScaleRef {
    pub name: String,
}

/// An instrument in the set, by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstrumentRef {
    pub name: String,
}

/// The current song itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentSong;

/// A track of the current song, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackRef {
    pub name: String,
}

/// A scene of the current song, by its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneRef {
    pub index: usize,
}

/// A clip of the current song, by its scene's place and its track's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipRef {
    pub scene: usize,
    pub track: String,
}

impl TrackRef {
    pub fn named(name: &str) -> TrackRef {
        TrackRef {
            name: name.to_string(),
        }
    }

    /// The track in a song, where it is still there.
    pub fn track_in<'a>(&self, song: &'a Song) -> Option<&'a Track> {
        song.track(&self.name)
    }
}

impl SceneRef {
    /// The scene in a song, where it is still there.
    pub fn scene_in<'a>(&self, song: &'a Song) -> Option<&'a Scene> {
        song.scenes().get(self.index)
    }
}

impl ClipRef {
    /// The clip's scene.
    pub fn scene_ref(&self) -> SceneRef {
        SceneRef { index: self.scene }
    }

    /// The clip's track.
    pub fn track_ref(&self) -> TrackRef {
        TrackRef::named(&self.track)
    }

    /// The clip in a song, where it is still there.
    pub fn clip_in<'a>(&self, song: &'a Song) -> Option<&'a ClipSlot> {
        self.scene_ref().scene_in(song)?.clip_slot(&self.track)
    }
}

impl SettingsTarget for TheSet {
    fn schema(&self) -> &'static [Setting] {
        SETLIST
    }

    fn setting_specs(&self) -> &'static [SettingSpec<TheSet>] {
        setting_specs::set::SETTINGS
    }

    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
        document.setlist().stored_value(setting)
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        edited.setlist.set_written(setting, value);
    }

    fn exists(&self, _document: &Document) -> bool {
        true
    }
}

impl SettingsTarget for ScaleRef {
    fn schema(&self) -> &'static [Setting] {
        NAMED_SCALE
    }

    fn setting_specs(&self) -> &'static [SettingSpec<ScaleRef>] {
        setting_specs::scale::SETTINGS
    }

    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
        let scale = document.setlist().named_scale(&self.name)?;
        scale.stored_value(setting)
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        if let Some(scale) = edited.setlist.named_scale_mut(&self.name) {
            scale.set_written(setting, value);
        }
    }

    fn exists(&self, document: &Document) -> bool {
        document.setlist().named_scale(&self.name).is_some()
    }
}

impl SettingsTarget for InstrumentRef {
    fn schema(&self) -> &'static [Setting] {
        INSTRUMENT
    }

    fn setting_specs(&self) -> &'static [SettingSpec<InstrumentRef>] {
        &[]
    }

    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
        let instrument = document.setlist().instrument(&self.name)?;
        instrument.stored_value(setting)
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        if let Some(instrument) = edited.setlist.instrument_mut(&self.name) {
            instrument.set_written(setting, value);
        }
    }

    fn exists(&self, document: &Document) -> bool {
        document.setlist().instrument(&self.name).is_some()
    }
}

impl SettingsTarget for CurrentSong {
    fn schema(&self) -> &'static [Setting] {
        SONG
    }

    fn setting_specs(&self) -> &'static [SettingSpec<CurrentSong>] {
        setting_specs::song::SETTINGS
    }

    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
        document.song().stored_value(setting)
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        if let Some(song) = edited.song() {
            song.set_written(setting, value);
        }
    }

    fn exists(&self, _document: &Document) -> bool {
        true
    }
}

impl SettingsTarget for TrackRef {
    fn schema(&self) -> &'static [Setting] {
        TRACK
    }

    fn setting_specs(&self) -> &'static [SettingSpec<TrackRef>] {
        setting_specs::track::SETTINGS
    }

    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
        self.track_in(document.song())?.stored_value(setting)
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        if let Some(song) = edited.song() {
            song.set_track_written(&self.name, setting, value);
        }
    }

    fn exists(&self, document: &Document) -> bool {
        self.track_in(document.song()).is_some()
    }
}

impl SettingsTarget for SceneRef {
    fn schema(&self) -> &'static [Setting] {
        SCENE
    }

    fn setting_specs(&self) -> &'static [SettingSpec<SceneRef>] {
        setting_specs::scene::SETTINGS
    }

    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
        self.scene_in(document.song())?.stored_value(setting)
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        if let Some(song) = edited.song() {
            song.set_scene_written(self.index, setting, value);
        }
    }

    fn exists(&self, document: &Document) -> bool {
        self.scene_in(document.song()).is_some()
    }
}

impl SettingsTarget for ClipRef {
    fn schema(&self) -> &'static [Setting] {
        CLIP_SLOT
    }

    fn setting_specs(&self) -> &'static [SettingSpec<ClipRef>] {
        setting_specs::clip::SETTINGS
    }

    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
        self.clip_in(document.song())?.stored_value(setting)
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        if let Some(song) = edited.song() {
            song.set_clip_written(self.scene, &self.track, setting, value);
        }
    }

    fn exists(&self, document: &Document) -> bool {
        self.clip_in(document.song()).is_some()
    }
}

/// What holds generators: a track, a scene or a clip, whichever it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeneratorHolder {
    Track(TrackRef),
    Scene(SceneRef),
    Clip(ClipRef),
}

impl GeneratorHolder {
    /// A setting as the holder writes it in a song, where it holds one.
    pub fn written<'a>(&self, song: &'a Song, setting: &str) -> Option<&'a Data> {
        match self {
            GeneratorHolder::Track(track) => track.track_in(song)?.stored_value(setting),
            GeneratorHolder::Scene(scene) => scene.scene_in(song)?.stored_value(setting),
            GeneratorHolder::Clip(clip) => clip.clip_in(song)?.stored_value(setting),
        }
    }

    /// Write a setting of the holder in the current song, or take it out of the file with None, as one edit of the set.
    pub fn write(&self, app: &mut App, setting: &str, value: Option<Data>) {
        match self {
            GeneratorHolder::Track(track) => track.write(app, setting, value),
            GeneratorHolder::Scene(scene) => scene.write(app, setting, value),
            GeneratorHolder::Clip(clip) => clip.write(app, setting, value),
        }
    }

    /// Write a setting of the holder in the set being edited, or take it out of the file with None.
    pub fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        match self {
            GeneratorHolder::Track(track) => track.write_in(edited, setting, value),
            GeneratorHolder::Scene(scene) => scene.write_in(edited, setting, value),
            GeneratorHolder::Clip(clip) => clip.write_in(edited, setting, value),
        }
    }

    /// Whether the holder is still in a song, which an undo or a delete can take away.
    pub fn exists(&self, song: &Song) -> bool {
        match self {
            GeneratorHolder::Track(track) => track.track_in(song).is_some(),
            GeneratorHolder::Scene(scene) => scene.scene_in(song).is_some(),
            GeneratorHolder::Clip(clip) => clip.clip_in(song).is_some(),
        }
    }

    /// Keep referring to the same track, scene or clip after a step renamed or moved it.
    pub fn follow_renames(&mut self, renames: &Renames) {
        match self {
            GeneratorHolder::Track(track) => {
                follow_name(&mut track.name, Section::TRACKS, renames);
            }
            GeneratorHolder::Scene(scene) => scene.index = renames.scene_index(scene.index),
            GeneratorHolder::Clip(clip) => {
                clip.scene = renames.scene_index(clip.scene);
                follow_name(&mut clip.track, Section::TRACKS, renames);
            }
        }
    }

    /// The setting the holder lists its generators by.
    pub fn chains_setting(&self) -> &'static str {
        match self {
            GeneratorHolder::Track(_) => TrackSetting::CHAINS,
            GeneratorHolder::Scene(_) => SceneSetting::CHAINS,
            GeneratorHolder::Clip(_) => ClipSlotSetting::CHAINS,
        }
    }

    /// The setting the holder lists the draws it resets in, where it resets any: a scene and a clip, never a track.
    pub fn reset_setting(&self) -> Option<&'static str> {
        match self {
            GeneratorHolder::Track(_) => None,
            GeneratorHolder::Scene(_) => Some(SceneSetting::RESET_DRAWS),
            GeneratorHolder::Clip(_) => Some(ClipSlotSetting::RESET_DRAWS),
        }
    }

    /// The setting the holder keeps its built-in generators in, where it has them: a track and a clip, never a scene.
    pub fn built_in_setting(&self) -> Option<&'static str> {
        match self {
            GeneratorHolder::Track(_) => Some(TrackSetting::BUILT_IN),
            GeneratorHolder::Scene(_) => None,
            GeneratorHolder::Clip(_) => Some(ClipSlotSetting::BUILT_IN),
        }
    }
}
