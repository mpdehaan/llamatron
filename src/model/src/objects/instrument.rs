// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument of a set: its settings as the file holds them, its preview pattern, and what its settings come to
//! for whoever plays it, its pan, its keyswitches and what it plays through.

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::value::ValueAccess;
use llamatron_midi::MAX_CC_VALUE;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use llamatron_synthesis::constants::file_format::{KitVoiceSetting, MECHADRUM_SOUNDS};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators::kit;
use llamatron_synthesis::Preset;

use crate::file::constants::file_format::{
    InstrumentKind, InstrumentSetting, KeyswitchSetting, Section, FLUIDSYNTH_DEVICE,
};
use crate::objects::holder::{in_table, passed_over, Holder};
use crate::objects::instrument_previews::{starting_preview, PreviewKind};
use crate::objects::named::NamedScale;
use crate::objects::pattern::Pattern;
use crate::objects::rename::Rename;
use crate::schema::tables::defaults;
use crate::schema::tables::limits::{FIRST_SUBMIXER, MAX_PAN};
use crate::schema::tables::settings::{Described, INSTRUMENT, TEXT_DESCRIBED};
use crate::schema::validation::InvalidValue;

/// An instrument's settings, and its preview pattern, or none.
#[derive(Clone, Debug, PartialEq)]
pub struct Instrument {
    settings: Holder,
    preview: Option<Pattern>,
    /// The scale that the preview plays in, if it is not the hidden chromatic one.
    preview_scale: Option<NamedScale>,
}

/// The settings that are objects of their own.
const HELD_APART: [&str; 2] = [InstrumentSetting::PREVIEW, InstrumentSetting::PREVIEW_SCALE];

impl Instrument {
    pub fn from_data(data: &Data) -> Result<Instrument, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_INSTRUMENT_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let data = passed_over(data, &|name| in_table(INSTRUMENT, name));
        let settings = Holder::read(INSTRUMENT, &data, None, &HELD_APART);
        let written = |name: &str| data.get(name).filter(|value| !value.is_null());
        let preview = match written(InstrumentSetting::PREVIEW) {
            Some(preview) => Some(Pattern::from_data(preview)?),
            None => None,
        };
        let preview_scale = match written(InstrumentSetting::PREVIEW_SCALE) {
            Some(scale) => Some(NamedScale::from_data(scale)?),
            None => None,
        };
        Ok(Instrument { settings, preview, preview_scale })
    }

    /// The instrument of a track whose file says nothing of one: its Engine is Off.
    pub fn off() -> Instrument {
        let mut settings = Holder::empty(INSTRUMENT);
        settings.put(InstrumentSetting::KIND, Some(Data::text(InstrumentKind::OFF)));
        Instrument { settings, preview: None, preview_scale: None }
    }

    /// An instrument that plays a General MIDI sound through FluidSynth, or the drum kit where the sound is None.
    pub fn general_midi(sound: Option<i64>) -> Instrument {
        let mut settings = Holder::empty(INSTRUMENT);
        settings.put(InstrumentSetting::DEVICE, Some(Data::text(FLUIDSYNTH_DEVICE)));
        settings.put(InstrumentSetting::GM_SOUND, sound.map(Data::whole));
        Instrument { settings, preview: None, preview_scale: None }
    }

    /// An instrument that plays a General MIDI sound through FluidSynth and then an effect in its first block, the
    /// effect named and its settings given, the rest at their defaults, as an organ plays through a rotating speaker.
    pub fn general_midi_through(sound: i64, effect: &str, settings: &[(&str, Data)]) -> Instrument {
        let mut instrument = Instrument::general_midi(Some(sound));
        let mut entries = vec![(Data::text(spec::EFFECT), Data::text(effect))];
        entries.extend(settings.iter().map(|(name, value)| (Data::text(name), value.clone())));
        let block = Data::Map(entries);
        let effects = Data::Map(vec![(Data::text(spec::EFFECTS), Data::List(vec![block]))]);
        instrument.settings.put(InstrumentSetting::SOUND, Some(effects));
        instrument
    }

    /// An instrument that plays out of a MIDI output port on a channel, as a recording's tracks play into a DAW; refused
    /// for a channel MIDI does not have.
    pub fn through_port(port: &str, channel: i64) -> Result<Instrument, Refusal> {
        let settings = Holder::empty(INSTRUMENT);
        let mut instrument = Instrument { settings, preview: None, preview_scale: None };
        instrument.set_device(Some(port.to_string()))?;
        instrument.set_channel(Some(channel))?;
        Ok(instrument)
    }

    /// An instrument that plays through another track's, as the drums of a split kit play through the kick's.
    pub fn through_track(track: &str) -> Instrument {
        let mut settings = Holder::empty(INSTRUMENT);
        settings.put(InstrumentSetting::KIND, Some(Data::text(InstrumentKind::OTHER_TRACK)));
        settings.put(InstrumentSetting::TRACK, Some(Data::text(track)));
        Instrument { settings, preview: None, preview_scale: None }
    }

    fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    fn text(&self, name: &str) -> Option<String> {
        self.stored_value(name).and_then(Data::as_text)
    }

    fn whole(&self, name: &str) -> Option<i64> {
        self.stored_value(name).and_then(Data::as_i64)
    }

    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        self.settings.put_checked(name, value).map_err(Refusal::from)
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
        let mut pairs: Vec<(Data, Data)> = self.settings.written_without(&self.names_at_default());
        pairs.retain(|(key, _)| !key.as_str().is_some_and(|key| HELD_APART.contains(&key)));
        if let Some(preview) = &self.preview {
            pairs.push((Data::text(InstrumentSetting::PREVIEW), preview.to_data()));
        }
        if let Some(scale) = &self.preview_scale {
            let key = Data::text(InstrumentSetting::PREVIEW_SCALE);
            pairs.push((key, scale.to_data()));
        }
        Data::Map(pairs)
    }
}

