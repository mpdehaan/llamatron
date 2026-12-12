// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The things that settings belong to, and how their settings are read and written.

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings as _};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip::{self, ClipContext, ClipSlot};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::{Instrument, InstrumentContext, SOUND};
use llamatron_model::objects::named::NamedScale;
use llamatron_model::objects::scene::{self, Scene, SceneContext};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{Draw, Song, SongContext};
use llamatron_model::objects::track::{self, Track, TrackContext};
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::names;
use llamatron_synthesis::mixers::{MixerChannel, MixerPlace};
use llamatron_synthesis::synth::sound::SynthSound;

use crate::document::history::Renames;
use crate::document::Document;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::setting_specs;
use crate::page_core::page::follow_name;
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// The labels of a setting's field: its full label, which titles its prompt or picker, and the label its column shows.
pub(crate) struct FieldLabels {
    pub(crate) full: String,
    pub(crate) shown: String,
}

pub(crate) struct EditScope<'a> {
    pub(crate) setlist: &'a mut Setlist,
    pub(crate) song: &'a str,
}

impl EditScope<'_> {
    pub(crate) fn song(&mut self) -> Option<&mut Song> {
        self.setlist.song_mut(self.song)
    }
}

pub(crate) trait SettingsTarget: Clone + 'static {
    /// How the target's settings are named: a moved object's typed key, else the setting's name in the file.
    type SettingId: Copy + PartialEq + std::fmt::Debug + 'static;

    fn setting_specs(&self) -> &'static [SettingSpec<Self>];

    fn stored_value(&self, document: &Document, setting: Self::SettingId) -> Option<Data>;

    fn write_in(&self, edited: &mut EditScope<'_>, setting: Self::SettingId, value: Option<Data>);

    fn exists(&self, document: &Document) -> bool;

    /// What the object's own row says of a setting where the object stands; None where the object is not there or has
    /// no such row.
    fn row_facts(&self, document: &Document, setting: Self::SettingId) -> Option<ResolvedRow>;

    /// The labels a setting's field shows: its row's short label where it has one, its full label titling its prompt;
    /// None for a field that shows its row's label. A target that names its fields its own way, such as a part of a
    /// sound's by the part, says so.
    fn field_labels(&self, facts: &ResolvedRow) -> Option<FieldLabels> {
        let shown = facts.short_label?.to_string();
        Some(FieldLabels { full: facts.label.to_string(), shown })
    }

    /// How the target draws a row's gauge, where its columns are narrow or its gauges small; None for a full field.
    fn gauge_layout(&self, _facts: &ResolvedRow) -> Option<GaugeLayout> {
        None
    }

    /// The track, scene or clip the target is, whose settings edited on a page of their own open there; None for any
    /// other object.
    fn generator_owner(&self) -> Option<GeneratorOwner> {
        None
    }

    /// The description of how a setting is shown: its own, else a plain one.
    fn setting_spec(&self, setting: Self::SettingId) -> SettingSpec<Self> {
        let entries = self.setting_specs().iter();
        let found = entries.copied().find(|each| each.setting == setting);
        found.unwrap_or(SettingSpec::hints(setting))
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

/// A target whose object lists its settings in its layout, so that its settings are read, written and described through
/// the object's rows, written once below for every such target.
pub(crate) trait LayoutObjectTarget: Clone + 'static {
    type Object: for<'a> HasLayout<Self::Context<'a>>;
    /// Where the object stands, which its rows read.
    type Context<'a>;

    /// How the target's page draws those of its settings it draws its own way.
    fn setting_specs(&self) -> &'static [SettingSpec<Self>]
    where
        Self: SettingsTarget;

    /// The object, and where it stands; None where the document holds no such object.
    fn object<'a>(
        &'a self,
        document: &'a Document,
    ) -> Option<(Cow<'a, Self::Object>, Self::Context<'a>)>;

    /// Changes the object in the set being edited through its own setters, or says why it refused the change; nothing
    /// where the set holds no such object.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Self::Object) -> Result<(), Refusal>,
    ) -> Result<(), String>;

    /// The track, scene or clip the target is; None for any other object.
    fn generator_owner(&self) -> Option<GeneratorOwner> {
        None
    }

    /// Changes the object in one step that undo takes back whole; a refusal is said on the status line, and nothing
    /// changes.
    fn change(&self, app: &mut App, change: impl FnOnce(&mut Self::Object) -> Result<(), Refusal>) {
        let song = app.document.current_song_name().to_string();
        let mut refused = None;
        app.document.change_set_where(|setlist| {
            let mut edited = EditScope { setlist, song: &song };
            refused = self.change_in(&mut edited, change).err();
            refused.is_none()
        });
        if let Some(refusal) = refused {
            app.refuse(&refusal);
        }
    }
}

