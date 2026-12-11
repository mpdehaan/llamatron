// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of an instrument, each declared once, in the file's order: what makes its sound, the MIDI device and
//! channel it plays, its General MIDI sound, where it stands and the submixer it plays into, its glides, its
//! keyswitches and how early they are sent, how loud it plays, the track it borrows, how early its notes are sent and
//! its built-in synth's sound.

use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::described::{HasSettings as _, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_midi::{MAX_CHANNEL, MAX_VELOCITY, MIN_CHANNEL, MIN_VELOCITY};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, messages, named, synths};
use llamatron_synthesis::synth::sound::SynthSoundKind;

use crate::file::constants::file_format::InstrumentWords;
use crate::kinds::keyswitch_slots::KeyswitchSlotsKind;
use crate::objects::choices::sound_engine::{SoundEngine, SOUND_ENGINE_NAMES};
use crate::objects::instrument::Instrument;
use crate::objects::song::Song;
use crate::objects::track::TRACK_TYPE;
use crate::objects::track_type::TrackType;
use crate::schema::tables::defaults;
use crate::schema::tables::limits::{
    FIRST_SUBMIXER, MAX_GM_SOUND, MAX_INSTRUMENT_LATENCY, MAX_KEYSWITCH_LEAD, MAX_PAN,
    MAX_VELOCITY_PERCENT, MIN_GM_SOUND, MIN_INSTRUMENT_LATENCY, MIN_KEYSWITCH_LEAD, MIN_PAN,
    MIN_VELOCITY_PERCENT, SUBMIXERS,
};

/// A gauge stepped one at a time.
const GAUGE: ControlKind = ControlKind::Gauge(Gauge::even(Strides::ONES));
/// A time in milliseconds, as the Engine tab shows it.
const MILLISECONDS: Format = Format::filled(synths::MSG_KEYSWITCH_LEAD_SHOWN, fill::MILLISECONDS);
/// How many milliseconds before its note a keyswitch is sent where the instrument leaves it out: at the same moment.
const KEYSWITCH_LEAD_LEFT_OUT: i64 = 0;
/// What an accented step adds where the instrument leaves it out.
const ACCENT_LEFT_OUT: i64 = 0;

/// What makes its sound: nothing, a MIDI port, FluidSynth, the built-in synth or another track's instrument; nothing
/// where it is left out. Each engine's own settings stay while another plays it.
pub static SOUND_ENGINE: SettingDeclaration<ChoiceKind<SoundEngine>> = SettingDeclaration::new(
    InstrumentWords::SOUND_ENGINE,
    synths::MSG_ENGINE_LABEL,
    ChoiceKind::named(SOUND_ENGINE_NAMES),
)
.defaulting_to(SoundEngine::Off)
.refused_with(errors::ERR_BAD_SOUND_ENGINE);
/// The MIDI output port it plays through, while its engine is MIDI; none where it is left out.
pub static DEVICE: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(InstrumentWords::DEVICE, synths::MSG_DEVICE_LABEL, TypedTextKind)
        .refused_with(errors::ERR_DEVICE_NOT_TEXT);
/// The MIDI channel it plays on.
pub static CHANNEL: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    InstrumentWords::CHANNEL,
    synths::MSG_CHANNEL_LABEL,
    WholeKind::between(MIN_CHANNEL, MAX_CHANNEL),
)
.defaulting_to(MIN_CHANNEL)
.refused_with(errors::ERR_BAD_CHANNEL);
/// The General MIDI sound FluidSynth plays it with, by its number from 1; none where it is left out.
pub static GM_SOUND: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    InstrumentWords::GM_SOUND,
    synths::MSG_GM_SOUND_LABEL,
    WholeKind::between(MIN_GM_SOUND, MAX_GM_SOUND),
)
.refused_with(errors::ERR_BAD_GM_SOUND);
/// Where it stands in the stereo field, from 0, hard left, to 100, hard right.
pub static PAN: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    InstrumentWords::PAN,
    synths::MSG_PAN_LABEL,
    WholeKind::between(MIN_PAN, MAX_PAN),
)
.defaulting_to(defaults::DEFAULT_PAN)
.refused_with(errors::ERR_BAD_PAN)
.drawn(GAUGE)
.shown_as(Format::filled(synths::MSG_SOUND_PERCENT_SHOWN, fill::NUMBER));
/// The submixer a built-in synth or FluidSynth plays into, counted from 1.
pub static MIXER: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    InstrumentWords::MIXER,
    synths::MSG_MIXER_LABEL,
    WholeKind::between(FIRST_SUBMIXER, SUBMIXERS),
)
.defaulting_to(FIRST_SUBMIXER)
.refused_with(errors::ERR_BAD_MIXER)
.drawn(GAUGE)
.shown_as(Format::filled(synths::MSG_NUMBER_SHOWN, fill::NUMBER));
/// Whether a MIDI instrument plays the glides of its track's steps; a built-in synth keeps its Glide in its sound.
pub static GLIDES: SettingDeclaration<FlagKind> =
    SettingDeclaration::optional(InstrumentWords::GLIDES, synths::MSG_GLIDE_LABEL, FlagKind)
        .refused_with(errors::ERR_GLIDES_NOT_TRUE_OR_FALSE);