/// The instrument's settings, each a getter of what it holds and a setter that runs the setting's own check.
impl Instrument {
    /// The MIDI device the instrument names, whatever it plays through; None where it names none.
    pub fn device(&self) -> Option<String> {
        self.text(InstrumentSetting::DEVICE)
    }

    pub fn set_device(&mut self, device: Option<String>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::DEVICE, Data::optional_text(device))
    }

    pub fn channel(&self) -> Option<i64> {
        self.whole(InstrumentSetting::CHANNEL)
    }

    pub fn set_channel(&mut self, channel: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::CHANNEL, Data::optional_whole(channel))
    }

    /// The General MIDI sound, by its number from 1; None where it chooses none.
    pub fn gm_sound(&self) -> Option<i64> {
        self.whole(InstrumentSetting::GM_SOUND)
    }

    pub fn set_gm_sound(&mut self, sound: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::GM_SOUND, Data::optional_whole(sound))
    }

    pub fn own_pan(&self) -> Option<i64> {
        self.whole(InstrumentSetting::PAN)
    }

    pub fn set_pan(&mut self, pan: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::PAN, Data::optional_whole(pan))
    }

    pub fn own_mixer(&self) -> Option<i64> {
        self.whole(InstrumentSetting::MIXER)
    }

    pub fn set_mixer(&mut self, mixer: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::MIXER, Data::optional_whole(mixer))
    }

    /// A MIDI instrument's own Glide; None where it is left out.
    pub fn own_glides(&self) -> Option<bool> {
        match self.stored_value(InstrumentSetting::GLIDES)? {
            Data::Bool(flag) => Some(*flag),
            _ => None,
        }
    }

    pub fn set_glides(&mut self, glides: Option<bool>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::GLIDES, glides.map(Data::Bool))
    }

    /// The keyswitch slots, handed over whole until a slot is an object of its own.
    pub fn keyswitches(&self) -> Option<&Data> {
        self.stored_value(InstrumentSetting::KEYSWITCHES)
    }

    pub fn set_keyswitches(&mut self, slots: Option<Data>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::KEYSWITCHES, slots)
    }

    pub fn own_keyswitch_lead(&self) -> Option<i64> {
        self.whole(InstrumentSetting::KEYSWITCH_LEAD)
    }

    pub fn set_keyswitch_lead(&mut self, lead: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::KEYSWITCH_LEAD, Data::optional_whole(lead))
    }

    pub fn set_default_velocity(&mut self, velocity: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::DEFAULT_VELOCITY, Data::optional_whole(velocity))
    }

    pub fn own_accent(&self) -> Option<i64> {
        self.whole(InstrumentSetting::ACCENT)
    }

    pub fn set_accent(&mut self, accent: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::ACCENT, Data::optional_whole(accent))
    }

    /// The instrument's loudness, a percentage; None where it is left out.
    pub fn velocity(&self) -> Option<i64> {
        self.whole(InstrumentSetting::VELOCITY)
    }

    pub fn set_velocity(&mut self, velocity: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::VELOCITY, Data::optional_whole(velocity))
    }

    pub fn set_kind(&mut self, kind: Option<String>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::KIND, Data::optional_text(kind))
    }

    /// The track the instrument names to play through, whatever it plays through; None where it names none.
    pub fn track(&self) -> Option<String> {
        self.text(InstrumentSetting::TRACK)
    }

    pub fn set_track(&mut self, track: Option<String>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::TRACK, Data::optional_text(track))
    }

    /// How many milliseconds early the instrument's notes are sent; None where it is left out.
    pub fn latency(&self) -> Option<i64> {
        self.whole(InstrumentSetting::LATENCY)
    }

    pub fn set_latency(&mut self, latency: Option<i64>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::LATENCY, Data::optional_whole(latency))
    }

    /// The built-in synth's sound, handed over whole until its parts are objects of their own.
    pub fn sound(&self) -> Option<&Data> {
        self.stored_value(InstrumentSetting::SOUND)
    }

    pub fn set_sound(&mut self, sound: Option<Data>) -> Result<(), Refusal> {
        self.put(InstrumentSetting::SOUND, sound)
    }

    /// Follows a rename of a track through the track it plays through.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        if rename.is_in(Section::TRACKS) {
            self.settings.follow_rename(InstrumentSetting::TRACK, rename);
        }
    }

    /// What the instrument plays in a band, such as percussion; None where it is left out.
    pub fn role(&self) -> Option<String> {
        self.text(InstrumentSetting::ROLE)
    }
}