/// The object's row of a setting, its context standing wherever the caller's does.
fn layout_row<'a, T: LayoutObjectTarget>(
    setting: SettingId,
) -> Option<SettingRow<T::Object, T::Context<'a>>> {
    <T::Object as HasLayout<T::Context<'a>>>::layout().row(setting)
}

/// A change to an object storing a value through its row of a setting.
fn stored_through<T: LayoutObjectTarget>(
    setting: SettingId,
    value: Option<Data>,
) -> impl FnOnce(&mut T::Object) -> Result<(), Refusal> {
    move |object| match layout_row::<T>(setting) {
        Some(row) => row.value.store(object, &PlainValue::of(value.as_ref())),
        None => Ok(()),
    }
}

impl<T: LayoutObjectTarget> SettingsTarget for T {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<T>] {
        LayoutObjectTarget::setting_specs(self)
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let (object, _) = self.object(document)?;
        layout_row::<T>(setting)?.value.own(&object).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        // A page's controls offer only values the setting holds, so the object's check passes them.
        let _ = self.change_in(edited, stored_through::<T>(setting, value));
    }

    /// Stores a value through the object's checks, a refusal said on the status line.
    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        self.change(app, stored_through::<T>(setting, value));
    }

    fn exists(&self, document: &Document) -> bool {
        self.object(document).is_some()
    }

    fn generator_owner(&self) -> Option<GeneratorOwner> {
        LayoutObjectTarget::generator_owner(self)
    }

    /// The row's facts, the object's default worked out on an object of its settings alone.
    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow> {
        let (object, context) = self.object(document)?;
        let row = layout_row::<T>(setting)?;
        let settings_only = <T::Object as HasLayout<T::Context<'_>>>::of(object.settings().clone());
        Some(ResolvedRow::of(&row, &object, &context, &settings_only))
    }
}

/// A change in place to an object the set holds, its refusal as text.
fn changed<O>(
    object: Option<&mut O>,
    change: impl FnOnce(&mut O) -> Result<(), Refusal>,
) -> Result<(), String> {
    object.map_or(Ok(()), |object| change(object).map_err(Refusal::into_message))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SetRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScaleRef {
    pub(crate) name: String,
}

/// One of the current song's draws, AD to HD, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DrawRef {
    pub(crate) name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InstrumentRef {
    pub(crate) name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SongRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TrackRef {
    pub(crate) name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SceneRef {
    pub(crate) index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ClipRef {
    pub(crate) scene: usize,
    pub(crate) track: String,
}

impl TrackRef {
    /// Stores the settings of the track's built-in generator of a kind, or takes it out with None.
    pub(crate) fn write_built_in_in(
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

    pub(crate) fn named(name: &str) -> TrackRef {
        TrackRef { name: name.to_string() }
    }

    pub(crate) fn track_in<'a>(&self, song: &'a Song) -> Option<&'a Track> {
        song.track(&self.name)
    }
}

impl SceneRef {
    pub(crate) fn scene_in<'a>(&self, song: &'a Song) -> Option<&'a Scene> {
        song.scenes().get(self.index)
    }

    /// The scene's name, or Scene and its number where it is left unnamed.
    pub(crate) fn name_in(&self, song: &Song) -> String {
        let own = self.scene_in(song).and_then(|scene| scene.own(&scene::NAME));
        own.unwrap_or_else(|| {
            named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, (self.index + 1).into())])
        })
    }
}

