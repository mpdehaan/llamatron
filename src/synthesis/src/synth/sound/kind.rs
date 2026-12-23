// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of a sound's values that no page shows as one value: a part of the sound kept as its data, for its type's
//! object to read, and a whole sound, which an instrument holds, its kit's voices listed for every slot and its routes
//! naming only what its parts offer.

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

/// A built-in synth's whole sound: settings by name, whose kit, where it has one, lists a voice for every slot, and
/// whose Mod Matrix names only what its parts offer. A shorter list, or a route that names something else, is refused,
/// its nearest the sound with its kit filled, a route by an older word under the word stored now, and any other left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SynthSoundKind;

/// A sound is always whole: reading one fills a short kit out to its slots and drops a route its parts do not offer,
/// and it is only ever stored so.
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
        let short_kit = SynthSound::short_kit(data).map(|listed| {
            let slots = MECHADRUM_SOUNDS.len();
            let words = [(fill::COUNT, slots.into()), (fill::VALUE, listed.into())];
            named(errors::ERR_KIT_VOICES_SHORT, &words)
        });
        let absent_part =
            || sound.has_other_routes_than(data).then(|| errors::ERR_ROUTE_TO_ABSENT_PART.into());
        let Some(message) = short_kit.or_else(absent_part) else {
            return Ok(sound);
        };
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
