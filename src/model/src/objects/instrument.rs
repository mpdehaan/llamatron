// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument of a set: its settings, reached through their declarations (`instrument.get(&PAN)`,
//! `instrument.set(&CHANNEL, value)`), its preview pattern, and what its settings come to for whoever plays it, its pan,
//! its keyswitches and what it plays through.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::settings::Settings;
use llamatron_midi::MAX_CC_VALUE;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use llamatron_synthesis::constants::file_format::{KitVoiceWords, MECHADRUM_SOUNDS};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators::kit;
use llamatron_synthesis::Preset;

use crate::file::constants::file_format::{
    InstrumentKind, InstrumentWords, SetSectionWords, FLUIDSYNTH_DEVICE,
};
use crate::objects::instrument_previews::{starting_preview, PreviewKind};
use crate::objects::instrument_settings::instrument_layout;
pub use crate::objects::instrument_settings::{
    ACCENT, CHANNEL, DEFAULT_VELOCITY, DEVICE, GLIDES, GM_SOUND, KEYSWITCHES, KEYSWITCH_LEAD, KIND,
    LATENCY, MIXER, PAN, ROLE, SOUND, TRACK, VELOCITY,
};
use crate::objects::named::NamedScale;
use crate::objects::named_keyswitch::NOTE;
use crate::objects::pattern::Pattern;
use crate::objects::rename::Rename;
use crate::schema::tables::limits::MAX_PAN;
use crate::schema::validation::InvalidValue;

/// An instrument's settings, and its preview pattern, or none.
#[derive(Clone, Debug, PartialEq)]
pub struct Instrument {
    settings: Settings,
    preview: Option<Pattern>,
    /// The scale that the preview plays in, if it is not the hidden chromatic one.
    preview_scale: Option<NamedScale>,
}

