// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The addresses of the set's objects a page edits, such as a track by its name or a clip by its scene and track, and of
//! the global settings, and how each finds its object and changes it.

pub mod addressed;
pub mod effect_moves;
pub mod generator_address;
pub mod listed_generators;
pub mod listed_item;
pub mod musician_section;
pub mod pending_rows;
pub mod rows_address;
pub mod scope;
pub mod sound_addresses;
pub mod sound_resets;

use std::borrow::Cow;
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_synthesis::mixers::{MixerChannel, MixerPlace};
use llamatron_synthesis::synth::sound::SoundContext;

use crate::addresses::addressed::{changed, AddressedObject, SharedRows};
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::objects::clip::{self, ClipContext, ClipSlot};
use crate::objects::generators::GeneratorSettings;
use crate::objects::global::GlobalSettings;
use crate::objects::groove::factory::named_groove;
use crate::objects::groove::Groove;
use crate::objects::ids::TrackId;
use crate::objects::instrument::preset_choice::PresetChoice;
use crate::objects::instrument::sound::Sound;
use crate::objects::instrument::{Instrument, InstrumentContext};
use crate::objects::midi_devices::MidiDevice;
use crate::objects::pattern::{Pattern, PatternContext};
use crate::objects::scale::NamedScale;
use crate::objects::scene::{self, Scene, SceneContext};
use crate::objects::setlist::Setlist;
use crate::objects::song::{Draw, Song, SongContext};
use crate::objects::track::{self, Track, TrackContext};
use crate::objects::track_type::TrackType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetRef;

/// The global settings, which every set is edited under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlobalRef;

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

/// A groove the set names, its own or a factory groove, by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrooveRef {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstrumentRef {
    pub name: String,
}

/// The preset that a built-in synth's sound is, by its instrument's key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetRef {
    pub instrument: String,
}

/// The MIDI device that a track plays through, as the track plays it, by its instrument's key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRef {
    pub instrument: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongRef;

/// A track of the current song, by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackRef {
    pub id: TrackId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneRef {
    pub index: usize,
}

/// A clip of the current song, by its scene's place and its track's id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipRef {
    pub scene: usize,
    pub track: TrackId,
}

impl TrackRef {
    /// Stores the settings of the track's built-in generator of a kind, or takes it out with None; a tuning that they name
    /// for an instrument that a hand frets is stored in the instrument in place of the generator.
    pub fn write_built_in_in(
        &self,
        edited: &mut EditScope<'_>,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), ValueError> {
        let Some(song) = edited.song() else { return Ok(()) };
        let playing = self.track_in(song).and_then(|track| track.hand_playing(kind));
        let tuning_setting = playing.map(|(playing, _)| (playing.tuning)());
        let mut stored = settings.cloned();
        if let Some((setting, settings)) = tuning_setting.zip(stored.as_mut()) {
            if let Some(tuning) = settings.own(setting) {
                settings.unset(setting);
                song.change_instrument(self.id, |instrument| instrument.tune(tuning))?;
            }
        }
        changed(song.track_mut(self.id), |track| track.set_built_in(kind, stored.as_ref()))
    }

    pub fn track_in<'a>(&self, song: &'a Song) -> Option<&'a Track> {
        song.track(self.id)
    }
}

impl SceneRef {
    pub fn scene_in<'a>(&self, song: &'a Song) -> Option<&'a Scene> {
        song.scene(self.index)
    }
}

impl ClipRef {
    pub fn scene_ref(&self) -> SceneRef {
        SceneRef { index: self.scene }
    }