impl Instrument {
    pub fn default_velocity(&self) -> Option<i64> {
        self.stored_value(InstrumentSetting::DEFAULT_VELOCITY).and_then(Data::as_i64)
    }

    pub fn accent(&self) -> i64 {
        self.settings.whole_or(InstrumentSetting::ACCENT, defaults::DEFAULT_INSTRUMENT_ACCENT)
    }

    /// Where the instrument stands in the stereo field, from 0, hard left, to 100, hard right, 50 unless its Pan says.
    pub fn pan(&self) -> i64 {
        self.settings.whole_or(InstrumentSetting::PAN, defaults::DEFAULT_PAN)
    }

    /// Whether it plays into a submixer, counted from 1: a built-in synth or FluidSynth that chose it.
    pub fn plays_into(&self, submixer: i64) -> bool {
        let mixed = self.kind() == InstrumentKind::BUILT_IN || self.uses_fluidsynth();
        mixed && self.mixer() == submixer
    }

    /// The submixer a built-in synth or FluidSynth plays into, counted from 1, the first unless its Mixer says.
    pub fn mixer(&self) -> i64 {
        self.settings.whole_or(InstrumentSetting::MIXER, FIRST_SUBMIXER)
    }

    /// Whether the glides of its track's steps play: a built-in synth's Glide, or a MIDI instrument's own, each off
    /// unless it is stored on. FluidSynth has no Glide and plays the glides as written.
    pub fn glides(&self) -> bool {
        if self.uses_fluidsynth() {
            return true;
        }
        if self.kind() != InstrumentKind::BUILT_IN {
            return self.settings.is_true(InstrumentSetting::GLIDES);
        }
        let sound = self.stored_value(InstrumentSetting::SOUND);
        sound.and_then(|sound| sound.get(spec::GLIDES)).is_some_and(Data::is_true)
    }

    /// The value of the pan CC, 10, that places the instrument where its Pan says, 0 to 127 with 64 the middle; None where
    /// its Pan was never set, so that nothing is sent and the player's own middle stands.
    pub fn pan_control(&self) -> Option<i64> {
        self.stored_value(InstrumentSetting::PAN).and_then(Data::as_i64).map(pan_control_of)
    }

    /// The MIDI note of each of its keyswitch slots, by slot from 0, None for a slot with no note.
    pub fn keyswitch_notes(&self) -> Vec<Option<i64>> {
        let Some(slots) = self.stored_value(InstrumentSetting::KEYSWITCHES).and_then(Data::as_list)
        else {
            return Vec::new();
        };
        slots.iter().map(|slot| slot.get(KeyswitchSetting::NOTE).and_then(Data::as_i64)).collect()
    }

