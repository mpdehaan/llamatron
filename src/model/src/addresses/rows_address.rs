// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The address of the rows a page's field reads and changes, one enum over every kind of address, so that two fields are
//! compared by what they change.

use llamatron_synthesis::mixers::MixerPlace;

use crate::addresses::chord_ref::ChordRef;
use crate::addresses::clip_pattern_ref::ClipPatternRef;
use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::pending_rows::PendingPart;
use crate::addresses::sound_addresses::{SoundOwner, SoundRef, VoicePartRef};
use crate::addresses::{
    ClipRef, DeviceRef, DrawRef, GlobalRef, GrooveRef, InstrumentRef, PatternRef, PresetRef,
    ScaleRef, SceneRef, SetRef, SongRef, TrackRef,
};

/// An item of a sound's list is by the list's word in the file and the item's number from 1.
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
    ClipPattern(ClipPatternRef),
    Mixer(MixerPlace),
    Generator(GeneratorAddress),
    Sound(SoundRef),
    SoundItem { owner: SoundOwner, list: &'static str, number: usize },
    VoicePart(VoicePartRef),
    Chord(ChordRef),
    Pending(PendingPart),
}