/// Its keyswitch map, a keyswitch a slot; none where it is left out.
pub static KEYSWITCHES: SettingDeclaration<KeyswitchSlotsKind> = SettingDeclaration::optional(
    InstrumentWords::KEYSWITCHES,
    synths::MSG_KEYSWITCH_MAP_LABEL,
    KeyswitchSlotsKind,
);
/// How many milliseconds before its note a keyswitch is sent.
pub static KEYSWITCH_LEAD: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    InstrumentWords::KEYSWITCH_LEAD,
    synths::MSG_KEYSWITCH_LEAD_LABEL,
    WholeKind::between(MIN_KEYSWITCH_LEAD, MAX_KEYSWITCH_LEAD),
)
.defaulting_to(KEYSWITCH_LEAD_LEFT_OUT)
.refused_with(errors::ERR_BAD_KEYSWITCH_LEAD)
.drawn(GAUGE)
.shown_as(MILLISECONDS);
/// What a step with no velocity typed plays at on its tracks.
pub static DEFAULT_VELOCITY: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    InstrumentWords::DEFAULT_VELOCITY,
    labels::MSG_DEFAULT_VELOCITY_LABEL,
    WholeKind::between(MIN_VELOCITY, MAX_VELOCITY),
)
.defaulting_to(defaults::DEFAULT_VELOCITY)
.refused_with(errors::ERR_BAD_DEFAULT_VELOCITY)
.drawn(GAUGE);
/// What an accented step adds, under its track's own.
pub static ACCENT: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    InstrumentWords::ACCENT,
    labels::MSG_ACCENT_LABEL,
    WholeKind::between(0, MAX_VELOCITY),
)
.defaulting_to(ACCENT_LEFT_OUT)
.refused_with(errors::ERR_BAD_ACCENT)
.drawn(GAUGE)
.shown_as(Format::filled(marks::MSG_ACCENT_SHOWN, fill::ACCENT));
/// How loud it plays, a percentage of its notes' velocities.
pub static VELOCITY: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    InstrumentWords::VELOCITY,
    labels::MSG_VELOCITY_PERCENT_LABEL,
    WholeKind::between(MIN_VELOCITY_PERCENT, MAX_VELOCITY_PERCENT),
)
.defaulting_to(UNCHANGED_PERCENT)
.drawn(ControlKind::Gauge(Gauge::even(Strides::PERCENT)))
.shown_as(Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT));
/// The track whose instrument it plays through, where it is played by another track's.
pub static TRACK: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(InstrumentWords::TRACK, labels::MSG_TRACK_SIDE, TypedTextKind);
/// How many milliseconds early its notes are sent.
pub static LATENCY: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    InstrumentWords::LATENCY,
    synths::MSG_LATENCY_LABEL,
    WholeKind::between(MIN_INSTRUMENT_LATENCY, MAX_INSTRUMENT_LATENCY),
)
.defaulting_to(MIN_INSTRUMENT_LATENCY)
.refused_with(errors::ERR_BAD_LATENCY)
.drawn(GAUGE)
.shown_as(MILLISECONDS);
/// The built-in synth's sound; a kit listing fewer voices than its slots is read filled.
pub static SOUND: SettingDeclaration<SynthSoundKind> = SettingDeclaration::optional(
    InstrumentWords::SOUND,
    labels::MSG_INSTRUMENT_SOUND_LABEL,
    SynthSoundKind,
);

/// Where an instrument stands: its song, which holds the tracks it may play through and FluidSynth's channels, and its
/// track's name.
pub struct InstrumentContext<'a> {
    pub song: &'a Song,
    pub track: &'a str,
}

impl InstrumentContext<'_> {
    /// The type of the instrument's track; Normal where the song holds no such track.
    pub fn track_type(&self) -> TrackType {
        self.song.track(self.track).map_or(TrackType::Normal, |track| track.get(&TRACK_TYPE))
    }
}

/// A number's prompt, titled with its limits.
fn limited_prompt(title: &str, lowest: i64, highest: i64) -> String {
    named(title, &[(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())])
}

fn plays_midi(instrument: &Instrument) -> bool {
    instrument.get(&SOUND_ENGINE) == SoundEngine::Midi
}

/// Whether it plays into one of the song's submixers: through FluidSynth or the built-in synth.
fn plays_into_a_submixer(instrument: &Instrument) -> bool {
    matches!(instrument.get(&SOUND_ENGINE), SoundEngine::Fluidsynth | SoundEngine::Synth)
}

