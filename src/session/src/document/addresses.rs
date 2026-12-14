// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The addresses of the set's objects a page edits, such as a track by its name or a clip by its scene and track, and how
//! each finds its object and changes it.

use std::borrow::Cow;

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip::{self, ClipContext, ClipSlot};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::{Instrument, InstrumentContext};
use llamatron_model::objects::named::NamedScale;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scene::{self, Scene, SceneContext};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{Draw, Song, SongContext};
use llamatron_model::objects::track::{self, Track, TrackContext};
use llamatron_model::objects::track_type::TrackType;
use llamatron_synthesis::mixers::{MixerChannel, MixerPlace};

use crate::document::addressed::{changed, AddressedObject, EditScope};
use crate::document::history::Renames;
use crate::document::Document;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScaleRef {
    pub name: String,
}

/// A pattern of the set, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternRef {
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
    ) -> Result<(), String> {
        let track = edited.song().and_then(|song| song.track_mut(&self.name));
        changed(track, |track| track.set_built_in(kind, settings))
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

    /// The scene's name, or Scene and its number where it is left unnamed.
    pub fn name_in(&self, song: &Song) -> String {
        song.scene_name(self.index)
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

    /// Stores the settings of the clip's built-in generator of a kind, or takes it out with None.
    pub fn write_built_in_in(
        &self,
        edited: &mut EditScope<'_>,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), String> {
        let clip = edited
            .song()
            .and_then(|song| song.scene_mut(self.scene))
            .and_then(|scene| scene.clip_slot_mut(&self.track));
        changed(clip, |clip| clip.set_built_in(kind, settings))
    }
}

impl InstrumentRef {
    pub fn instrument<'a>(&self, document: &'a Document) -> Option<&'a Instrument> {
        document.setlist().instrument(&self.name)
    }
}

impl AddressedObject for SetRef {
    type Object = Setlist;

    type Context<'a> = ();

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Setlist>, ())> {
        Some((Cow::Borrowed(document.setlist()), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Setlist) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        changed(Some(&mut *edited.setlist), change)
    }
}

impl AddressedObject for ScaleRef {
    type Object = NamedScale;

    type Context<'a> = ();

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, NamedScale>, ())> {
        Some((Cow::Borrowed(document.setlist().named_scale(&self.name)?), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut NamedScale) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        changed(edited.setlist.named_scale_mut(&self.name), change)
    }
}

impl AddressedObject for PatternRef {
    type Object = Pattern;

    type Context<'a> = ();

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Pattern>, ())> {
        Some((Cow::Borrowed(document.setlist().pattern(&self.name)?), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Pattern) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        changed(edited.setlist.pattern_mut(&self.name), change)
    }
}

impl AddressedObject for DrawRef {
    type Object = Draw;

    type Context<'a> = ();

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Draw>, ())> {
        Some((Cow::Owned(document.song().draw(&self.name)), ()))
    }

    /// The draw changes through its song: its slots are then held within its values, and values left out of order are
    /// refused.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Draw) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        edited.song().map_or(Ok(()), |song| song.change_draw(&self.name, change))
    }
}

impl AddressedObject for InstrumentRef {
    type Object = Instrument;

    type Context<'a> = InstrumentContext<'a>;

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
        change: impl FnOnce(&mut Instrument) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        edited.setlist.change_instrument(&self.name, change)
    }
}

impl AddressedObject for SongRef {
    type Object = Song;

    type Context<'a> = SongContext<'a>;

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Song>, SongContext<'a>)> {
        Some((Cow::Borrowed(document.song()), SongContext { set: document.setlist() }))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Song) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        changed(edited.song(), change)
    }
}

impl AddressedObject for TrackRef {
    type Object = Track;

    type Context<'a> = TrackContext<'a>;

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Track>, TrackContext<'a>)> {
        let (set, song) = (document.setlist(), document.song());
        Some((Cow::Borrowed(self.track_in(song)?), TrackContext { set, song }))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Track) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        changed(edited.song().and_then(|song| song.track_mut(&self.name)), change)
    }
}

impl AddressedObject for SceneRef {
    type Object = Scene;

    type Context<'a> = SceneContext<'a>;

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, Scene>, SceneContext<'a>)> {
        let song = document.song();
        let around = SceneContext { set: document.setlist(), song };
        Some((Cow::Borrowed(self.scene_in(song)?), around))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Scene) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        changed(edited.song().and_then(|song| song.scene_mut(self.index)), change)
    }
}

impl AddressedObject for ClipRef {
    type Object = ClipSlot;

    type Context<'a> = ClipContext<'a>;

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
        change: impl FnOnce(&mut ClipSlot) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        let clip = edited
            .song()
            .and_then(|song| song.scene_mut(self.scene))
            .and_then(|scene| scene.clip_slot_mut(&self.track));
        changed(clip, change)
    }
}

/// One of the current song's mixers as the mixers page edits it: its Volume, Mute and Character drawn from its rows,
/// each stored through the mixer's object back into the song.
impl AddressedObject for MixerPlace {
    type Object = MixerChannel;

    type Context<'a> = ();

    fn object<'a>(&'a self, document: &'a Document) -> Option<(Cow<'a, MixerChannel>, ())> {
        Some((Cow::Owned(document.song().mixer(*self)), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut MixerChannel) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        let Some(song) = edited.song() else {
            return Ok(());
        };
        let mut mixer = song.mixer(*self);
        change(&mut mixer).map_err(ValueError::into_message)?;
        song.set_mixer(*self, &mixer);
        Ok(())
    }
}

/// The track, scene or clip whose generators a page lists and builds in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeneratorOwner {
    Track(TrackRef),
    Scene(SceneRef),
    Clip(ClipRef),
}

impl GeneratorOwner {
    /// The generators the holder lists, as the settings library holds them.
    pub fn stored_generators(&self, document: &Document) -> Option<Data> {
        match self {
            GeneratorOwner::Track(held) => held.stored_value(document, track::GENERATORS.id()),
            GeneratorOwner::Scene(scene) => scene.stored_value(document, scene::GENERATORS.id()),
            GeneratorOwner::Clip(held) => held.stored_value(document, clip::GENERATORS.id()),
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
    ) -> Result<(), String> {
        match self {
            GeneratorOwner::Track(track) => track.write_built_in_in(edited, kind, settings),
            GeneratorOwner::Scene(_) => Ok(()),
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
                renames.follow(&mut track.name, SetSectionWords::TRACKS);
            }
            GeneratorOwner::Scene(scene) => scene.index = renames.scene_index(scene.index),
            GeneratorOwner::Clip(clip) => {
                clip.scene = renames.scene_index(clip.scene);
                renames.follow(&mut clip.track, SetSectionWords::TRACKS);
            }
        }
    }

    /// The kind of the track it is on, or Normal for a scene, which is on every track.
    pub fn track_kind(&self, song: &Song) -> TrackType {
        match self {
            GeneratorOwner::Track(track) => song.track_type(&track.name),
            GeneratorOwner::Clip(clip) => song.track_type(&clip.track),
            GeneratorOwner::Scene(_) => TrackType::Normal,
        }
    }
}
