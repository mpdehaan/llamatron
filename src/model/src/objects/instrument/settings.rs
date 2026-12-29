// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of an instrument, each declared once, in the file's order: what makes its sound, the MIDI device it
//! plays through, its General MIDI sound, its Pan and the submixer it plays into, its glides, its
//! keyswitches and how early they are sent, the track it borrows, its built-in synth's
//! sound, and the words a speech synth says as it is tried.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasSettings as _, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::object::ObjectKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::text_lines::TextLinesKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_midi::{MAX_CHANNEL, MIN_CHANNEL};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, messages, midi_devices, named, synths};
use llamatron_synthesis::constants::systems::{HAS_EXTERNAL_MIDI, HOSTS_PLUGINS};
use llamatron_synthesis::constants::tabs as part_tabs;
use llamatron_synthesis::instrument_spec::{MIXER, PAN};
use llamatron_synthesis::plugins::{shown_synth, synth_choices};
use llamatron_synthesis::synth::sound::SynthSoundKind;

use crate::constants::tabs;
use crate::file::constants::file_format::{InstrumentWords, KEYSWITCH_SLOT_COUNT};
use crate::kinds::checked::CheckedKind;
use crate::objects::choices::sound_engine::{SoundEngine, SOUND_ENGINE_NAMES};
use crate::objects::fluidsynth_tracks::fluidsynth_limit;
use crate::objects::ids::TrackId;
use crate::objects::instrument::gm_sounds::{gm_families, gm_sound_choices};
use crate::objects::instrument::named_keyswitch::NamedKeyswitch;
use crate::objects::instrument::Instrument;
use crate::objects::midi_devices::changes::DeviceChangesKind;
use crate::objects::midi_devices::MidiDevices;
use crate::objects::pattern::settings::{words_refusal, WORDS_AREA};
use crate::objects::setlist::shown::named_in;
use crate::objects::song::Song;
use crate::schema::validation::{check_track_id, Blank, KnownNames};

/// The first General MIDI sound.
pub const MIN_GM_SOUND: i64 = 1;
/// The last General MIDI sound.
pub const MAX_GM_SOUND: i64 = 128;
/// How many General MIDI sounds make a family, such as the pianos.
pub const GM_FAMILY_SIZE: i64 = 8;
/// The General MIDI sound a melodic instrument starts on when FluidSynth is chosen, the Acoustic Grand Piano, so that it
/// is heard at once.
pub const STARTING_GM_SOUND: i64 = 1;
/// The least time a keyswitch is sent before its note, in milliseconds.
const MIN_KEYSWITCH_LEAD: i64 = 0;
/// The most time a keyswitch is sent before its note, in milliseconds.
const MAX_KEYSWITCH_LEAD: i64 = 500;

/// A time in milliseconds, as an instrument's page and a MIDI device's dialog show it.
pub(crate) const MILLISECONDS: Format =
    Format::filled(synths::MSG_KEYSWITCH_LEAD_SHOWN, fill::MILLISECONDS);
/// How many milliseconds before its note a keyswitch is sent where the instrument leaves it out: at the same moment.
const KEYSWITCH_LEAD_LEFT_OUT: i64 = 0;

/// What makes its sound: nothing, a MIDI port, FluidSynth, the built-in synth or another track's instrument; nothing
/// where it is left out. Each engine's own settings stay while another plays it.
pub static SOUND_ENGINE: Setting<ChoiceKind<SoundEngine>> = Setting::new(
    InstrumentWords::SOUND_ENGINE,
    synths::MSG_ENGINE_LABEL,
    ChoiceKind::named(SOUND_ENGINE_NAMES),
)
.defaulting_to(SoundEngine::Off)
.error_text(errors::ERR_BAD_SOUND_ENGINE);
/// The MIDI device it plays through while its engine is MIDI, by the name a person gave the device; none where it is left
/// out.
pub static DEVICE: Setting<TypedTextKind> =
    Setting::optional(InstrumentWords::DEVICE, synths::MSG_DEVICE_LABEL, TypedTextKind)
        .error_text(errors::ERR_DEVICE_NOT_TEXT);
/// What the track changed of its MIDI device's settings, which plays in place of what the device saves; none where it
/// changed nothing.
pub(super) static DEVICE_CHANGES: Setting<DeviceChangesKind> =
    Setting::optional(InstrumentWords::DEVICE_CHANGES, synths::MSG_DEVICE_LABEL, DeviceChangesKind);
