// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The things that settings belong to, and how their settings are read and written.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip::{self, ClipContext, ClipSlot};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::{Instrument, SOUND};
use llamatron_model::objects::named::NamedScale;
use llamatron_model::objects::scene::{self, Scene, SceneContext};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{Draw, Song, SongContext};
use llamatron_model::objects::track::{self, Track, TrackContext};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::schema::tables::settings::Described;
use llamatron_synthesis::synth::sound::SynthSound;

use crate::document::history::Renames;
use crate::document::Document;
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::setting_specs;
use crate::page_core::page::follow_name;
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// The labels of a setting's field: its full label, which titles its prompt or picker, and the label its column shows.
pub struct FieldLabels {
    pub full: String,
    pub shown: String,
}

pub struct EditScope<'a> {
    pub setlist: &'a mut Setlist,
    pub song: &'a str,
}

impl EditScope<'_> {
    pub fn song(&mut self) -> Option<&mut Song> {
        self.setlist.song_mut(self.song)
    }
}

pub trait SettingsTarget: Clone + 'static {
    /// How the target's settings are named: a moved object's typed key, else the setting's name in the file.
    type SettingId: Copy + PartialEq + std::fmt::Debug + 'static;

    fn setting_specs(&self) -> &'static [SettingSpec<Self>];

    fn stored_value(&self, document: &Document, setting: Self::SettingId) -> Option<Data>;

    fn write_in(&self, edited: &mut EditScope<'_>, setting: Self::SettingId, value: Option<Data>);

    fn exists(&self, document: &Document) -> bool;

    /// What the schema says of a setting; None where the object's own rows say it all.
    fn described(&self, _setting: Self::SettingId) -> Option<&'static Described> {
        None
    }

    /// What the object's own row says of a setting where the object stands; None for an object that does not yet
    /// describe the setting, whose page keeps its facts in the setting's spec.
    fn row_facts(&self, _document: &Document, _setting: Self::SettingId) -> Option<RowFacts> {
        None
    }

    /// The labels a setting's field shows, where its target names its fields its own way, such as a part of a sound's
    /// by the part; None for a field that shows its row's label.
    fn field_labels(&self, _facts: &RowFacts) -> Option<FieldLabels> {
        None
    }

    /// How the target draws a row's gauge, where its columns are narrow or its gauges small; None for a full field.
    fn gauge_layout(&self, _facts: &RowFacts) -> Option<GaugeLayout> {
        None
    }

    /// The key of the target's loudness level, or of one part of its loudness ramp in or out (by the file format's way
    /// and part); None for a target with no loudness.
    fn loudness_key(&self, _ramp: Option<(&str, &str)>) -> Option<Self::SettingId> {
        None
    }

    /// The key of one part of one of the target's shapes, by the file format's shape and part; None for a target with
    /// no shapes.
    fn shape_key(&self, _shape: &str, _part: &str) -> Option<Self::SettingId> {
        None
    }

    /// The description of how a setting is shown: its own, else a plain one labelled by its key's text.
    fn setting_spec(&self, setting: Self::SettingId) -> SettingSpec<Self> {
        let entries = self.setting_specs().iter();
        let found = entries.copied().find(|each| each.setting == setting);
        found.unwrap_or(SettingSpec::new(setting, ""))
    }

    fn write(&self, app: &mut App, setting: Self::SettingId, value: Option<Data>) {
        self.write_all(app, vec![(setting, value)]);
    }

    fn write_all(&self, app: &mut App, written: Vec<(Self::SettingId, Option<Data>)>) {
        let song = app.document.current_song_name().to_string();
        app.document.change_set(|setlist| {
            let mut edited = EditScope { setlist, song: &song };
            for (setting, value) in written {
                self.write_in(&mut edited, setting, value);
            }
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScaleRef {
    pub name: String,
}

/// One of the current song's draws, AD to HD, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawRef {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstrumentRef {
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackRef {
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneRef {
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipRef {
    pub scene: usize,
    pub track: String,
}

impl TrackRef {
    /// Stores the settings of the track's built-in generator of a kind, or takes it out with None.
    pub fn write_built_in_in(
        &self,
        edited: &mut EditScope<'_>,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) {
        if let Some(track) = edited.song().and_then(|song| song.track_mut(&self.name)) {
            // The settings come from the track's own, changed through one generator's setter, which checked them.
            let _ = track.set_built_in(kind, settings);
        }
    }

    pub fn named(name: &str) -> TrackRef {
        TrackRef { name: name.to_string() }
    }

    pub fn track_in<'a>(&self, song: &'a Song) -> Option<&'a Track> {
        song.track(&self.name)
    }
}

impl SceneRef {
    pub fn scene_in<'a>(&self, song: &'a Song) -> Option<&'a Scene> {
        song.scenes().get(self.index)
    }
}

impl ClipRef {
    pub fn scene_ref(&self) -> SceneRef {
        SceneRef { index: self.scene }
    }

    pub fn track_ref(&self) -> TrackRef {
        TrackRef::named(&self.track)
    }

    pub fn clip_in<'a>(&self, song: &'a Song) -> Option<&'a ClipSlot> {
        self.scene_ref().scene_in(song)?.clip_slot(&self.track)
    }
}