fn plays_another_tracks(instrument: &Instrument) -> bool {
    instrument.get(&SOUND_ENGINE) == SoundEngine::OtherTrack
}

fn plays_its_own(instrument: &Instrument) -> bool {
    !plays_another_tracks(instrument)
}

/// Whether it plays a General MIDI sound of its own: through FluidSynth, off a drum track, whose kit plays its drums.
fn plays_a_gm_sound(instrument: &Instrument, around: &InstrumentContext<'_>) -> bool {
    instrument.uses_fluidsynth() && !around.track_type().is_drum()
}

/// The channel FluidSynth chooses itself: the drum channel for drums, else the next free one.
fn fluidsynth_channel(
    _instrument: &Instrument,
    around: &InstrumentContext<'_>,
) -> Option<&'static str> {
    match around.track_type().is_drum() {
        true => Some(synths::MSG_DRUM_CHANNEL_SHOWN),
        false => Some(synths::MSG_AUTO_CHANNEL_SHOWN),
    }
}

/// The engines it cannot take now: FluidSynth, when it has no channels for the tracks that play this instrument.
fn engines_out_of_reach(
    _instrument: &Instrument,
    around: &InstrumentContext<'_>,
) -> Vec<PlainValue> {
    if around.song.can_play_fluidsynth(around.track) {
        return Vec::new();
    }
    vec![SOUND_ENGINE.kind().to_plain(&SoundEngine::Fluidsynth)]
}

/// The other tracks of the song whose instruments it may play through, in the song's order.
fn tracks_to_use(_instrument: &Instrument, around: &InstrumentContext<'_>) -> Vec<ShownChoice> {
    let choice =
        |track: String| ShownChoice { value: PlainValue::Text(track.clone()), shown: track };
    around.song.tracks_to_use(around.track).into_iter().map(choice).collect()
}

/// An instrument's settings in the file's order, its preview pattern and its scale written after them, and its page's
/// tabs: the Settings tab, what every instrument has beside what its Engine adds, the Engine standing above both; and
/// FluidSynth's Voice tab.
pub(crate) fn instrument_layout<'a>() -> ObjectLayout<Instrument, InstrumentContext<'a>> {
    let channel = limited_prompt(messages::MSG_CHANNEL_PROMPT, MIN_CHANNEL, MAX_CHANNEL);
    let lead =
        limited_prompt(messages::MSG_KEYSWITCH_LEAD_PROMPT, MIN_KEYSWITCH_LEAD, MAX_KEYSWITCH_LEAD);
    let latency = limited_prompt(
        messages::MSG_LATENCY_PROMPT,
        MIN_INSTRUMENT_LATENCY,
        MAX_INSTRUMENT_LATENCY,
    );
    let every_instruments = vec![DEFAULT_VELOCITY.id(), ACCENT.id(), VELOCITY.id()];
    let engines = vec![
        DEVICE.id(),
        CHANNEL.id(),
        KEYSWITCH_LEAD.id(),
        LATENCY.id(),
        GLIDES.id(),
        MIXER.id(),
        PAN.id(),
        TRACK.id(),
    ];
    let fixed_channel = ObjectSetting::of(&CHANNEL).again();
    let voice = vec![GM_SOUND.id(), fixed_channel.id()];
    ObjectLayout::filed(vec![
        ObjectSetting::of(&SOUND_ENGINE).unavailable(engines_out_of_reach).not_cleared(),
        ObjectSetting::of(&DEVICE).when(plays_midi),
        ObjectSetting::of(&CHANNEL).prompted(channel).when(plays_midi),
        ObjectSetting::of(&GM_SOUND).when_in(plays_a_gm_sound),
        ObjectSetting::of(&PAN).when(plays_into_a_submixer),
        ObjectSetting::of(&MIXER).when(plays_into_a_submixer),
        ObjectSetting::of(&GLIDES).when(plays_midi),
        ObjectSetting::of(&KEYSWITCHES),
        ObjectSetting::of(&KEYSWITCH_LEAD).prompted(lead).when(plays_midi),
        ObjectSetting::of(&DEFAULT_VELOCITY).when(plays_its_own),
        ObjectSetting::of(&ACCENT).when(plays_its_own),
        ObjectSetting::of(&VELOCITY).when(plays_its_own),
        ObjectSetting::of(&TRACK).offering(tracks_to_use).when(plays_another_tracks),
        ObjectSetting::of(&LATENCY).prompted(latency).when(plays_midi),
        ObjectSetting::of(&SOUND),
        fixed_channel.when(Instrument::uses_fluidsynth).locked(fluidsynth_channel),
    ])
    .tab(synths::MSG_INSTRUMENT_SETTINGS_TAB, vec![(None, every_instruments), (None, engines)])
    .tab(synths::MSG_VOICE_TAB, vec![(None, voice)])
}