    pub fn clip_in<'a>(&self, song: &'a Song) -> Option<&'a ClipSlot> {
        self.scene_ref().scene_in(song)?.clip_slot(self.track)
    }

    /// The patterns the clip plays, in its list's order; None where the song has no such clip.
    pub fn patterns(&self, song: &Song) -> Option<Vec<String>> {
        Some(self.clip_in(song)?.get(&clip::PATTERNS))
    }

    /// Stores the settings of the clip's built-in generator of a kind, or takes it out with None.
    pub fn write_built_in_in(
        &self,
        edited: &mut EditScope<'_>,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), ValueError> {
        let clip = edited
            .song()
            .and_then(|song| song.scene_mut(self.scene))
            .and_then(|scene| scene.clip_slot_mut(self.track));
        changed(clip, |clip| clip.set_built_in(kind, settings))
    }
}

impl AddressedObject for SetRef {
    type Object = Setlist;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::Set(*self)
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, Setlist>, ())> {
        Some((Cow::Borrowed(scope.setlist()), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Setlist) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        changed(Some(&mut *edited.setlist), change)
    }
}

impl AddressedObject for GlobalRef {
    type Object = GlobalSettings;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::Global(*self)
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, GlobalSettings>, ())> {
        Some((Cow::Borrowed(scope.global()), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut GlobalSettings) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        changed(Some(&mut *edited.global), change)
    }
}

impl AddressedObject for ScaleRef {
    type Object = NamedScale;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::Scale(self.clone())
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, NamedScale>, ())> {
        Some((Cow::Borrowed(scope.setlist().named_scale(&self.name)?), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut NamedScale) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        changed(edited.setlist.named_scale_mut(&self.name), change)
    }
}

impl AddressedObject for PatternRef {
    type Object = Pattern;

    type Context<'a> = PatternContext<'a>;

    fn address(&self) -> RowsAddress {
        RowsAddress::Pattern(self.clone())
    }

    fn object<'a>(
        &'a self,
        scope: ReadScope<'a>,
    ) -> Option<(Cow<'a, Pattern>, PatternContext<'a>)> {
        let pattern = scope.setlist().pattern(&self.name)?;
        Some((Cow::Borrowed(pattern), PatternContext { scope, name: &self.name }))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Pattern) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        changed(edited.setlist.pattern_mut(&self.name), change)
    }
}

impl AddressedObject for DrawRef {
    type Object = Draw;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::Draw(self.clone())
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, Draw>, ())> {
        Some((Cow::Owned(scope.song().draw(&self.name)), ()))
    }

    /// The draw changes through its song: its slots are then held within its values, and values left out of order are
    /// refused.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Draw) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        edited.song().map_or(Ok(()), |song| song.change_draw(&self.name, change))
    }
}

impl AddressedObject for GrooveRef {
    type Object = Groove;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::Groove(self.clone())
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, Groove>, ())> {
        Some((named_groove(scope.setlist(), &self.name)?, ()))
    }

    /// The set's own groove changes; a factory groove, which the set does not hold, stays as it is.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Groove) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        changed(edited.setlist.groove_mut(&self.name), change)
    }
}

impl AddressedObject for InstrumentRef {
    type Object = Instrument;

    type Context<'a> = InstrumentContext<'a>;

    fn address(&self) -> RowsAddress {
        RowsAddress::Instrument(self.clone())
    }

    fn object<'a>(
        &'a self,
        scope: ReadScope<'a>,
    ) -> Option<(Cow<'a, Instrument>, InstrumentContext<'a>)> {
        let setlist = scope.setlist();
        let instrument = setlist.instrument(&self.name)?;
        let (song, track) = setlist.instrument_track(&self.name)?;
        let devices = scope.global().midi_devices();
        Some((Cow::Borrowed(instrument), InstrumentContext { song, track, devices }))
    }

    /// The instrument changes through its song's checks.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Instrument) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let devices = edited.global.midi_devices();
        edited.setlist.change_instrument(&self.name, |instrument| {
            instrument.change_beside_devices(devices, change)
        })
    }
}

impl AddressedObject for PresetRef {
    type Object = PresetChoice;

    type Context<'a> = SoundContext;

