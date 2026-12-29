// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument of a set: its settings, reached through their declarations (`instrument.get(&PAN)`,
//! `instrument.set(&DEVICE, value)`), its preview pattern, and what its settings come to for whoever plays it, its pan,
//! its keyswitches and what it plays through.

pub mod gm_sounds;
pub mod listened_instrument;
pub mod named_keyswitch;
pub(crate) mod named_keyswitch_settings;
pub mod owner;
pub mod preset_choice;
pub mod previews;
pub mod settings;
pub mod sound;
pub mod sound_ranges;

use std::borrow::Cow;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_midi::drums::GmDrum;
use llamatron_midi::MAX_CC_VALUE;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};
use llamatron_synthesis::constants::file_format::MECHADRUM_SOUNDS;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::instrument_spec::RIGHTMOST_PAN;
pub use llamatron_synthesis::instrument_spec::{MIXER, PAN};
use llamatron_synthesis::plugins;
pub use llamatron_synthesis::plugins::SavedPluginState;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;
use llamatron_synthesis::synth::oscillators::kit::{self, Kit, KitVoiceSettings};
use llamatron_synthesis::synth::oscillators::{NotePlacer, Polyphony};
use llamatron_synthesis::synth::presets::SoundPreset;
use llamatron_synthesis::synth::sound::{settings as sound_settings, SynthSound};

use crate::file::constants::file_format::{InstrumentWords, KEYSWITCH_SLOT_COUNT};
use crate::objects::choices::sound_engine::{SoundEngine, SOUND_ENGINE_NAMES};
use crate::objects::ids::TrackId;
use crate::objects::instrument::gm_sounds::gm_sound_name;
use crate::objects::instrument::named_keyswitch::{NamedKeyswitch, NOTE};
use crate::objects::instrument::previews::{spoken_preview, starting_preview, PreviewKind};
use crate::objects::instrument::settings::{instrument_layout, DEVICE_CHANGES, STARTING_GM_SOUND};
pub use crate::objects::instrument::settings::{
    InstrumentContext, COMPONENT_STATE, CONTROLLER_STATE, DEVICE, GLIDES, GM_SOUND, KEYSWITCHES,
    KEYSWITCH_LEAD, PLUGIN, PLUGIN_CLASS, PREVIEW_WORDS, SOUND, SOUND_ENGINE, TRACK,
};
use crate::objects::instrument::sound::Sound;
use crate::objects::midi_devices::changes::DeviceChanges;
use crate::objects::midi_devices::settings::NAME;
use crate::objects::midi_devices::{MidiDevice, MidiDevices};
use crate::objects::pattern::Pattern;
use crate::objects::scale::NamedScale;
use crate::objects::setlist::shown::{drum_key, named_in};
use crate::objects::setlist::Setlist;
use crate::objects::track_type::TrackType;

/// The key of a MIDI keyboard that plays a built-in kit's first voice in its own octave: C1, where General MIDI puts
/// the bass drum; the keys counted up from it play the voices past an octave's twelve.
pub const FIRST_KIT_VOICE_KEY: i64 = GmDrum::KICK;

/// The place, from 0, of the voice of a built-in kit of a number of voices that a key plays (3932 A): its place in the
/// count of keys up from C1 where that reaches a voice past the twelfth, else its place in its octave, so that any C
/// plays the first voice and any C# the second.
fn kit_voice_place(key: i64, voice_count: usize) -> usize {
    let counted = usize::try_from(key - FIRST_KIT_VOICE_KEY).ok();
    let octave = HALF_STEPS_PER_OCTAVE as usize;
    match counted.filter(|place| (octave..voice_count).contains(place)) {
        Some(place) => place,
        None => key.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize,
    }
}

/// An instrument's settings, and its preview pattern, or none.
#[derive(Clone, Debug, PartialEq)]
pub struct Instrument {
    settings: Settings,
    preview: Option<Pattern>,
    /// The scale that the preview plays in, if it is not the hidden chromatic one.
    preview_scale: Option<NamedScale>,
}

