// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The things that settings belong to, and how their settings are read and written.

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasLayout;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::objects::{clip, scene, track};
use llamatron_session::document::addressed::{changed, stored_through, AddressedObject, EditScope};
use llamatron_session::document::addresses::{
    ClipRef, DrawRef, InstrumentRef, ScaleRef, SceneRef, SetRef, SongRef, TrackRef,
};
use llamatron_session::document::history::Renames;
use llamatron_session::document::Document;
use llamatron_synthesis::mixers::MixerPlace;

use crate::dialogs::MessageDialog;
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

pub(crate) trait SettingsTarget: Clone + 'static {
    /// How the target's settings are named: a moved object's typed key, else the setting's name in the file.
    type SettingId: Copy + PartialEq + std::fmt::Debug + 'static;

    fn setting_specs(&self) -> &'static [SettingSpec<Self>];

    fn stored_value(&self, document: &Document, setting: Self::SettingId) -> Option<Data>;

    /// Stores a value through the object's checks, a refusal said on the status line and nothing changed.
    fn write(&self, app: &mut App, setting: Self::SettingId, value: Option<Data>);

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
}

/// Changes the set in one step that undo takes back whole; a refusal is said on the status line, and nothing changes.
pub(crate) fn change_set(
    app: &mut App,
    change: impl FnOnce(&mut EditScope<'_>) -> Result<(), String>,
) {
    if let Err(refusal) = app.session.document.change_set_in(change) {
        app.refuse(&refusal);
    }
}

/// An addressed object as the tracker's pages draw and change it: how a page draws those of its settings it draws its own
/// way, the generator owner it is, and its change, said on the status line where refused.
pub(crate) trait LayoutObjectTarget: AddressedObject + Clone + 'static {
    /// How the target's page draws those of its settings it draws its own way.
    fn setting_specs(&self) -> &'static [SettingSpec<Self>]
    where
        Self: SettingsTarget;

    /// The track, scene or clip the target is; None for any other object.
    fn generator_owner(&self) -> Option<GeneratorOwner> {
        None
    }

    /// Changes the object in one step that undo takes back whole; a refusal is said on the status line, and nothing
    /// changes.
    fn change(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut Self::Object) -> Result<(), ValueError>,
    ) {
        change_set(app, |edited| self.change_in(edited, change));
    }
}

impl<T: LayoutObjectTarget> SettingsTarget for T {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<T>] {
        LayoutObjectTarget::setting_specs(self)
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        AddressedObject::stored_value(self, document, setting)
    }

    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        match self.refusal(&app.session.document, setting, value.as_ref()) {
            Some(Refused { title: Some(title), lines }) => {
                app.show_dialog(Box::new(MessageDialog::new(title, lines)));
            }
            Some(Refused { title: None, lines }) => app.refuse(&lines.concat()),
            None => self.change(app, stored_through::<T>(setting, value)),
        }
    }

    fn exists(&self, document: &Document) -> bool {
        AddressedObject::exists(self, document)
    }

    fn generator_owner(&self) -> Option<GeneratorOwner> {
        LayoutObjectTarget::generator_owner(self)
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow> {
        AddressedObject::row_facts(self, document, setting)
    }
}

impl LayoutObjectTarget for SetRef {
    fn setting_specs(&self) -> &'static [SettingSpec<SetRef>] {
        setting_specs::set::SETTINGS
    }
}

impl LayoutObjectTarget for ScaleRef {
    fn setting_specs(&self) -> &'static [SettingSpec<ScaleRef>] {
        &[]
    }
}

impl LayoutObjectTarget for DrawRef {
    fn setting_specs(&self) -> &'static [SettingSpec<DrawRef>] {
        &[]
    }
}

impl LayoutObjectTarget for InstrumentRef {
    fn setting_specs(&self) -> &'static [SettingSpec<InstrumentRef>] {
        setting_specs::instrument::SETTINGS
    }
}

impl LayoutObjectTarget for SongRef {
    fn setting_specs(&self) -> &'static [SettingSpec<SongRef>] {
        setting_specs::song::SETTINGS
    }
}

impl LayoutObjectTarget for TrackRef {
    fn setting_specs(&self) -> &'static [SettingSpec<TrackRef>] {
        &[]
    }

    fn generator_owner(&self) -> Option<GeneratorOwner> {
        Some(GeneratorOwner::Track(self.clone()))
    }
}

impl LayoutObjectTarget for SceneRef {
    fn setting_specs(&self) -> &'static [SettingSpec<SceneRef>] {
        setting_specs::scene::SETTINGS
    }

    fn generator_owner(&self) -> Option<GeneratorOwner> {
        Some(GeneratorOwner::Scene(*self))
    }
}

impl LayoutObjectTarget for ClipRef {
    fn setting_specs(&self) -> &'static [SettingSpec<ClipRef>] {
        &[]
    }

    fn generator_owner(&self) -> Option<GeneratorOwner> {
        Some(GeneratorOwner::Clip(self.clone()))
    }
}

impl LayoutObjectTarget for MixerPlace {
    fn setting_specs(&self) -> &'static [SettingSpec<MixerPlace>] {
        &[]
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

impl<O: LocalObject> AddressedObject for LocalObjectTarget<O> {
    type Object = O;
    type Context<'a> = ();

    fn object<'a>(&'a self, _document: &'a Document) -> Option<(Cow<'a, O>, ())> {
        Some((Cow::Owned(self.object()), ()))
    }

    fn change_in(
        &self,
        _edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut O) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        changed(Some(&mut *self.object.borrow_mut()), change)
    }
}

impl<O: LocalObject> LayoutObjectTarget for LocalObjectTarget<O> {
    fn setting_specs(&self) -> &'static [SettingSpec<LocalObjectTarget<O>>] {
        O::setting_specs()
    }

    /// Changes the object alone, the set and its undo untouched; a refusal is said on the status line.
    fn change(&self, app: &mut App, change: impl FnOnce(&mut O) -> Result<(), ValueError>) {
        if let Err(refusal) = changed(Some(&mut *self.object.borrow_mut()), change) {
            app.refuse(&refusal);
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
            GeneratorOwner::Track(held) => {
                AddressedObject::stored_value(held, document, track::CHAINS.id())
            }
            GeneratorOwner::Scene(scene) => {
                AddressedObject::stored_value(scene, document, scene::CHAINS.id())
            }
            GeneratorOwner::Clip(held) => {
                AddressedObject::stored_value(held, document, clip::CHAINS.id())
            }
        }
    }

    pub(crate) fn set_chains(&self, app: &mut App, chains: Option<Data>) {
        match self {
            GeneratorOwner::Track(held) => {
                SettingsTarget::write(held, app, track::CHAINS.id(), chains);
            }
            GeneratorOwner::Scene(scene) => {
                SettingsTarget::write(scene, app, scene::CHAINS.id(), chains);
            }
            GeneratorOwner::Clip(held) => {
                SettingsTarget::write(held, app, clip::CHAINS.id(), chains);
            }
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
    ) -> Result<(), String> {
        match self {
            GeneratorOwner::Track(track) => track.write_built_in_in(edited, kind, settings),
            GeneratorOwner::Scene(_) => Ok(()),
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
                let name = scene.name_in(app.session.document.song());
                named(labels::MSG_SCENE_CRUMB, &[(fill::NAME, name.as_str().into())])
            }
            GeneratorOwner::Clip(clip) => {
                let scene = clip.scene_ref().name_in(app.session.document.song());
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