    fn address(&self) -> RowsAddress {
        RowsAddress::Preset(self.clone())
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, PresetChoice>, SoundContext)> {
        let setlist = scope.setlist();
        let instrument = setlist.instrument(&self.instrument).filter(|each| each.is_built_in())?;
        let (song, track) = setlist.instrument_track(&self.instrument)?;
        let track_takes = song.track_type(track).takes();
        let choice = PresetChoice::from_sound(&Sound::of(instrument));
        Some((Cow::Owned(choice), SoundContext { track_takes }))
    }

    /// Another preset chosen is loaded: the instrument's whole sound is replaced by the preset's.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut PresetChoice) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let held = edited.read_scope().and_then(|scope| Some(self.object(scope)?.0.into_owned()));
        let Some(before) = held else { return Ok(()) };
        let mut chosen = before.clone();
        change(&mut chosen)?;
        let Some(preset) = chosen.preset().filter(|_| chosen != before) else { return Ok(()) };
        edited.setlist.change_instrument(&self.instrument, |instrument| {
            instrument.load_preset(preset);
            Ok(())
        })
    }
}

impl AddressedObject for DeviceRef {
    type Object = MidiDevice;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::Device(self.clone())
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, MidiDevice>, ())> {
        let instrument = scope.setlist().instrument(&self.instrument)?;
        Some((instrument.midi_device(scope.global().midi_devices()), ()))
    }

    /// The device changes for this track alone.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut MidiDevice) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let devices = edited.global.midi_devices();
        edited.setlist.change_instrument(&self.instrument, |instrument| {
            instrument.change_device(devices, change)
        })
    }
}

impl AddressedObject for SongRef {
    type Object = Song;

    type Context<'a> = SongContext<'a>;

    fn address(&self) -> RowsAddress {
        RowsAddress::Song(*self)
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, Song>, SongContext<'a>)> {
        Some((Cow::Borrowed(scope.song()), SongContext { set: scope.setlist() }))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Song) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        changed(edited.song(), change)
    }
}

impl AddressedObject for TrackRef {
    type Object = Track;

    type Context<'a> = TrackContext<'a>;

    fn address(&self) -> RowsAddress {
        RowsAddress::Track(*self)
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, Track>, TrackContext<'a>)> {
        let (set, song) = (scope.setlist(), scope.song());
        Some((Cow::Borrowed(self.track_in(song)?), TrackContext { set, song }))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Track) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        changed(edited.song().and_then(|song| song.track_mut(self.id)), change)
    }
}

impl AddressedObject for SceneRef {
    type Object = Scene;

    type Context<'a> = SceneContext<'a>;

    fn address(&self) -> RowsAddress {
        RowsAddress::Scene(*self)
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, Scene>, SceneContext<'a>)> {
        let song = scope.song();
        let around = SceneContext { set: scope.setlist(), song };
        Some((Cow::Borrowed(self.scene_in(song)?), around))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Scene) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        changed(edited.song().and_then(|song| song.scene_mut(self.index)), change)
    }
}

impl AddressedObject for ClipRef {
    type Object = ClipSlot;

    type Context<'a> = ClipContext<'a>;

    fn address(&self) -> RowsAddress {
        RowsAddress::Clip(*self)
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, ClipSlot>, ClipContext<'a>)> {
        let song = scope.song();
        let around =
            ClipContext { set: scope.setlist(), song, scene: self.scene, track: self.track };
        Some((Cow::Borrowed(self.clip_in(song)?), around))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut ClipSlot) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let clip = edited
            .song()
            .and_then(|song| song.scene_mut(self.scene))
            .and_then(|scene| scene.clip_slot_mut(self.track));
        changed(clip, change)
    }
}

/// One of the current song's mixers as the mixers page edits it: its Volume, Mute and Character drawn from its rows,
/// each stored through the mixer's object back into the song.
impl AddressedObject for MixerPlace {
    type Object = MixerChannel;

    type Context<'a> = ();