impl Instrument {
    pub fn from_data(data: &Data) -> Result<Instrument, NearestValueError> {
        if !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(named(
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
        let settings = Instrument::settings_layout().settings_of(data);
        let mut instrument = Instrument { settings, preview, preview_scale };
        // The file's base64 text read once into one block each, which every copy of the set then shares (3957 A).
        for state in [&COMPONENT_STATE, &CONTROLLER_STATE] {
            let block = instrument.own(state);
            instrument.put(state, block);
        }
        // So are its plugin effects' states, its sound stored as read.
        let sound = instrument.own(&SOUND).filter(SynthSound::has_plugin_effect);
        if sound.is_some() {
            instrument.put(&SOUND, sound);
        }
        Ok(instrument)
    }

    /// The instrument of a track whose file says nothing of one: its Engine is Off.
    pub fn off() -> Instrument {
        Instrument::of(Instrument::settings_layout().settings_of(&Data::map_of(Vec::new())))
    }

    /// An instrument that plays on an engine, its other settings left out.
    fn playing_on(engine: SoundEngine) -> Instrument {
        let mut instrument = Instrument::off();
        instrument.put(&SOUND_ENGINE, Some(engine));
        instrument
    }

    /// A new track's instrument: the built-in synth, its sound starting on the first oscillators its track's type takes.
    pub fn starting(track: TrackType) -> Instrument {
        let mut instrument = Instrument::playing_on(SoundEngine::Synth);
        instrument.fit_sound(track);
        instrument
    }

    /// FluidSynth's first General MIDI sound, the piano, as a new melodic track choosing FluidSynth starts on it.
    pub fn piano() -> Instrument {
        let mut piano = Instrument::playing_on(SoundEngine::Fluidsynth);
        // The piano lies within General MIDI's sounds, so choosing FluidSynth is never refused.
        piano.start_engine(TrackType::Normal).ok();
        piano
    }

    /// Brings what choosing its engine brings, on a track of a type: FluidSynth starts a normal track's instrument with no
    /// General MIDI sound on the first, the piano, and the built-in synth fits its sound to the track.
    pub(crate) fn start_engine(&mut self, track: TrackType) -> Result<(), ValueError> {
        let lacks_gm_sound = track == TrackType::Normal && self.own(&GM_SOUND).is_none();
        if self.get(&SOUND_ENGINE) == SoundEngine::Fluidsynth && lacks_gm_sound {
            self.set(&GM_SOUND, Some(STARTING_GM_SOUND))?;
        }
        self.fit_sound(track);
        Ok(())
    }

    /// Starts a built-in synth's oscillators again on the first type a track of a type takes, where they are of a type
    /// the track does not take, as choosing that type would; any other instrument is left as it is.
    pub(crate) fn fit_sound(&mut self, track: TrackType) {
        if !self.is_built_in() {
            return;
        }
        let mut sound = self.own(&SOUND).unwrap_or_else(|| SynthSound::from_data(&Data::Null));
        let takes = track.takes();
        if oscillators::is_taken(&sound.part_type(spec::OSCILLATORS), takes) {
            return;
        }
        sound.set_part_type(spec::OSCILLATORS, oscillators::first_taken(takes));
        self.put(&SOUND, Some(sound));
    }

    /// Replaces its built-in sound whole with a preset's, its other settings left as they are.
    pub fn load_preset(&mut self, preset: &SoundPreset) {
        self.put(&SOUND, Some(preset.sound()));
    }

    /// An instrument that plays a General MIDI sound through FluidSynth, or the drum kit where the sound is None;
    /// refused for a sound General MIDI does not have.
    pub fn general_midi(sound: Option<i64>) -> Result<Instrument, ValueError> {
        let mut instrument = Instrument::playing_on(SoundEngine::Fluidsynth);
        instrument.set(&GM_SOUND, sound)?;
        Ok(instrument)
    }

    /// An instrument that plays a General MIDI sound through FluidSynth and then an effect in its first block, the
    /// effect named and its settings given, the rest at their defaults, as an organ plays through a rotating speaker.
    pub fn general_midi_through(
        sound: i64,
        effect: &str,
        settings: &[(&str, Data)],
    ) -> Result<Instrument, ValueError> {
        let mut entries = vec![(Data::text(spec::EFFECT), Data::text(effect))];
        entries.extend(settings.iter().map(|(name, value)| (Data::text(name), value.clone())));
        let block = Data::Map(entries);
        let effects = Data::map_of(vec![(spec::EFFECTS, Data::List(vec![block]))]);
        let mut instrument = Instrument::general_midi(Some(sound))?;
        instrument.put(&SOUND, Some(SynthSound::from_data(&effects)));
        Ok(instrument)
    }

    /// An instrument that plays through one of the computer's MIDI devices, by the device's name, as a test's track does.
    #[cfg(any(test, feature = "testing"))]
    pub fn through_midi_device(device: &str) -> Instrument {
        let mut instrument = Instrument::playing_on(SoundEngine::Midi);
        instrument.put(&DEVICE, Some(device.to_string()));
        instrument
    }

    /// An instrument that plays through another track's, as the drums of a split kit play through the kick's.
    pub fn through_track(track: TrackId) -> Instrument {
        let mut instrument = Instrument::playing_on(SoundEngine::OtherTrack);
        instrument.put(&TRACK, Some(track));
        instrument
    }

    pub fn preview(&self) -> Option<&Pattern> {
        self.preview.as_ref()
    }

    /// The preview pattern, to change, or None until one is made.
    pub(crate) fn preview_mut(&mut self) -> Option<&mut Pattern> {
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

    /// Makes a copy of an instrument ready to be tried, by a MIDI keyboard's keys or by Listen: where its sound says
    /// Words, with a preview that says its Preview words.
    pub fn prepare_to_try(&mut self) {
        if self.says_words() {
            self.preview = self.spoken_preview();
            self.preview_scale = None;
        }
    }

    /// The preview pattern the instrument is tried with, by a MIDI keyboard's keys or by Listen: where its sound says
    /// Words, one that says its Preview words; else its own preview pattern, where it has one.
    pub fn tried_preview(&self) -> Option<Cow<'_, Pattern>> {
        match self.says_words() {
            true => self.spoken_preview().map(Cow::Owned),
            false => self.preview.as_ref().map(Cow::Borrowed),
        }
    }

    /// A preview pattern that says the instrument's Preview words.
    fn spoken_preview(&self) -> Option<Pattern> {
        let cue = Sound::of(self).speech_cue();
        // A test checks that the spoken preview reads.
        spoken_preview(&self.get(&PREVIEW_WORDS), cue).ok()
    }

    /// The settings the file writes, and last the preview pattern and its scale, if it has them.
    pub fn to_data(&self) -> Data {
        let mut pairs = Instrument::settings_layout().written(&self.settings);
        if let Some(preview) = &self.preview {
            pairs.push((Data::text(InstrumentWords::PREVIEW), preview.to_data()));
        }
        if let Some(scale) = &self.preview_scale {
            pairs.push((Data::text(InstrumentWords::PREVIEW_SCALE), scale.to_data()));
        }
        Data::Map(pairs)
    }
}

/// The VST3 synth it plays through, as a pick and the plugin's own window change it.
impl Instrument {
    /// Play through a VST3 synth that has loaded, by its name and its class's 32 hexadecimal digits, from the plugin's
    /// own starting state; refused where either is not one the settings take.
    pub fn use_plugin(&mut self, name: &str, class: &str) -> Result<(), ValueError> {
        self.set(&SOUND_ENGINE, Some(SoundEngine::Plugin))?;
        plugins::use_plugin(self, name, class)
    }

    /// Save the state a plugin gave, where it plays through that plugin; an empty block is left out.
    pub fn save_plugin_state(&mut self, state: &SavedPluginState) {
        if self.played_plugin().as_deref() == Some(state.plugin.as_str()) {
            plugins::save_plugin_state(self, state);
        }
    }
}

/// The MIDI device it plays through, with what its track changed of the device's settings.
impl Instrument {
    /// Choose a device by its name, or none, which drops what the track set of the one before.
    pub fn choose_device(&mut self, name: Option<String>) {
        self.put(&DEVICE, name);
        self.unset(&DEVICE_CHANGES);
    }

    /// The device as the computer saves it: with nothing set but its name where it is not set up, and with nothing set
    /// at all where none is chosen.
    fn saved_device<'d>(&self, devices: &'d MidiDevices) -> Cow<'d, MidiDevice> {
        devices.device_or_blank(self.own(&DEVICE))
    }