    /// How many milliseconds before its note a keyswitch is sent, 0 for at the same moment.
    pub fn keyswitch_lead(&self) -> i64 {
        self.settings.whole_or(InstrumentSetting::KEYSWITCH_LEAD, defaults::DEFAULT_KEYSWITCH_LEAD)
    }

    /// The notes that MechaDrum's voices answer to where they are not their sounds' own numbers, by sound.
    /// A voice list shorter than the kit's slots is refused as the file is read and opens filled (`kit_voices_filled`).
    pub fn kit_notes(&self) -> Vec<(i64, i64)> {
        let sound = self.stored_value(InstrumentSetting::SOUND);
        let oscillators = sound.and_then(|sound| sound.get(spec::OSCILLATORS));
        let voices = oscillators.and_then(|oscillators| oscillators.get(spec::KIT_VOICES));
        if self.kind() != InstrumentKind::BUILT_IN {
            return Vec::new();
        }
        let listed = voices.and_then(Data::as_list).unwrap_or(&[]);
        let mut notes = Vec::new();
        for (sound, voice) in MECHADRUM_SOUNDS.iter().zip(listed) {
            if let Some(note) = voice.get(KitVoiceSetting::NOTE).and_then(Data::as_i64) {
                notes.push((*sound, note));
            }
        }
        notes
    }

    /// What it plays through: off, MIDI or a built-in synth, MIDI where its file does not say.
    pub fn kind(&self) -> &str {
        self.settings.text_or(InstrumentSetting::KIND, InstrumentKind::MIDI)
    }

    /// The track whose instrument it plays through, where it holds no sound of its own.
    pub fn other_track(&self) -> Option<&str> {
        if self.kind() != InstrumentKind::OTHER_TRACK {
            return None;
        }
        self.stored_value(InstrumentSetting::TRACK).and_then(Data::as_str)
    }

    /// The MIDI device it plays through, where it is a MIDI instrument whose device is chosen: one switched off, or built
    /// in, keeps its device for when it is MIDI again, and plays nothing through it.
    pub fn played_device(&self) -> Option<&str> {
        if self.kind() != InstrumentKind::MIDI {
            return None;
        }
        self.stored_value(InstrumentSetting::DEVICE).and_then(Data::as_str)
    }

    /// Whether it plays through FluidSynth, which would sound a keyswitch as a note, rather than through a MIDI port.
    pub fn uses_fluidsynth(&self) -> bool {
        self.played_device() == Some(FLUIDSYNTH_DEVICE)
    }