impl ClipRef {
    pub(crate) fn scene_ref(&self) -> SceneRef {
        SceneRef { index: self.scene }
    }

    pub(crate) fn track_ref(&self) -> TrackRef {
        TrackRef::named(&self.track)
    }

    pub(crate) fn clip_in<'a>(&self, song: &'a Song) -> Option<&'a ClipSlot> {
        self.scene_ref().scene_in(song)?.clip_slot(&self.track)
    }
}

impl LayoutObjectTarget for SetRef {
    type Object = Setlist;
    type Context<'a> = ();

    fn setting_specs(&self) -> &'static [SettingSpec<SetRef>] {
        setting_specs::set::SETTINGS
    }

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Setlist>, ())> {
        Some((Cow::Borrowed(document.setlist()), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Setlist) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        changed(Some(&mut *edited.setlist), change)
    }
}

impl LayoutObjectTarget for ScaleRef {
    type Object = NamedScale;
    type Context<'a> = ();

    fn setting_specs(&self) -> &'static [SettingSpec<ScaleRef>] {
        setting_specs::scale::SETTINGS
    }

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, NamedScale>, ())> {
        Some((Cow::Borrowed(document.setlist().named_scale(&self.name)?), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut NamedScale) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        changed(edited.setlist.named_scale_mut(&self.name), change)
    }
}

impl LayoutObjectTarget for DrawRef {
    type Object = Draw;
    type Context<'a> = ();

    fn setting_specs(&self) -> &'static [SettingSpec<DrawRef>] {
        setting_specs::draw::SETTINGS
    }

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Draw>, ())> {
        Some((Cow::Owned(document.song().draw(&self.name)), ()))
    }

    /// The draw changes through its song: its slots are then held within its values, and values left out of order are
    /// refused.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Draw) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        edited.song().map_or(Ok(()), |song| song.change_draw(&self.name, change))
    }
}

impl InstrumentRef {
    pub(crate) fn instrument<'a>(&self, app: &'a App) -> Option<&'a Instrument> {
        app.document.setlist().instrument(&self.name)
    }

    /// Stores the instrument's built-in sound whole, as the sound's fields change it.
    pub(crate) fn write_sound(&self, app: &mut App, sound: &Data) {
        self.change(app, |instrument| instrument.set(&SOUND, Some(SynthSound::from_data(sound))));
    }
}

impl LayoutObjectTarget for InstrumentRef {
    type Object = Instrument;
    type Context<'a> = InstrumentContext<'a>;

    fn setting_specs(&self) -> &'static [SettingSpec<InstrumentRef>] {
        setting_specs::instrument::SETTINGS
    }

    fn object<'a>(
        &'a self,
        document: &'a Document,
    ) -> Option<(Cow<'a, Instrument>, InstrumentContext<'a>)> {
        let setlist = document.setlist();
        let instrument = setlist.instrument(&self.name)?;
        Some((Cow::Borrowed(instrument), setlist.instrument_context(&self.name)?))
    }

    /// The instrument changes through its song's checks.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Instrument) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        edited.setlist.change_instrument(&self.name, change)
    }
}

impl LayoutObjectTarget for SongRef {
    type Object = Song;
    type Context<'a> = SongContext<'a>;

    fn setting_specs(&self) -> &'static [SettingSpec<SongRef>] {
        setting_specs::song::SETTINGS
    }

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Song>, SongContext<'a>)> {
        Some((Cow::Borrowed(document.song()), SongContext { set: document.setlist() }))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Song) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        changed(edited.song(), change)
    }
}

impl LayoutObjectTarget for TrackRef {
    type Object = Track;
    type Context<'a> = TrackContext<'a>;

    fn setting_specs(&self) -> &'static [SettingSpec<TrackRef>] {
        setting_specs::track::SETTINGS
    }

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Track>, TrackContext<'a>)> {
        let song = document.song();
        Some((Cow::Borrowed(self.track_in(song)?), TrackContext { song }))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Track) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        changed(edited.song().and_then(|song| song.track_mut(&self.name)), change)
    }

    fn generator_owner(&self) -> Option<GeneratorOwner> {
        Some(GeneratorOwner::Track(self.clone()))
    }
}