    /// The device as the track plays it, whatever engine plays the track now: as it is saved, with what the track set
    /// in place of that.
    pub fn midi_device<'d>(&self, devices: &'d MidiDevices) -> Cow<'d, MidiDevice> {
        let saved = self.saved_device(devices);
        match self.own(&DEVICE_CHANGES) {
            Some(changes) => Cow::Owned(changes.applied_to(&saved)),
            None => saved,
        }
    }

    /// Whether the track set anything of its device that the device does not save.
    fn has_device_changes(&self) -> bool {
        self.own(&DEVICE_CHANGES).is_some()
    }

    /// Whether its device can be saved: the track set something of it, and it has a name.
    pub fn can_save_device(&self, devices: &MidiDevices) -> bool {
        self.has_device_changes() && self.midi_device(devices).has_name()
    }

    /// Whether it plays through a MIDI device: its engine is MIDI, and a device is chosen or something of one is set.
    pub fn plays_midi_device(&self) -> bool {
        self.get(&SOUND_ENGINE) == SoundEngine::Midi
            && (self.own(&DEVICE).is_some() || self.has_device_changes())
    }

    /// Changes the instrument beside the computer's devices: where the change chooses no device in place of one, the
    /// settings that the track played it with stay, but its name, as what the track sets itself.
    pub(crate) fn change_beside_devices(
        &mut self,
        devices: &MidiDevices,
        change: impl FnOnce(&mut Instrument) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let played = self.own(&DEVICE).map(|_| self.midi_device(devices).into_owned());
        change(self)?;
        if let (Some(played), None) = (played, self.own(&DEVICE)) {
            self.store_device_changes(&self.saved_device(devices), &played.without_name());
        }
        Ok(())
    }

    /// Change a setting of the device for this track alone.
    pub(crate) fn change_device(
        &mut self,
        devices: &MidiDevices,
        change: impl FnOnce(&mut MidiDevice) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let mut device = self.midi_device(devices).into_owned();
        change(&mut device)?;
        self.store_device_changes(&self.saved_device(devices), &device);
        Ok(())
    }

    /// Follow its device as it was saved, whose settings before are given for the track that saved it: that track plays
    /// what it played, any other what the device now has, each with its own changes.
    pub(crate) fn follow_saved_device(&mut self, before: &MidiDevice, saved: &MidiDevice) {
        let device = self.get(&DEVICE_CHANGES).applied_to(before);
        self.put(&DEVICE, saved.own(&NAME));
        self.store_device_changes(saved, &device);
    }

    /// Stores what a device sets otherwise than the saved one.
    fn store_device_changes(&mut self, saved: &MidiDevice, device: &MidiDevice) {
        let changes = DeviceChanges::between(saved, device);
        self.put(&DEVICE_CHANGES, Some(changes).filter(|changes| !changes.is_empty()));
    }
}