impl SettingsTarget for SetRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<SetRef>] {
        setting_specs::set::SETTINGS
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        Setlist::layout().row(setting)?.value.own(document.setlist()).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let Some(row) = Setlist::layout().row(setting) else { return };
        // A page's controls offer only values the setting holds, so the set's check passes them.
        let _ = row.value.store(edited.setlist, &PlainValue::of(value.as_ref()));
    }

    fn exists(&self, _document: &Document) -> bool {
        true
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let set = document.setlist();
        Some(RowFacts::of(&Setlist::layout().row(setting)?, set, &(), &set.with_settings_only()))
    }
}

impl SettingsTarget for ScaleRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<ScaleRef>] {
        setting_specs::scale::SETTINGS
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let scale = document.setlist().named_scale(&self.name)?;
        NamedScale::row(setting)?.value.own(scale).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let Some(scale) = edited.setlist.named_scale_mut(&self.name) else { return };
        let Some(row) = NamedScale::row(setting) else { return };
        // A page's controls offer only values the setting holds, so the scale's check passes them.
        let _ = row.value.store(scale, &PlainValue::of(value.as_ref()));
    }

    fn exists(&self, document: &Document) -> bool {
        document.setlist().named_scale(&self.name).is_some()
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let scale = document.setlist().named_scale(&self.name)?;
        Some(RowFacts::of(&NamedScale::row(setting)?, scale, &(), scale))
    }
}

impl DrawRef {
    /// Changes the draw through its song in one step that undo takes back whole, its slots then held within its values;
    /// a change leaving its values out of order is refused in its text.
    pub fn change(&self, app: &mut App, change: impl FnOnce(&mut Draw) -> Result<(), Refusal>) {
        let song = app.document.current_song_name().to_string();
        let mut refusal = None;
        app.document.change_set(|setlist| {
            let mut edited = EditScope { setlist, song: &song };
            refusal = self.changed_in(&mut edited, change).err();
        });
        if let Some(refusal) = refusal {
            app.refuse(&refusal);
        }
    }

    fn changed_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Draw) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        edited.song().map_or(Ok(()), |song| song.change_draw(&self.name, change))
    }
}

/// A change to a draw storing a value through the row of one of its settings.
fn stored_in_draw(
    setting: SettingId,
    value: Option<Data>,
) -> impl FnOnce(&mut Draw) -> Result<(), Refusal> {
    move |draw| match Draw::layout().row(setting) {
        Some(row) => row.value.store(draw, &PlainValue::of(value.as_ref())),
        None => Ok(()),
    }
}