impl LayoutObjectTarget for SceneRef {
    type Object = Scene;
    type Context<'a> = SceneContext<'a>;

    fn setting_specs(&self) -> &'static [SettingSpec<SceneRef>] {
        setting_specs::scene::SETTINGS
    }

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Scene>, SceneContext<'a>)> {
        let song = document.song();
        let around = SceneContext { set: document.setlist(), song };
        Some((Cow::Borrowed(self.scene_in(song)?), around))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Scene) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        changed(edited.song().and_then(|song| song.scene_mut(self.index)), change)
    }

    fn generator_owner(&self) -> Option<GeneratorOwner> {
        Some(GeneratorOwner::Scene(*self))
    }
}

impl LayoutObjectTarget for ClipRef {
    type Object = ClipSlot;
    type Context<'a> = ClipContext<'a>;

    fn setting_specs(&self) -> &'static [SettingSpec<ClipRef>] {
        setting_specs::clip::SETTINGS
    }

    fn object<'a>(
        &'a self,
        document: &'a Document,
    ) -> Option<(Cow<'a, ClipSlot>, ClipContext<'a>)> {
        let song = document.song();
        let around =
            ClipContext { set: document.setlist(), song, scene: self.scene, track: &self.track };
        Some((Cow::Borrowed(self.clip_in(song)?), around))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut ClipSlot) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        let clip = edited
            .song()
            .and_then(|song| song.scene_mut(self.scene))
            .and_then(|scene| scene.clip_slot_mut(&self.track));
        changed(clip, change)
    }

    fn generator_owner(&self) -> Option<GeneratorOwner> {
        Some(GeneratorOwner::Clip(self.clone()))
    }
}

/// One of the current song's mixers as the mixers page edits it: its Volume, Mute and Character drawn from its rows,
/// each stored through the mixer's object back into the song.
impl LayoutObjectTarget for MixerPlace {
    type Object = MixerChannel;
    type Context<'a> = ();

    fn setting_specs(&self) -> &'static [SettingSpec<MixerPlace>] {
        &[]
    }

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, MixerChannel>, ())> {
        Some((Cow::Owned(document.song().mixer(*self)), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut MixerChannel) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        let Some(song) = edited.song() else {
            return Ok(());
        };
        let mut mixer = song.mixer(*self);
        change(&mut mixer).map_err(Refusal::into_message)?;
        song.set_mixer(*self, &mixer);
        Ok(())
    }
}

/// An object a page or dialog holds itself, which nothing saves, such as the choices of a pattern about to be made.
pub(crate) trait LocalObject: HasLayout {
    /// How its page or dialog draws those of its settings it draws its own way.
    fn setting_specs() -> &'static [SettingSpec<LocalObjectTarget<Self>>];
}

/// An object a page or dialog holds itself: its settings are read from it and stored in it through its rows, the set
/// untouched.
pub(crate) struct LocalObjectTarget<O> {
    object: Rc<RefCell<O>>,
}

impl<O> Clone for LocalObjectTarget<O> {
    fn clone(&self) -> LocalObjectTarget<O> {
        LocalObjectTarget { object: Rc::clone(&self.object) }
    }
}

impl<O: LocalObject> LocalObjectTarget<O> {
    pub(crate) fn holding(object: O) -> LocalObjectTarget<O> {
        LocalObjectTarget { object: Rc::new(RefCell::new(object)) }
    }

    /// The object as it now stands.
    pub(crate) fn object(&self) -> O {
        self.object.borrow().clone()
    }
}

impl<O: LocalObject> LayoutObjectTarget for LocalObjectTarget<O> {
    type Object = O;
    type Context<'a> = ();

