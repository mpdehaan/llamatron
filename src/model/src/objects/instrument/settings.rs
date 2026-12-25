// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of an instrument, each declared once, in the file's order: what makes its sound, the MIDI device and
//! channel it plays, its General MIDI sound, where it stands and the submixer it plays into, its glides, its
//! keyswitches and how early they are sent, the track it borrows, how early its notes are sent, its built-in synth's
//! sound, and the words a speech synth says as it is tried.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasSettings as _, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::bytes::BytesKind;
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
use llamatron_strings::{errors, labels, marks, messages, named, synths};
use llamatron_synthesis::constants::tabs as part_tabs;
use llamatron_synthesis::instrument_spec::{MIXER, PAN};
use llamatron_synthesis::synth::sound::SynthSoundKind;

use crate::constants::systems::HOSTS_PLUGINS;
use crate::constants::tabs;
use crate::file::constants::file_format::{InstrumentWords, KEYSWITCH_SLOT_COUNT};
use crate::kinds::checked::CheckedKind;
use crate::objects::choices::sound_engine::{SoundEngine, SOUND_ENGINE_NAMES};
use crate::objects::fluidsynth_tracks::fluidsynth_limit;
use crate::objects::ids::TrackId;
use crate::objects::instrument::gm_sounds::{gm_families, gm_sound_choices};
use crate::objects::instrument::named_keyswitch::NamedKeyswitch;
use crate::objects::instrument::plugins::{plugin_choices, shown_plugin};
use crate::objects::instrument::Instrument;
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
/// The least latency an instrument names, in milliseconds.
const MIN_INSTRUMENT_LATENCY: i64 = 0;
/// The most latency an instrument names, in milliseconds.
const MAX_INSTRUMENT_LATENCY: i64 = 500;

/// A time in milliseconds, as the Engine tab shows it.
const MILLISECONDS: Format = Format::filled(synths::MSG_KEYSWITCH_LEAD_SHOWN, fill::MILLISECONDS);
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
/// The MIDI output port it plays through, while its engine is MIDI; none where it is left out.
pub static DEVICE: Setting<TypedTextKind> =
    Setting::optional(InstrumentWords::DEVICE, synths::MSG_DEVICE_LABEL, TypedTextKind)
        .error_text(errors::ERR_DEVICE_NOT_TEXT);
/// The MIDI channel it plays on.
pub static CHANNEL: Setting<WholeKind> = Setting::new(
    InstrumentWords::CHANNEL,
    synths::MSG_CHANNEL_LABEL,
    WholeKind::between(MIN_CHANNEL, MAX_CHANNEL),
)
.defaulting_to(MIN_CHANNEL)
.error_text(errors::ERR_BAD_CHANNEL);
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
/// How many milliseconds early its notes are sent.
pub static LATENCY: Setting<WholeKind> = Setting::new(
    InstrumentWords::LATENCY,
    synths::MSG_LATENCY_LABEL,
    WholeKind::between(MIN_INSTRUMENT_LATENCY, MAX_INSTRUMENT_LATENCY),
)
.defaulting_to(MIN_INSTRUMENT_LATENCY)
.error_text(errors::ERR_BAD_LATENCY)
.drawn(ControlKind::GAUGE)
.formatted_as(MILLISECONDS);
/// The built-in synth's sound; a kit listing fewer voices than its slots is read filled.
pub static SOUND: Setting<SynthSoundKind> =
    Setting::optional(InstrumentWords::SOUND, labels::MSG_INSTRUMENT_SOUND_LABEL, SynthSoundKind);
/// The lines a speech synth says as its instrument is tried, by a MIDI keyboard's keys or by Listen; nothing once they
/// are cleared.
pub static PREVIEW_WORDS: Setting<TextLinesKind> =
    Setting::new(InstrumentWords::PREVIEW_WORDS, synths::MSG_PREVIEW_WORDS_LABEL, TextLinesKind)
        .defaulting_to(&[synths::MSG_PREVIEW_WORDS])
        .drawn(ControlKind::TextArea(WORDS_AREA));
/// The VST3 synth it plays through while its engine is Plugin, by its folder's name without `.vst3`; none where it is
/// left out.
pub static PLUGIN: Setting<TypedTextKind> =
    Setting::optional(InstrumentWords::PLUGIN, labels::MSG_PLUGIN_LABEL, TypedTextKind)
        .error_text(errors::ERR_PLUGIN_NOT_TEXT);
/// The class of its plugin it plays, as 32 hexadecimal digits; none until the plugin has loaded.
pub static PLUGIN_CLASS: Setting<TypedTextKind> =
    Setting::optional(InstrumentWords::PLUGIN_CLASS, labels::MSG_PLUGIN_LABEL, TypedTextKind)
        .error_text(errors::ERR_PLUGIN_CLASS_NOT_TEXT);