impl SettingsTarget for DrawRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<DrawRef>] {
        setting_specs::draw::SETTINGS
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let draw = document.song().draw(&self.name);
        Draw::layout().row(setting)?.value.own(&draw).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        // Values out of order are refused on the page, which stores through write.
        let _ = self.changed_in(edited, stored_in_draw(setting, value));
    }

    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        self.change(app, stored_in_draw(setting, value));
    }

    fn exists(&self, _document: &Document) -> bool {
        true
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let draw = document.song().draw(&self.name);
        Some(RowFacts::of(&Draw::layout().row(setting)?, &draw, &(), &draw))
    }
}

/// A value stored through the instrument's row of a setting, which refuses what the setting does not take.
fn stored_in_instrument(
    setting: SettingId,
    value: Option<Data>,
) -> impl FnOnce(&mut Instrument) -> Result<(), Refusal> {
    move |instrument| match Instrument::layout().row(setting) {
        Some(row) => row.value.store(instrument, &PlainValue::of(value.as_ref())),
        None => Ok(()),
    }
}

impl InstrumentRef {
    pub fn instrument<'a>(&self, app: &'a App) -> Option<&'a Instrument> {
        app.document.setlist().instrument(&self.name)
    }

    /// Changes the instrument in one step that undo takes back whole, through its own setters and its song's checks; a
    /// refusal is said on the status line, and nothing changes.
    pub fn change(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut Instrument) -> Result<(), Refusal>,
    ) {
        let mut refused = None;
        app.document.change_set_where(|setlist| {
            refused = setlist.change_instrument(&self.name, change).err();
            refused.is_none()
        });
        if let Some(refusal) = refused {
            app.refuse(&refusal);
        }
    }

    /// Stores the instrument's built-in sound whole, as the sound's fields change it.
    pub fn write_sound(&self, app: &mut App, sound: &Data) {
        self.change(app, |instrument| instrument.set(&SOUND, Some(SynthSound::from_data(sound))));
    }
}

impl SettingsTarget for InstrumentRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<InstrumentRef>] {
        setting_specs::instrument::SETTINGS
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let instrument = document.setlist().instrument(&self.name)?;
        Instrument::layout().row(setting)?.value.own(instrument).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        // A page's controls offer only values the setting holds, so the instrument's check passes them.
        let _ = edited.setlist.change_instrument(&self.name, stored_in_instrument(setting, value));
    }

    /// Stores a value through the song's checks, a refusal said on the status line.
    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        self.change(app, stored_in_instrument(setting, value));
    }

    fn exists(&self, document: &Document) -> bool {
        document.setlist().instrument(&self.name).is_some()
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let setlist = document.setlist();
        let instrument = setlist.instrument(&self.name)?;
        let around = setlist.instrument_context(&self.name)?;
        Some(RowFacts::of(&Instrument::layout().row(setting)?, instrument, &around, instrument))
    }
}

impl SettingsTarget for SongRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<SongRef>] {
        setting_specs::song::SETTINGS
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        Song::row(setting)?.value.own(document.song()).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let Some(row) = Song::row(setting) else { return };
        if let Some(song) = edited.song() {
            // A page's controls offer only values the setting holds, so the song's check passes them.
            let _ = row.value.store(song, &PlainValue::of(value.as_ref()));
        }
    }

    fn exists(&self, _document: &Document) -> bool {
        true
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let song = document.song();
        let around = SongContext { set: document.setlist() };
        Some(RowFacts::of(&Song::row(setting)?, song, &around, &song.with_settings_only()))
    }
}