/// What the instrument's settings come to for whoever plays it.
impl Instrument {
    /// Whether it plays into one of the song's submixers: through FluidSynth, the built-in synth, a plugin, or one of the
    /// computer's MIDI devices that has an audio input.
    pub fn plays_into_a_submixer(&self, devices: &MidiDevices) -> bool {
        match self.get(&SOUND_ENGINE) {
            SoundEngine::Fluidsynth | SoundEngine::Synth | SoundEngine::Plugin => true,
            SoundEngine::Midi => self.midi_device(devices).has_audio_input(),
            SoundEngine::Off | SoundEngine::OtherTrack => false,
        }
    }

    /// The VST3 synth it plays through, by its name, where its engine is Plugin and a plugin is chosen.
    pub fn played_plugin(&self) -> Option<String> {
        if self.get(&SOUND_ENGINE) != SoundEngine::Plugin {
            return None;
        }
        self.own(&PLUGIN)
    }

    /// Whether it can make sound: whether it plays through a built-in synth, FluidSynth, a MIDI device or a plugin synth.
    pub fn can_make_sound(&self) -> bool {
        self.is_built_in()
            || self.uses_fluidsynth()
            || self.plays_midi_device()
            || self.played_plugin().is_some()
    }

    /// Whether it plays into a submixer, counted from 1.
    pub(crate) fn plays_into(&self, submixer: i64, devices: &MidiDevices) -> bool {
        self.plays_into_a_submixer(devices) && self.get(&MIXER) == submixer
    }

    /// Whether the glides of its track's steps play: a built-in synth's Glide, or a MIDI instrument's own, each off
    /// unless it is stored on. FluidSynth has no Glide and plays the glides as written.
    pub fn glides(&self) -> bool {
        match self.get(&SOUND_ENGINE) {
            SoundEngine::Fluidsynth => true,
            SoundEngine::Synth => {
                self.own(&SOUND).is_some_and(|sound| sound.get(&sound_settings::GLIDES))
            }
            _ => self.get(&GLIDES),
        }
    }

    /// The value of the pan CC, 10, that places the instrument where its Pan says, 0 to 127 with 64 the middle; None where
    /// its Pan was never set, so that nothing is sent and the player's own middle stands.
    pub fn pan_control(&self) -> Option<i64> {
        self.own(&PAN).map(pan_control_of)
    }