    fn address(&self) -> RowsAddress {
        RowsAddress::Mixer(*self)
    }

    fn object<'a>(&'a self, scope: ReadScope<'a>) -> Option<(Cow<'a, MixerChannel>, ())> {
        Some((Cow::Owned(scope.song().mixer(*self)), ()))
    }

    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut MixerChannel) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let Some(song) = edited.song() else {
            return Ok(());
        };
        let mut mixer = song.mixer(*self);
        change(&mut mixer)?;
        song.set_mixer(*self, &mixer);
        Ok(())
    }
}

/// The track, scene or clip whose page shows its own settings and the generators it lists and builds in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeneratorOwner {
    Track(TrackRef),
    Scene(SceneRef),
    Clip(ClipRef),
}

impl GeneratorOwner {
    /// The generators the holder lists, as the settings library holds them.
    pub fn stored_generators(&self, scope: ReadScope<'_>) -> Option<Data> {
        match self {
            GeneratorOwner::Track(held) => held.stored_value(scope, track::GENERATORS.id()),
            GeneratorOwner::Scene(scene) => scene.stored_value(scope, scene::GENERATORS.id()),
            GeneratorOwner::Clip(held) => held.stored_value(scope, clip::GENERATORS.id()),
        }
    }

    /// The settings of the holder's built-in generator of a kind as its page shows them: those stored, else those that
    /// one starts as there; None for no kind.
    pub fn shown_built_in(&self, song: &Song, kind: &str) -> Option<GeneratorSettings> {
        if let GeneratorOwner::Track(track) = self {
            return track.track_in(song)?.shown_built_in(kind);
        }
        let stored = match self {
            GeneratorOwner::Clip(clip) => clip.clip_in(song).and_then(|clip| clip.built_in(kind)),
            GeneratorOwner::Track(_) | GeneratorOwner::Scene(_) => None,
        };
        let settings = stored.or_else(|| GeneratorSettings::of_kind(kind))?;
        Some(match self.track_in(song) {
            Some(track) => track.tuned_to_instrument(kind, settings),
            None => settings,
        })
    }

    /// The track that it is, or that it is on; None for a scene, which is on every track.
    pub fn track_in<'a>(&self, song: &'a Song) -> Option<&'a Track> {
        match self {
            GeneratorOwner::Track(track) => track.track_in(song),
            GeneratorOwner::Clip(clip) => song.track(clip.track),
            GeneratorOwner::Scene(_) => None,
        }
    }

    pub fn write_built_in_in(
        &self,
        edited: &mut EditScope<'_>,
        kind: &str,
        settings: Option<&GeneratorSettings>,
    ) -> Result<(), ValueError> {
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

    /// The kind of the track it is on, or Normal for a scene, which is on every track.
    pub fn track_kind(&self, song: &Song) -> TrackType {
        match self {
            GeneratorOwner::Track(track) => song.track_type(track.id),
            GeneratorOwner::Clip(clip) => song.track_type(clip.track),
            GeneratorOwner::Scene(_) => TrackType::Normal,
        }
    }

    /// The rows of its own settings.
    pub fn rows(&self) -> SharedRows {
        match self {
            GeneratorOwner::Track(track) => Arc::new(*track),
            GeneratorOwner::Scene(scene) => Arc::new(*scene),
            GeneratorOwner::Clip(clip) => Arc::new(*clip),
        }
    }

    /// Its own name, which its page renames: a track's or a clip's as the song holds it, empty where it holds none; a
    /// scene's, else the name a new scene in its place takes.
    pub fn own_name(&self, song: &Song) -> String {
        match self {
            GeneratorOwner::Track(track) => song.track_own_name(track.id),
            GeneratorOwner::Scene(scene) => song.scene_own_name(scene.index),
            GeneratorOwner::Clip(held) => {
                held.clip_in(song).and_then(|slot| slot.own(&clip::NAME)).unwrap_or_default()
            }
        }
    }
}