impl Instrument {
    pub fn from_data(data: &Data) -> Result<Instrument, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_INSTRUMENT_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let written = |name: &str| data.get(name).filter(|value| !value.is_null());
        let preview = match written(InstrumentWords::PREVIEW) {
            Some(preview) => Some(Pattern::from_data(preview)?),
            None => None,
        };
        let preview_scale = match written(InstrumentWords::PREVIEW_SCALE) {
            Some(scale) => Some(NamedScale::from_data(scale)?),
            None => None,
        };
        let settings = instrument_layout().settings_of(data);
        Ok(Instrument { settings, preview, preview_scale })
    }

    /// An instrument set to settings given as its file writes them, each its declaration takes.
    fn set_to(pairs: Vec<(&str, Data)>) -> Instrument {
        Instrument::of(instrument_layout().settings_of(&Data::map_of(pairs)))
    }

    /// The instrument of a track whose file says nothing of one: its Engine is Off.
    pub fn off() -> Instrument {
        Instrument::set_to(vec![(KIND.name(), Data::text(InstrumentKind::OFF))])
    }

    /// An instrument that plays a General MIDI sound through FluidSynth, or the drum kit where the sound is None.
    pub fn general_midi(sound: Option<i64>) -> Instrument {
        let mut pairs = vec![(DEVICE.name(), Data::text(FLUIDSYNTH_DEVICE))];
        pairs.extend(sound.map(|sound| (GM_SOUND.name(), Data::whole(sound))));
        Instrument::set_to(pairs)
    }

    /// An instrument that plays a General MIDI sound through FluidSynth and then an effect in its first block, the
    /// effect named and its settings given, the rest at their defaults, as an organ plays through a rotating speaker.
    pub fn general_midi_through(sound: i64, effect: &str, settings: &[(&str, Data)]) -> Instrument {
        let mut entries = vec![(Data::text(spec::EFFECT), Data::text(effect))];
        entries.extend(settings.iter().map(|(name, value)| (Data::text(name), value.clone())));
        let block = Data::Map(entries);
        let effects = Data::map_of(vec![(spec::EFFECTS, Data::List(vec![block]))]);
        Instrument::set_to(vec![
            (DEVICE.name(), Data::text(FLUIDSYNTH_DEVICE)),
            (GM_SOUND.name(), Data::whole(sound)),
            (SOUND.name(), effects),
        ])
    }

    /// An instrument that plays out of a MIDI output port on a channel, as a recording's tracks play into a DAW; refused
    /// for a channel MIDI does not have.
    pub fn through_port(port: &str, channel: i64) -> Result<Instrument, Refusal> {
        let mut instrument = Instrument::set_to(vec![(DEVICE.name(), Data::text(port))]);
        instrument.set(&CHANNEL, Some(channel))?;
        Ok(instrument)
    }

    /// An instrument that plays through another track's, as the drums of a split kit play through the kick's.
    pub fn through_track(track: &str) -> Instrument {
        Instrument::set_to(vec![
            (KIND.name(), Data::text(InstrumentKind::OTHER_TRACK)),
            (TRACK.name(), Data::text(track)),
        ])
    }

    pub fn preview(&self) -> Option<&Pattern> {
        self.preview.as_ref()
    }

    /// The preview pattern, to change, or None until one is made.
    pub fn preview_mut(&mut self) -> Option<&mut Pattern> {
        self.preview.as_mut()
    }

    pub fn preview_scale(&self) -> Option<&NamedScale> {
        self.preview_scale.as_ref()
    }

    /// Replace the preview pattern with another and the scale it plays in, or None for the hidden chromatic scale.
    pub fn set_preview(&mut self, pattern: Pattern, scale: Option<NamedScale>) {
        self.preview = Some(pattern);
        self.preview_scale = scale;
    }

    /// Give the instrument its starting preview pattern, unless it has one.
    pub fn make_preview(&mut self, kind: PreviewKind) {
        if self.preview.is_none() {
            let data = starting_preview(kind);
            // A test holds that every starting preview reads.
            self.preview = Pattern::from_data(&data).ok();
        }
    }

    /// The settings the file writes, and last the preview pattern and its scale, if it has them.
    pub fn to_data(&self) -> Data {
        let mut pairs = instrument_layout().written(&self.settings);
        if let Some(preview) = &self.preview {
            pairs.push((InstrumentWords::PREVIEW, preview.to_data()));
        }
        if let Some(scale) = &self.preview_scale {
            pairs.push((InstrumentWords::PREVIEW_SCALE, scale.to_data()));
        }
        Data::map_of(pairs)
    }

    /// Follows a rename of a track through the track it plays through.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        if rename.is_in(SetSectionWords::TRACKS) {
            self.settings.change(&TRACK, |track| rename.follow_in(track));
        }
    }
}

/// What the instrument's settings come to for whoever plays it.
impl Instrument {
    /// Whether it plays into a submixer, counted from 1: a built-in synth or FluidSynth that chose it.
    pub fn plays_into(&self, submixer: i64) -> bool {
        let mixed = self.get(&KIND) == InstrumentKind::BUILT_IN || self.uses_fluidsynth();
        mixed && self.get(&MIXER) == submixer
    }

    /// Whether the glides of its track's steps play: a built-in synth's Glide, or a MIDI instrument's own, each off
    /// unless it is stored on. FluidSynth has no Glide and plays the glides as written.
    pub fn glides(&self) -> bool {
        if self.uses_fluidsynth() {
            return true;
        }
        if self.get(&KIND) != InstrumentKind::BUILT_IN {
            return self.get(&GLIDES);
        }
        let sound = self.own(&SOUND);
        sound
            .and_then(|sound| sound.get(spec::GLIDES).cloned())
            .is_some_and(|glides| glides.is_true())
    }

    /// The value of the pan CC, 10, that places the instrument where its Pan says, 0 to 127 with 64 the middle; None where
    /// its Pan was never set, so that nothing is sent and the player's own middle stands.
    pub fn pan_control(&self) -> Option<i64> {
        self.own(&PAN).map(pan_control_of)
    }

    /// The MIDI note of each of its keyswitch slots, by slot from 0, None for a slot with no note.
    pub fn keyswitch_notes(&self) -> Vec<Option<i64>> {
        self.get(&KEYSWITCHES).iter().map(|keyswitch| keyswitch.own(&NOTE)).collect()
    }