/// The channel FluidSynth plays it on, which FluidSynth chooses itself: shown, and in no file.
static CHANNEL: Setting<WholeKind> = Setting::new(
    InstrumentWords::CHANNEL,
    synths::MSG_CHANNEL_LABEL,
    WholeKind::between(MIN_CHANNEL, MAX_CHANNEL),
)
.defaulting_to(MIN_CHANNEL);
/// The General MIDI sound FluidSynth plays it with, by its number from 1; none where it is left out.
pub static GM_SOUND: Setting<WholeKind> = Setting::optional(
    InstrumentWords::GM_SOUND,
    synths::MSG_GM_SOUND_LABEL,
    WholeKind::between(MIN_GM_SOUND, MAX_GM_SOUND),
)
.error_text(errors::ERR_BAD_GM_SOUND)
.drawn(ControlKind::SoundPicker);
/// Whether a MIDI instrument plays the glides of its track's steps; a built-in synth keeps its Glide in its sound.
pub static GLIDES: Setting<FlagKind> =
    Setting::new(InstrumentWords::GLIDES, synths::MSG_GLIDE_LABEL, FlagKind)
        .error_text(errors::ERR_GLIDES_NOT_TRUE_OR_FALSE);
/// Its keyswitch map, a keyswitch a slot, an empty slot blank; none where it is left out. The Keyswitch Map dialog
/// edits it whole.
pub static KEYSWITCHES: Setting<OptionalListKind<ObjectKind<NamedKeyswitch>>> = Setting::optional(
    InstrumentWords::KEYSWITCHES,
    synths::MSG_KEYSWITCH_MAP_LABEL,
    OptionalListKind::counted(ObjectKind::new(), (KEYSWITCH_SLOTS, KEYSWITCH_SLOTS)),
)
.error_text(errors::ERR_BAD_KEYSWITCHES);
const KEYSWITCH_SLOTS: usize = KEYSWITCH_SLOT_COUNT as usize;
/// How many milliseconds before its note a keyswitch is sent.
pub static KEYSWITCH_LEAD: Setting<WholeKind> = Setting::new(
    InstrumentWords::KEYSWITCH_LEAD,
    synths::MSG_KEYSWITCH_LEAD_LABEL,
    WholeKind::between(MIN_KEYSWITCH_LEAD, MAX_KEYSWITCH_LEAD),
)
.defaulting_to(KEYSWITCH_LEAD_LEFT_OUT)
.error_text(errors::ERR_BAD_KEYSWITCH_LEAD)
.drawn(ControlKind::GAUGE)
.formatted_as(MILLISECONDS);
/// The track whose instrument it plays through, where it is played by another track's.
pub static TRACK: Setting<CheckedKind<TrackId>> = Setting::optional(
    InstrumentWords::TRACK,
    labels::MSG_TRACK_LABEL,
    CheckedKind::by(check_other_track),
);
/// The built-in synth's sound; a kit listing fewer voices than its slots is read filled.
pub static SOUND: Setting<SynthSoundKind> =
    Setting::optional(InstrumentWords::SOUND, labels::MSG_INSTRUMENT_SOUND_LABEL, SynthSoundKind);
/// The lines a speech synth says as its instrument is tried, by a MIDI keyboard's keys or by Listen; nothing once they
/// are cleared.
pub static PREVIEW_WORDS: Setting<TextLinesKind> =
    Setting::new(InstrumentWords::PREVIEW_WORDS, synths::MSG_PREVIEW_WORDS_LABEL, TextLinesKind)
        .defaulting_to(&[synths::MSG_PREVIEW_WORDS])
        .drawn(ControlKind::TextArea(WORDS_AREA));
/// The VST3 synth it plays through while its engine is Plugin, and that plugin's class and saved state: a plugin's
/// place, declared once for a plugin synth and a plugin effect.
pub use llamatron_synthesis::plugins::{COMPONENT_STATE, CONTROLLER_STATE, PLUGIN, PLUGIN_CLASS};

/// What an instrument's settings are read beside: its song, which has the tracks it may play through and FluidSynth's
/// channels, its track, and the computer's MIDI devices.
pub struct InstrumentContext<'a> {
    pub song: &'a Song,
    pub track: TrackId,
    pub devices: &'a MidiDevices,
}