    /// The MIDI note of each of its keyswitch slots, by slot from 0, None for a slot with no note.
    pub fn keyswitch_notes(&self) -> Vec<Option<i64>> {
        let slots = self.keyswitch_map();
        slots.iter().map(|slot| slot.as_ref().and_then(|keyswitch| keyswitch.own(&NOTE))).collect()
    }

    /// Its keyswitch map, a keyswitch or none a slot: as written, else the one its engine declares.
    pub fn keyswitch_map(&self) -> Vec<Option<NamedKeyswitch>> {
        self.own(&KEYSWITCHES).unwrap_or_else(|| self.declared_keyswitches())
    }

    /// The keyswitch map its engine declares: a built-in synth's techniques for its sound, such as a Guitar's in its
    /// mode, each named, on the MIDI note of its
    /// slot's number, the slots after them empty; every slot empty for any other.
    fn declared_keyswitches(&self) -> Vec<Option<NamedKeyswitch>> {
        let techniques = if self.is_built_in() {
            let sound = Sound::of(self);
            let part = sound.part(spec::OSCILLATORS);
            oscillators::techniques(&sound.part_type(spec::OSCILLATORS), &part)
        } else {
            Vec::new()
        };
        let declared = |slot: usize| {
            let name = techniques.get(slot)?;
            NamedKeyswitch::new(name, slot as i64).ok()
        };
        (0..KEYSWITCH_SLOT_COUNT as usize).map(declared).collect()
    }

    /// Its keyswitch map written whole from its slots, as the Keyswitch Map dialog answers it: an empty slot blank, and
    /// no map where the slots are those its engine declares, so that a map is saved only once edited.
    pub fn set_keyswitch_map(&mut self, slots: Vec<NamedKeyswitch>) -> Result<(), ValueError> {
        let slots: Vec<Option<NamedKeyswitch>> = slots
            .into_iter()
            .map(|keyswitch| (!keyswitch.is_empty()).then_some(keyswitch))
            .collect();
        let map = (slots != self.declared_keyswitches()).then_some(slots);
        self.set(&KEYSWITCHES, map)
    }

    /// What places the notes it plays in lanes before they are played, where it is a built-in synth whose oscillators
    /// play in lanes, as a guitar's strings; none for any other.
    pub fn note_placer(&self) -> Option<NotePlacer> {
        let sound = Sound::of(self);
        self.is_built_in().then(|| NotePlacer::from_spec(&sound.part(spec::OSCILLATORS))).flatten()
    }

    /// Tunes the instrument that a hand frets, in its oscillators' own setting; nothing for one that no hand frets or
    /// that cannot be in the tuning.
    pub(crate) fn tune(&mut self, tuning: OpenTuning) -> Result<(), ValueError> {
        let Some(placer) = self.note_placer().filter(|placer| placer.can_be_in(tuning)) else {
            return Ok(());
        };
        let (name, value) = placer.tuning_data(tuning);
        let sound = Sound::of(self).with_part_value(spec::OSCILLATORS, name, value);
        self.set(&SOUND, Some(SynthSound::from_data(&sound)))
    }

    /// The note a key of a MIDI keyboard plays on it, on a track of a kind, whatever the key's octave where the track
    /// plays drums: on a built-in kit, the note of the kit's voice the key plays (`kit_voice_place`), none past its last
    /// voice; on a drum voice track, the key's letter in the set's drum octave (3931 A); else the key's own.
    pub fn key_note(&self, key: i64, track: TrackType, setlist: &Setlist) -> Option<i64> {
        let sound = Sound::of(self);
        let is_kit = oscillators::plays(&sound.part_type(spec::OSCILLATORS)) == Polyphony::Kit;
        if self.is_built_in() && is_kit {
            let kit = Kit::of(&sound.part(spec::OSCILLATORS));
            let place = kit_voice_place(key, kit.voices().items.len());
            return kit.voice(place + 1)?.own(&kit::NOTE);
        }
        match track {
            TrackType::Drum => Some(drum_key(setlist, key)),
            TrackType::Normal | TrackType::Kit => Some(key),
        }
    }

    /// The notes that MechaDrum's voices answer to where they are not their sounds' own numbers, by sound.
    /// A voice list shorter than the kit's slots is read filled, as its sound reads it.
    pub fn kit_notes(&self) -> Vec<(i64, i64)> {
        if !self.is_built_in() {
            return Vec::new();
        }
        let oscillators =
            self.own(&SOUND).and_then(|sound| sound.own(&sound_settings::OSCILLATORS));
        let voices = oscillators.as_ref().and_then(|oscillators| oscillators.get(spec::KIT_VOICES));
        let listed = voices.and_then(Data::as_list).unwrap_or(&[]);
        let mut notes = Vec::new();
        for (sound, voice) in MECHADRUM_SOUNDS.iter().zip(listed) {
            if let Some(note) = KitVoiceSettings::from_data(voice).own(&kit::NOTE) {
                notes.push((*sound, note));
            }
        }
        notes
    }