impl SettingsTarget for TrackRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<TrackRef>] {
        setting_specs::track::SETTINGS
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let track = self.track_in(document.song())?;
        Track::row(setting)?.value.own(track).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let Some(track) = edited.song().and_then(|song| song.track_mut(&self.name)) else {
            return;
        };
        let Some(row) = Track::row(setting) else { return };
        // A page's controls offer only values the setting holds, so the track's check passes them.
        let _ = row.value.store(track, &PlainValue::of(value.as_ref()));
    }

    fn exists(&self, document: &Document) -> bool {
        self.track_in(document.song()).is_some()
    }

    /// The track's loudness level; a track has no loudness ramps.
    fn loudness_key(&self, ramp: Option<(&str, &str)>) -> Option<SettingId> {
        ramp.is_none().then(|| track::VELOCITY.id())
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let row = Track::row(setting)?;
        let song = document.song();
        let track = self.track_in(song)?;
        Some(RowFacts::of(&row, track, &TrackContext { song }, track))
    }
}

impl SettingsTarget for SceneRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<SceneRef>] {
        setting_specs::scene::SETTINGS
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let scene = self.scene_in(document.song())?;
        Scene::row(setting)?.value.own(scene).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let Some(scene) = edited.song().and_then(|song| song.scene_mut(self.index)) else {
            return;
        };
        let Some(row) = Scene::row(setting) else { return };
        // A page's controls offer only values the setting holds, so the scene's check passes them.
        let _ = row.value.store(scene, &PlainValue::of(value.as_ref()));
    }

    fn exists(&self, document: &Document) -> bool {
        self.scene_in(document.song()).is_some()
    }

    fn loudness_key(&self, ramp: Option<(&str, &str)>) -> Option<SettingId> {
        scene::loudness_key(ramp)
    }

    fn shape_key(&self, shape: &str, part: &str) -> Option<SettingId> {
        scene::shape_key(shape, part)
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let row = Scene::row(setting)?;
        let song = document.song();
        let scene = self.scene_in(song)?;
        let around = SceneContext { set: document.setlist(), song };
        Some(RowFacts::of(&row, scene, &around, &scene.with_settings_only()))
    }
}

impl SettingsTarget for ClipRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<ClipRef>] {
        setting_specs::clip::SETTINGS
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let clip = self.clip_in(document.song())?;
        ClipSlot::row(setting)?.value.own(clip).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let clip = edited
            .song()
            .and_then(|song| song.scene_mut(self.scene))
            .and_then(|scene| scene.clip_slot_mut(&self.track));
        let Some(row) = ClipSlot::row(setting) else { return };
        if let Some(clip) = clip {
            // A page's controls offer only values the setting holds, so the clip's check passes them.
            let _ = row.value.store(clip, &PlainValue::of(value.as_ref()));
        }
    }

    fn exists(&self, document: &Document) -> bool {
        self.clip_in(document.song()).is_some()
    }

    /// A clip's loudness is the scene's settings, written under the same words.
    fn loudness_key(&self, ramp: Option<(&str, &str)>) -> Option<SettingId> {
        scene::loudness_key(ramp)
    }

    /// A clip's shapes are the scene's settings, written under the same words.
    fn shape_key(&self, shape: &str, part: &str) -> Option<SettingId> {
        scene::shape_key(shape, part)
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let row = ClipSlot::row(setting)?;
        let song = document.song();
        let clip = self.clip_in(song)?;
        let around =
            ClipContext { set: document.setlist(), song, scene: self.scene, track: &self.track };
        Some(RowFacts::of(&row, clip, &around, clip))
    }
}