/// The two blocks of its plugin's saved state, its sound engine's and its controls', each in the plugin's own format;
/// none where the plugin gave none.
pub static COMPONENT_STATE: Setting<BytesKind> =
    Setting::optional(InstrumentWords::COMPONENT_STATE, labels::MSG_PLUGIN_LABEL, BytesKind);
pub static CONTROLLER_STATE: Setting<BytesKind> =
    Setting::optional(InstrumentWords::CONTROLLER_STATE, labels::MSG_PLUGIN_LABEL, BytesKind);

/// Where an instrument stands: its song, which holds the tracks it may play through and FluidSynth's channels, and its
/// track.
pub struct InstrumentContext<'a> {
    pub song: &'a Song,
    pub track: TrackId,
}

/// The track an instrument plays through: a track's id; whether the song has it is the song's to check as it is read.
fn check_other_track(
    value: &Data,
    names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    check_track_id(value, names, Blank::Refused, errors::ERR_NO_OTHER_TRACK)
}

/// A number's prompt, titled with its limits.
fn limited_prompt(title: &str, lowest: i64, highest: i64) -> String {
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

/// The engines it may take: every one, but Plugin on a system that hosts no plugins.
fn offered_engines(
    _instrument: &Instrument,
    _around: &InstrumentContext<'_>,
) -> Vec<LabeledChoice> {
    let is_offered = |engine: &&SoundEngine| HOSTS_PLUGINS || **engine != SoundEngine::Plugin;
    let offered = SoundEngine::ALL.iter().filter(is_offered);
    let choice = |engine: &SoundEngine| {
        let name = named_in(SOUND_ENGINE_NAMES, engine.word());
        LabeledChoice::of(SOUND_ENGINE.kind().to_plain(engine), name)
    };
    offered.map(choice).collect()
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
/// tabs: what an Engine that plays no built-in sound adds, FluidSynth's Voice tab, and the Output's.
pub(crate) fn instrument_layout<'a>() -> ObjectLayout<Instrument, InstrumentContext<'a>> {
    let channel = limited_prompt(messages::MSG_CHANNEL_PROMPT, MIN_CHANNEL, MAX_CHANNEL);
    let lead =
        limited_prompt(messages::MSG_KEYSWITCH_LEAD_PROMPT, MIN_KEYSWITCH_LEAD, MAX_KEYSWITCH_LEAD);
    let latency = limited_prompt(
        messages::MSG_LATENCY_PROMPT,
        MIN_INSTRUMENT_LATENCY,
        MAX_INSTRUMENT_LATENCY,
    );
    let engine =
        vec![DEVICE.id(), CHANNEL.id(), KEYSWITCH_LEAD.id(), LATENCY.id(), GLIDES.id(), TRACK.id()];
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
            .offering(plugin_choices)
            .shown_by(shown_plugin)
            .none_labeled(marks::MSG_NONE_SHOWN),
        ObjectSetting::of(&PLUGIN_CLASS),
        ObjectSetting::of(&COMPONENT_STATE),
        ObjectSetting::of(&CONTROLLER_STATE),
        ObjectSetting::of(&DEVICE).when(plays_midi),
        ObjectSetting::of(&CHANNEL).titled(channel).when(plays_midi),
        ObjectSetting::of(&GM_SOUND)
            .when_in(plays_a_gm_sound)
            .offering(|_, _| gm_sound_choices())
            .titled(messages::MSG_GM_SOUND_TITLE.to_string())
            .grouped(gm_families)
            .none_labeled(marks::MSG_NONE_SHOWN),
        ObjectSetting::of(&PAN).when(Instrument::plays_into_a_submixer),
        ObjectSetting::of(&MIXER).when(Instrument::plays_into_a_submixer),
        ObjectSetting::of(&GLIDES).when(plays_midi),
        ObjectSetting::of(&KEYSWITCHES),
        ObjectSetting::of(&KEYSWITCH_LEAD).titled(lead).when(plays_midi),
        ObjectSetting::of(&TRACK).offering(tracks_to_use).when(plays_another_tracks),
        ObjectSetting::of(&LATENCY).titled(latency).when(plays_midi),
        ObjectSetting::of(&SOUND),
        ObjectSetting::of(&PREVIEW_WORDS).refusing(words_refusal).when(Instrument::says_words),
        fixed_channel.when(Instrument::uses_fluidsynth).locked(fluidsynth_channel),
    ])
    .with_tab(SettingsTab::of_place(tabs::ENGINE, engine))
    .tab(tabs::VOICE, vec![(labels::MSG_SOUND_HEADING, voice)])
    .tab(tabs::PLUGIN, vec![(labels::MSG_PLUGIN_ENGINE_HEADING, vec![PLUGIN.id()])])
    .with_tab(SettingsTab::of_place(part_tabs::OUTPUT, vec![MIXER.id(), PAN.id()]))
}
