// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The address of the rows a page's field reads and changes, one enum over every kind of address, so that two fields are
//! compared by what they change.

use llamatron_synthesis::mixers::MixerPlace;

use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::musician_section::MusicianSectionRef;
use crate::addresses::pending_rows::PendingPart;
use crate::addresses::sound_addresses::{SoundOwner, SoundRef, VoicePartRef};
use crate::addresses::{
    ClipRef, DeviceRef, DrawRef, GlobalRef, GrooveRef, InstrumentRef, PatternRef, PresetRef,
    ScaleRef, SceneRef, SetRef, SongRef, TrackRef,
};

/// Whose rows: the global settings', the set's, a scale's, a pattern's, a draw's, a groove's, an instrument's, its
/// preset's, its MIDI device's, the current song's, a track's, a scene's, a clip's, a mixer's, a generator's, a Musician's for a kind of section, an
/// instrument's built-in sound's, an item of a sound's list (by the list's word in the file and the item's number from
/// 1), a part of a sound's voice, or a part of the object a person fills in before it changes the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowsAddress {
    Global(GlobalRef),
    Set(SetRef),
    Scale(ScaleRef),
    Pattern(PatternRef),
    Draw(DrawRef),
    Groove(GrooveRef),
    Instrument(InstrumentRef),
    Preset(PresetRef),
    Device(DeviceRef),
    Song(SongRef),
    Track(TrackRef),
    Scene(SceneRef),
    Clip(ClipRef),
    Mixer(MixerPlace),
    Generator(GeneratorAddress),
    MusicianSection(MusicianSectionRef),
    Sound(SoundRef),
    SoundItem { owner: SoundOwner, list: &'static str, number: usize },
    VoicePart(VoicePartRef),
    Pending(PendingPart),
}