/// The track an instrument plays through: a track's id; whether the song has it is the song's to check as it is read.
fn check_other_track(
    value: &Data,
    names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    check_track_id(value, names, Blank::Refused, errors::ERR_NO_OTHER_TRACK)
}

/// A number's prompt, titled with its limits.
pub(crate) fn limited_prompt(title: &str, lowest: i64, highest: i64) -> String {
    named(title, &[(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())])
}

fn plays_midi(instrument: &Instrument) -> bool {
    instrument.get(&SOUND_ENGINE) == SoundEngine::Midi
}

fn plays_another_tracks(instrument: &Instrument) -> bool {
    instrument.get(&SOUND_ENGINE) == SoundEngine::OtherTrack
}

fn plays_a_plugin(instrument: &Instrument) -> bool {
    instrument.get(&SOUND_ENGINE) == SoundEngine::Plugin
}

/// None, then each of the computer's MIDI devices, by name, ignoring case.
fn device_choices(_: &Instrument, around: &InstrumentContext<'_>) -> Vec<LabeledChoice> {
    let mut names = around.devices.names();
    names.sort_by_key(|name| name.to_lowercase());
    let none = LabeledChoice::of(PlainValue::Nothing, marks::MSG_NONE_SHOWN.to_string());
    let devices = names.into_iter().map(|name| LabeledChoice::word(&name, name.clone()));
    std::iter::once(none).chain(devices).collect()
}

/// The name of the MIDI device it plays through, "(not set up)" after one that this computer does not have.
fn shown_device(instrument: &Instrument, around: &InstrumentContext<'_>) -> String {
    match instrument.own(&DEVICE) {
        None => marks::MSG_NONE_SHOWN.to_string(),
        Some(name) if around.devices.device(&name).is_some() => name,
        Some(name) => named(midi_devices::MSG_NOT_SET_UP, &[(fill::NAME, name.into())]),
    }
}

/// Whether it plays into one of the song's submixers, so that it has a Pan and a Mixer.
fn plays_into_a_submixer(instrument: &Instrument, around: &InstrumentContext<'_>) -> bool {
    instrument.plays_into_a_submixer(around.devices)
}

/// The engines it may take: every one that this system plays.
fn offered_engines(
    _instrument: &Instrument,
    _around: &InstrumentContext<'_>,
) -> Vec<LabeledChoice> {
    let choice = |engine: SoundEngine| {
        let name = named_in(SOUND_ENGINE_NAMES, engine.word());
        LabeledChoice::of(SOUND_ENGINE.kind().to_plain(&engine), name)
    };
    engines_on(HAS_EXTERNAL_MIDI).map(choice).collect()
}

/// The engines of a system that has external MIDI or not: every one, but MIDI where it has none, and Plugin where this
/// system hosts no plugins.
fn engines_on(has_external_midi: bool) -> impl Iterator<Item = SoundEngine> {
    SoundEngine::ALL.iter().copied().filter(move |engine| match engine {
        SoundEngine::Midi => has_external_midi,
        SoundEngine::Plugin => HOSTS_PLUGINS,
        SoundEngine::Off
        | SoundEngine::Fluidsynth
        | SoundEngine::Synth
        | SoundEngine::OtherTrack => true,
    })
}

/// Whether it plays a General MIDI sound of its own: through FluidSynth, off a drum track, whose kit plays its drums.
fn plays_a_gm_sound(instrument: &Instrument, around: &InstrumentContext<'_>) -> bool {
    instrument.uses_fluidsynth() && !around.song.is_drum_track(around.track)
}

/// The channel FluidSynth chooses itself: the drum channel for drums, else the next free one.
fn fluidsynth_channel(
    _instrument: &Instrument,
    around: &InstrumentContext<'_>,
) -> Option<&'static str> {
    match around.song.is_drum_track(around.track) {
        true => Some(synths::MSG_DRUM_CHANNEL_SHOWN),
        false => Some(synths::MSG_AUTO_CHANNEL_SHOWN),
    }
}

/// The engines it cannot take now: FluidSynth, when it has no channels for the tracks that play this instrument.
fn unavailable_engines(
    _instrument: &Instrument,
    around: &InstrumentContext<'_>,
) -> Vec<PlainValue> {
    let fluidsynth = SOUND_ENGINE.kind().to_plain(&SoundEngine::Fluidsynth);
    (!around.song.can_play_fluidsynth(around.track)).then_some(fluidsynth).into_iter().collect()
}