    fn setting_specs(&self) -> &'static [SettingSpec<LocalObjectTarget<O>>] {
        O::setting_specs()
    }

    fn object<'a>(&'a self, _document: &'a Document) -> Option<(Cow<'a, O>, ())> {
        Some((Cow::Owned(self.object()), ()))
    }

    fn change_in(
        &self,
        _edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut O) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        changed(Some(&mut *self.object.borrow_mut()), change)
    }

    /// Changes the object alone, the set and its undo untouched; a refusal is said on the status line.
    fn change(&self, app: &mut App, change: impl FnOnce(&mut O) -> Result<(), Refusal>) {
        if let Err(refusal) = changed(Some(&mut *self.object.borrow_mut()), change) {
            app.refuse(&refusal);
        }
    }
}

impl ClipRef {
    /// Stores the settings of the clip's built-in generator of a kind, or takes it out with None.
    pub(crate) fn write_built_in_in(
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
pub(crate) enum GeneratorOwner {
    Track(TrackRef),
    Scene(SceneRef),
    Clip(ClipRef),
}

impl GeneratorOwner {
    /// The chains the holder lists, as the settings library holds them.
    pub(crate) fn chains(&self, document: &Document) -> Option<Data> {
        match self {
            GeneratorOwner::Track(held) => held.stored_value(document, track::CHAINS.id()),
            GeneratorOwner::Scene(scene) => scene.stored_value(document, scene::CHAINS.id()),
            GeneratorOwner::Clip(held) => held.stored_value(document, clip::CHAINS.id()),
        }
    }

    pub(crate) fn set_chains(&self, app: &mut App, chains: Option<Data>) {
        match self {
            GeneratorOwner::Track(held) => held.write(app, track::CHAINS.id(), chains),
            GeneratorOwner::Scene(scene) => scene.write(app, scene::CHAINS.id(), chains),
            GeneratorOwner::Clip(held) => held.write(app, clip::CHAINS.id(), chains),
        }
    }

    /// The settings of the holder's built-in generator of a kind; None where it builds in none, as a scene never does.
    pub(crate) fn built_in(&self, song: &Song, kind: &str) -> Option<GeneratorSettings> {
        match self {
            GeneratorOwner::Track(track) => track.track_in(song)?.built_in(kind),
            GeneratorOwner::Scene(_) => None,
            GeneratorOwner::Clip(clip) => clip.clip_in(song)?.built_in(kind),
        }
    }

    pub(crate) fn write_built_in_in(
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

    pub(crate) fn exists(&self, song: &Song) -> bool {
        match self {
            GeneratorOwner::Track(track) => track.track_in(song).is_some(),
            GeneratorOwner::Scene(scene) => scene.scene_in(song).is_some(),
            GeneratorOwner::Clip(clip) => clip.clip_in(song).is_some(),
        }
    }

    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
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

    /// The crumbs of the holder's own page: the arrangement's, then the track, the scene or the clip by its name.
    pub(crate) fn crumbs(&self, app: &App) -> Vec<String> {
        let crumb = match self {
            GeneratorOwner::Track(track) => {
                named(labels::MSG_TRACK_CRUMB, &[(fill::NAME, track.name.as_str().into())])
            }
            GeneratorOwner::Scene(scene) => {
                let name = scene.name_in(app.document.song());
                named(labels::MSG_SCENE_CRUMB, &[(fill::NAME, name.as_str().into())])
            }
            GeneratorOwner::Clip(clip) => {
                let scene = clip.scene_ref().name_in(app.document.song());
                let words = [
                    (fill::SCENE, scene.as_str().into()),
                    (fill::TRACK, clip.track.as_str().into()),
                ];
                named(labels::MSG_CLIP_CRUMB, &words)
            }
        };
        vec![labels::Crumb::ARRANGE.to_string(), crumb]
    }

    /// The kind of the track it is on, or Normal for a scene, which is on every track.
    pub(crate) fn track_kind(&self, song: &Song) -> TrackType {
        match self {
            GeneratorOwner::Track(track) => song.track_type(&track.name),
            GeneratorOwner::Clip(clip) => song.track_type(&clip.track),
            GeneratorOwner::Scene(_) => TrackType::Normal,
        }
    }
}