    /// The value of the pan CC that places the instrument where its Pan stands, set or not, 64 in the middle.
    pub fn pan_control_in_effect(&self) -> i64 {
        pan_control_of(self.pan())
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
mod tests {
    use super::*;
    use crate::file::constants::file_format::FileLayout;

    /// A piano on an outside device, its Pan set or left alone, built as the file's data.
    fn piano(pan: Option<i64>) -> Instrument {
        let (name, device) = ("piano", "FluidSynth");
        let mut pairs = vec![
            (Data::text(FileLayout::NAME), Data::text(name)),
            (Data::text(InstrumentSetting::DEVICE), Data::text(device)),
        ];
        if let Some(pan) = pan {
            pairs.push((Data::text(InstrumentSetting::PAN), Data::whole(pan)));
        }
        Instrument::from_data(&Data::Map(pairs)).expect("the scenario's instrument is valid")
    }

    /// Pan sends CC 10 only once set, its percent rounded to the nearest of the CC's values, the middle at 64; an
    /// instrument that never set it stands at 50%.
    #[test]
    fn a_pan_sends_the_cc_value_nearest_its_percent() {
        let control = |pan: i64| piano(Some(pan)).pan_control();
        let (left, middle, right) = (0, 50, 100);
        assert_eq!(control(left), Some(0));
        let middle_value = 64;
        assert_eq!(control(middle), Some(middle_value));
        assert_eq!(control(right), Some(MAX_CC_VALUE));
        let unset = piano(None);
        assert_eq!(unset.pan_control(), None);
        assert_eq!(unset.pan(), defaults::DEFAULT_PAN);
    }
}

/// Every field of the instrument, in the order the enum lists them.
const EVERY_FIELD: [InstrumentField; 12] = [
    InstrumentField::Accent,
    InstrumentField::Channel,
    InstrumentField::DefaultVelocity,
    InstrumentField::Device,
    InstrumentField::Glides,
    InstrumentField::GmSound,
    InstrumentField::KeyswitchLead,
    InstrumentField::Latency,
    InstrumentField::Mixer,
    InstrumentField::Pan,
    InstrumentField::Track,
    InstrumentField::Velocity,
];

/// A typed key for each of the instrument's settings that its page writes one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstrumentField {
    Accent,
    Channel,
    DefaultVelocity,
    Device,
    Glides,
    GmSound,
    KeyswitchLead,
    Latency,
    Mixer,
    Pan,
    Track,
    Velocity,
}

impl InstrumentField {
    /// The setting's value through the instrument's own getters and setter.
    pub fn value(self) -> ValueAccess<Instrument> {
        match self {
            InstrumentField::Accent => {
                ValueAccess::of(Instrument::own_accent, Instrument::set_accent, Instrument::accent)
            }
            InstrumentField::Channel => {
                ValueAccess::held(Instrument::channel, Instrument::set_channel)
            }
            InstrumentField::DefaultVelocity => {
                ValueAccess::held(Instrument::default_velocity, Instrument::set_default_velocity)
            }
            InstrumentField::Device => {
                ValueAccess::held(Instrument::device, Instrument::set_device)
            }
            InstrumentField::Glides => {
                ValueAccess::held(Instrument::own_glides, Instrument::set_glides)
            }
            InstrumentField::GmSound => {
                ValueAccess::held(Instrument::gm_sound, Instrument::set_gm_sound)
            }
            InstrumentField::KeyswitchLead => ValueAccess::of(
                Instrument::own_keyswitch_lead,
                Instrument::set_keyswitch_lead,
                Instrument::keyswitch_lead,
            ),
            InstrumentField::Latency => {
                ValueAccess::held(Instrument::latency, Instrument::set_latency)
            }
            InstrumentField::Mixer => {
                ValueAccess::of(Instrument::own_mixer, Instrument::set_mixer, Instrument::mixer)
            }
            InstrumentField::Pan => {
                ValueAccess::of(Instrument::own_pan, Instrument::set_pan, Instrument::pan)
            }
            InstrumentField::Track => ValueAccess::held(Instrument::track, Instrument::set_track),
            InstrumentField::Velocity => {
                ValueAccess::held(Instrument::velocity, Instrument::set_velocity)
            }
        }
    }

    /// What the schema says of the setting: its kind, its limits and its choices.
    pub fn described(self) -> &'static Described {
        let name = self.file_name();
        let found = INSTRUMENT.iter().find(|setting| setting.name == name);
        found.map_or(&TEXT_DESCRIBED, |setting| &setting.described)
    }

    fn file_name(self) -> &'static str {
        match self {
            InstrumentField::Accent => InstrumentSetting::ACCENT,
            InstrumentField::Channel => InstrumentSetting::CHANNEL,
            InstrumentField::DefaultVelocity => InstrumentSetting::DEFAULT_VELOCITY,
            InstrumentField::Device => InstrumentSetting::DEVICE,
            InstrumentField::Glides => InstrumentSetting::GLIDES,
            InstrumentField::GmSound => InstrumentSetting::GM_SOUND,
            InstrumentField::KeyswitchLead => InstrumentSetting::KEYSWITCH_LEAD,
            InstrumentField::Latency => InstrumentSetting::LATENCY,
            InstrumentField::Mixer => InstrumentSetting::MIXER,
            InstrumentField::Pan => InstrumentSetting::PAN,
            InstrumentField::Track => InstrumentSetting::TRACK,
            InstrumentField::Velocity => InstrumentSetting::VELOCITY,
        }
    }
}

impl Instrument {
    /// The names in the file of the settings held at the value the object plays with them left out, judged on a copy of
    /// its settings alone, whose defaults its children do not change.
    fn names_at_default(&self) -> Vec<&'static str> {
        let settings_only =
            Instrument { settings: self.settings.clone(), preview: None, preview_scale: None };
        EVERY_FIELD
            .iter()
            .filter(|field| field.value().is_at_default(&settings_only))
            .map(|field| field.file_name())
            .collect()
    }
}
