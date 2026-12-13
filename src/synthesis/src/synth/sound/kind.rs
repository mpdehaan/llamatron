// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of a sound's values that no page shows as one value: a part of the sound kept as its data, for its type's
//! object to read, and a whole sound, which an instrument holds, its kit's voices listed for every slot.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::kind::{TakesEveryValue, ValueKind};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Wording;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use super::SynthSound;
use crate::constants::file_format::MECHADRUM_SOUNDS;

/// A part of a sound, or one of its lists, kept as the data its type's object reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundPartKind;

impl TakesEveryValue for SoundPartKind {}

impl ValueKind for SoundPartKind {
    type Value = Data;
    type Default = ();

    fn default_value(&self, _default: ()) -> Data {
        Data::Null
    }

    fn kind_default(&self) -> Data {
        Data::Null
    }

    fn taken(&self, _wording: &Wording, data: &Data) -> Result<Data, NearestValueError> {
        Ok(data.clone())
    }

    fn written(&self, value: &Data) -> Data {
        value.clone()
    }

    fn to_plain(&self, _value: &Data) -> PlainValue {
        PlainValue::Nothing
    }

    fn value_of(&self, _plain: &PlainValue) -> Option<Data> {
        None
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }
}

/// A built-in synth's whole sound: settings by name, whose kit, where it has one, lists a voice for every slot. A
/// shorter list is refused, with the sound its kit fills as its nearest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SynthSoundKind;

/// A sound is always whole: reading one fills a short kit out to its slots, and its kit is only ever stored whole.
impl TakesEveryValue for SynthSoundKind {}

impl ValueKind for SynthSoundKind {
    type Value = SynthSound;
    type Default = ();

    fn default_value(&self, _default: ()) -> SynthSound {
        self.kind_default()
    }

    fn kind_default(&self) -> SynthSound {
        SynthSound::from_data(&Data::Null)
    }

    fn taken(&self, _wording: &Wording, data: &Data) -> Result<SynthSound, NearestValueError> {
        if !matches!(data, Data::Map(_)) {
            let message = named(errors::ERR_NOT_SETTINGS, &[(fill::VALUE, data.into())]);
            return Err(NearestValueError::new(message));
        }
        let sound = SynthSound::from_data(data);
        let Some(listed) = SynthSound::short_kit(data) else {
            return Ok(sound);
        };
        let slots = MECHADRUM_SOUNDS.len();
        let message = named(
            errors::ERR_KIT_VOICES_SHORT,
            &[(fill::COUNT, slots.into()), (fill::VALUE, listed.into())],
        );
        Err(NearestValueError { nearest: Some(sound.to_data()), error: ValueError::new(message) })
    }

    fn written(&self, value: &SynthSound) -> Data {
        value.to_data()
    }

    fn to_plain(&self, _value: &SynthSound) -> PlainValue {
        PlainValue::Nothing
    }

    fn value_of(&self, _plain: &PlainValue) -> Option<SynthSound> {
        None
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::Typed
    }
}