    /// The notes that MechaDrum's voices answer to where they are not their sounds' own numbers, by sound.
    /// A voice list shorter than the kit's slots is read filled (`kit_voices_filled`).
    pub fn kit_notes(&self) -> Vec<(i64, i64)> {
        if self.get(&KIND) != InstrumentKind::BUILT_IN {
            return Vec::new();
        }
        let sound = self.own(&SOUND).unwrap_or(Data::Null);
        let oscillators = sound.get(spec::OSCILLATORS);
        let voices = oscillators.and_then(|oscillators| oscillators.get(spec::KIT_VOICES));
        let listed = voices.and_then(Data::as_list).unwrap_or(&[]);
        let mut notes = Vec::new();
        for (sound, voice) in MECHADRUM_SOUNDS.iter().zip(listed) {
            if let Some(note) = voice.get(KitVoiceWords::NOTE).and_then(Data::as_i64) {
                notes.push((*sound, note));
            }
        }
        notes
    }

    /// The track whose instrument it plays through, where it holds no sound of its own.
    pub fn other_track(&self) -> Option<String> {
        if self.get(&KIND) != InstrumentKind::OTHER_TRACK {
            return None;
        }
        self.own(&TRACK)
    }

    /// The MIDI device it plays through, where it is a MIDI instrument whose device is chosen: one switched off, or built
    /// in, keeps its device for when it is MIDI again, and plays nothing through it.
    pub fn played_device(&self) -> Option<String> {
        if self.get(&KIND) != InstrumentKind::MIDI {
            return None;
        }
        self.own(&DEVICE)
    }

    /// Whether it plays through FluidSynth, which would sound a keyswitch as a note, rather than through a MIDI port.
    pub fn uses_fluidsynth(&self) -> bool {
        self.played_device().as_deref() == Some(FLUIDSYNTH_DEVICE)
    }

    /// The value of the pan CC that places the instrument where its Pan stands, set or not, 64 in the middle.
    pub fn pan_control_in_effect(&self) -> i64 {
        pan_control_of(self.get(&PAN))
    }
}

impl HasSettings for Instrument {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for Instrument {
    /// An instrument set to the settings, with no preview pattern.
    fn of(settings: Settings) -> Instrument {
        Instrument { settings, preview: None, preview_scale: None }
    }

    fn layout() -> ObjectLayout<Instrument> {
        instrument_layout()
    }
}

/// A sound whose kit lists fewer voices than the kit has slots, with its list filled: the sound as it opens, how many
/// voices it listed, and how many slots the kit has.
pub struct FilledVoices {
    pub sound: Data,
    pub listed: usize,
    pub slots: usize,
}

/// A sound's kit voice list filled from where it ends with each slot's starting voice, where the list is shorter than
/// the kit's slots; None where the sound has no list or a full one. A short list would put each voice it lists in its
/// own slot and leave the rest silent, so the file is refused as it is read and opens filled.
pub fn kit_voices_filled(sound: &Data) -> Option<FilledVoices> {
    let oscillators = sound.get(spec::OSCILLATORS)?;
    let listed = oscillators.get(spec::KIT_VOICES)?.as_list()?;
    let slots = MECHADRUM_SOUNDS.len();
    if listed.len() >= slots {
        return None;
    }
    let Data::List(starting) = Preset::to_data(kit::VOICES.default) else {
        return None;
    };
    let mut voices = listed.to_vec();
    voices.extend(starting.into_iter().skip(listed.len()));
    let mut filled_oscillators = oscillators.clone();
    filled_oscillators.set(spec::KIT_VOICES, Data::List(voices));
    let mut filled = sound.clone();
    filled.set(spec::OSCILLATORS, filled_oscillators);
    Some(FilledVoices { sound: filled, listed: listed.len(), slots })
}

/// The pan CC's value for a Pan's percent, rounded to the nearest.
fn pan_control_of(percent: i64) -> i64 {
    (percent * MAX_CC_VALUE + PAN_HALF_STEP) / MAX_PAN
}

/// Half a step of Pan's percent, added so that the CC's value rounds to the nearest.
const PAN_HALF_STEP: i64 = MAX_PAN / 2;

#[cfg(test)]
#[path = "instrument_tests.rs"]
mod tests;