    /// The track whose instrument it plays through, where it holds no sound of its own.
    pub fn other_track(&self) -> Option<TrackId> {
        if self.get(&SOUND_ENGINE) != SoundEngine::OtherTrack {
            return None;
        }
        self.own(&TRACK)
    }

    /// The MIDI device it plays through, where its engine is MIDI and its device is chosen: one played by another engine
    /// keeps its device for when it is MIDI again, and plays nothing through it.
    pub fn played_device(&self) -> Option<String> {
        if self.get(&SOUND_ENGINE) != SoundEngine::Midi {
            return None;
        }
        self.own(&DEVICE)
    }

    /// Whether it plays through FluidSynth, which would sound a keyswitch as a note, rather than through a MIDI port.
    pub fn uses_fluidsynth(&self) -> bool {
        self.get(&SOUND_ENGINE) == SoundEngine::Fluidsynth
    }

    /// Whether it reads the keyswitch notes of a track it plays, so that they are sent to it live and included in
    /// exports: an external MIDI instrument and a plugin do, whose keyswitches choose how it plays; a built-in synth
    /// does not, which reads a note's techniques from the note itself, and whose keyswitch notes no other instrument
    /// reads the same way; nor does FluidSynth, which would sound each as a note.
    pub fn can_read_keyswitches(&self) -> bool {
        matches!(self.get(&SOUND_ENGINE), SoundEngine::Midi | SoundEngine::Plugin)
    }

    /// Whether it plays a built-in synth's sound.
    pub fn is_built_in(&self) -> bool {
        self.get(&SOUND_ENGINE) == SoundEngine::Synth
    }

    /// Whether it says Words, as a built-in synth playing Speech does.
    pub fn says_words(&self) -> bool {
        self.is_built_in() && Sound::of(self).says_words()
    }

    /// Whether a note it plays sounds for as long as the note lasts: a built-in synth's as its engine plays (a drum's
    /// hit rings out on its own), and any other instrument's, which is sent each note's end.
    pub fn plays_lengths(&self) -> bool {
        if !self.is_built_in() {
            return true;
        }
        let engine = Sound::of(self).part_type(spec::OSCILLATORS);
        oscillators::plays(&engine).plays_lengths()
    }

    /// What a track of a kind plays, as its header on Arrange names it: a built-in synth's oscillators, the General
    /// MIDI sound a melodic track plays, the MIDI device; else what makes its sound, as its Engine names it.
    pub fn shown_name(&self, track: TrackType) -> String {
        let engine = self.get(&SOUND_ENGINE);
        let own = match engine {
            SoundEngine::Synth => {
                let kind = Sound::of(self).part_type(spec::OSCILLATORS);
                Some(oscillators::shown_name(&kind).to_string())
            }
            SoundEngine::Fluidsynth if !track.is_drum() => {
                self.own(&GM_SOUND).map(|sound| gm_sound_name(sound).to_string())
            }
            SoundEngine::Midi => self.own(&DEVICE),
            SoundEngine::Plugin => self.own(&PLUGIN),
            SoundEngine::Off | SoundEngine::Fluidsynth | SoundEngine::OtherTrack => None,
        };
        own.unwrap_or_else(|| named_in(SOUND_ENGINE_NAMES, engine.word()))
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

impl<'a> HasLayout<InstrumentContext<'a>> for Instrument {
    /// An instrument set to the settings, with no preview pattern.
    fn of(settings: Settings) -> Instrument {
        Instrument { settings, preview: None, preview_scale: None }
    }

    fn layout() -> ObjectLayout<Instrument, InstrumentContext<'a>> {
        instrument_layout()
    }
}

/// The pan CC's value for a Pan's percent, rounded to the nearest.
fn pan_control_of(percent: i64) -> i64 {
    (percent * MAX_CC_VALUE + PAN_HALF_STEP) / RIGHTMOST_PAN
}

/// Half a step of Pan's percent, added so that the CC's value rounds to the nearest.
const PAN_HALF_STEP: i64 = RIGHTMOST_PAN / 2;

#[cfg(test)]
mod tests;