/// Why it cannot take an engine now: FluidSynth's limit, for an engine it cannot take.
fn engine_refusal(
    instrument: &Instrument,
    around: &InstrumentContext<'_>,
    engine: &PlainValue,
) -> Option<Refused> {
    unavailable_engines(instrument, around).contains(engine).then(fluidsynth_limit)
}

/// The other tracks of the song whose instruments it may play through, in the song's order.
fn tracks_to_use(_instrument: &Instrument, around: &InstrumentContext<'_>) -> Vec<LabeledChoice> {
    let usable = around.song.tracks_to_use(around.track);
    around.song.track_choices(|track| usable.contains(&track.id()))
}

/// An instrument's settings in the file's order, its preview pattern and its scale written after them, and its page's
/// tabs: what each Engine that plays no built-in sound adds, and the Output's.
pub(crate) fn instrument_layout<'a>() -> ObjectLayout<Instrument, InstrumentContext<'a>> {
    let lead =
        limited_prompt(messages::MSG_KEYSWITCH_LEAD_PROMPT, MIN_KEYSWITCH_LEAD, MAX_KEYSWITCH_LEAD);
    let fixed_channel = ObjectSetting::of(&CHANNEL).again();
    let voice = vec![GM_SOUND.id(), fixed_channel.id()];
    ObjectLayout::filed(vec![
        ObjectSetting::of(&SOUND_ENGINE)
            .refusing(engine_refusal)
            .offering(offered_engines)
            .unavailable(unavailable_engines)
            .not_cleared(),
        ObjectSetting::of(&PLUGIN)
            .when(plays_a_plugin)
            .offering(synth_choices)
            .shown_by(shown_synth)
            .none_labeled(marks::MSG_NONE_SHOWN),
        ObjectSetting::of(&PLUGIN_CLASS),
        ObjectSetting::of(&COMPONENT_STATE),
        ObjectSetting::of(&CONTROLLER_STATE),
        ObjectSetting::through(&DEVICE, |instrument: &mut Instrument, name| {
            instrument.choose_device(name);
            Ok(())
        })
        .when(plays_midi)
        .offering(device_choices)
        .shown_by(shown_device),
        ObjectSetting::of(&DEVICE_CHANGES),
        ObjectSetting::of(&GM_SOUND)
            .when_in(plays_a_gm_sound)
            .offering(|_, _| gm_sound_choices())
            .titled(messages::MSG_GM_SOUND_TITLE.to_string())
            .grouped(gm_families)
            .none_labeled(marks::MSG_NONE_SHOWN),
        ObjectSetting::of(&PAN).when_in(plays_into_a_submixer),
        ObjectSetting::of(&MIXER).when_in(plays_into_a_submixer),
        ObjectSetting::of(&GLIDES).when(plays_midi),
        ObjectSetting::of(&KEYSWITCHES),
        ObjectSetting::of(&KEYSWITCH_LEAD).titled(lead).when(plays_midi),
        ObjectSetting::of(&TRACK).offering(tracks_to_use).when(plays_another_tracks),
        ObjectSetting::of(&SOUND),
        ObjectSetting::of(&PREVIEW_WORDS).refusing(words_refusal).when(Instrument::says_words),
        fixed_channel.when(Instrument::uses_fluidsynth).locked(fluidsynth_channel),
    ])
    .with_tab(SettingsTab::of_place(tabs::MIDI, vec![KEYSWITCH_LEAD.id(), GLIDES.id()]))
    .with_tab(SettingsTab::of_place(tabs::OTHER_TRACK, vec![TRACK.id()]))
    .with_tab(SettingsTab::of_place(tabs::FLUIDSYNTH, voice))
    .with_tab(SettingsTab::of_place(tabs::PLUGIN, vec![PLUGIN.id()]))
    .with_tab(SettingsTab::of_place(part_tabs::OUTPUT, vec![MIXER.id(), PAN.id()]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Engine field offers MIDI only on a system that has external MIDI, and every other engine on each.
    #[test]
    fn midi_is_offered_where_the_system_has_external_midi() {
        let others = [SoundEngine::Off, SoundEngine::Fluidsynth, SoundEngine::Synth];
        for has_external_midi in [true, false] {
            let offered: Vec<SoundEngine> = engines_on(has_external_midi).collect();
            assert_eq!(offered.contains(&SoundEngine::Midi), has_external_midi, "{offered:?}");
            assert!(others.iter().all(|engine| offered.contains(engine)), "{offered:?}");
        }
    }
}