impl ClipRef {
    /// Stores the settings of the clip's built-in generator of a kind, or takes it out with None.
    pub fn write_built_in_in(
        &self,
        edited: &mut EditScope<'_>,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) {
        let clip = edited
            .song()
            .and_then(|song| song.scene_mut(self.scene))
            .and_then(|scene| scene.clip_slot_mut(&self.track));
        if let Some(clip) = clip {
            // The settings come from the clip's own, changed through one generator's setter, which checked them.
            let _ = clip.set_built_in(kind, settings);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeneratorOwner {
    Track(TrackRef),
    Scene(SceneRef),
    Clip(ClipRef),
}

impl GeneratorOwner {
    /// The chains the holder lists, as the settings library holds them.
    pub fn chains(&self, document: &Document) -> Option<Data> {
        match self {
            GeneratorOwner::Track(held) => held.stored_value(document, track::CHAINS.id()),
            GeneratorOwner::Scene(scene) => scene.stored_value(document, scene::CHAINS.id()),
            GeneratorOwner::Clip(held) => held.stored_value(document, clip::CHAINS.id()),
        }
    }

    pub fn set_chains(&self, app: &mut App, chains: Option<Data>) {
        match self {
            GeneratorOwner::Track(held) => held.write(app, track::CHAINS.id(), chains),
            GeneratorOwner::Scene(scene) => scene.write(app, scene::CHAINS.id(), chains),
            GeneratorOwner::Clip(held) => held.write(app, clip::CHAINS.id(), chains),
        }
    }

    /// The draws the holder starts again, where the holder can; None for a track.
    pub fn draws_reset(&self, document: &Document) -> Option<Data> {
        match self {
            GeneratorOwner::Track(_) => None,
            GeneratorOwner::Scene(held) => held.stored_value(document, scene::RESET_DRAWS.id()),
            GeneratorOwner::Clip(held) => held.stored_value(document, clip::RESET_DRAWS.id()),
        }
    }

    /// Whether the holder can start draws again: a scene or a clip.
    pub fn resets_draws(&self) -> bool {
        !matches!(self, GeneratorOwner::Track(_))
    }

    pub fn set_draws_reset(&self, app: &mut App, draws: Option<Data>) {
        match self {
            GeneratorOwner::Track(_) => {}
            GeneratorOwner::Scene(held) => held.write(app, scene::RESET_DRAWS.id(), draws),
            GeneratorOwner::Clip(held) => held.write(app, clip::RESET_DRAWS.id(), draws),
        }
    }

    /// The settings of the holder's built-in generator of a kind; None where it builds in none, as a scene never does.
    pub fn built_in(&self, song: &Song, kind: &str) -> Option<GeneratorSettings> {
        match self {
            GeneratorOwner::Track(track) => track.track_in(song)?.built_in(kind),
            GeneratorOwner::Scene(_) => None,
            GeneratorOwner::Clip(clip) => clip.clip_in(song)?.built_in(kind),
        }
    }

    pub fn write_built_in_in(
        &self,
        edited: &mut EditScope<'_>,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) {
        match self {
            GeneratorOwner::Track(track) => track.write_built_in_in(edited, kind, settings),
            GeneratorOwner::Scene(_) => {}
            GeneratorOwner::Clip(clip) => clip.write_built_in_in(edited, kind, settings),
        }
    }

    pub fn exists(&self, song: &Song) -> bool {
        match self {
            GeneratorOwner::Track(track) => track.track_in(song).is_some(),
            GeneratorOwner::Scene(scene) => scene.scene_in(song).is_some(),
            GeneratorOwner::Clip(clip) => clip.clip_in(song).is_some(),
        }
    }

    pub fn follow_renames(&mut self, renames: &Renames) {
        match self {
            GeneratorOwner::Track(track) => {
                follow_name(&mut track.name, SetSectionWords::TRACKS, renames);
            }
            GeneratorOwner::Scene(scene) => scene.index = renames.scene_index(scene.index),
            GeneratorOwner::Clip(clip) => {
                clip.scene = renames.scene_index(clip.scene);
                follow_name(&mut clip.track, SetSectionWords::TRACKS, renames);
            }
        }
    }

    /// The kind of the track it is on, or Normal for a scene, which is on every track.
    pub fn track_kind(&self, song: &Song) -> TrackType {
        let track = match self {
            GeneratorOwner::Track(track) => track.track_in(song),
            GeneratorOwner::Clip(clip) => song.track(&clip.track),
            GeneratorOwner::Scene(_) => None,
        };
        track.map_or(TrackType::Normal, |held| held.get(&track::TRACK_TYPE))
    }
}
