// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of an instrument, each declared once, in the file's order: the MIDI device and channel it plays, its
//! General MIDI sound, where it stands and the submixer it plays into, its glides, its keyswitches and how early they
//! are sent, how loud it plays, what plays it, the track it borrows, how early its notes are sent, its built-in synth's
//! sound and its role.

use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_midi::{MAX_CHANNEL, MAX_VELOCITY, MIN_CHANNEL, MIN_VELOCITY};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, messages, named, synths};

use crate::file::constants::file_format::{
    InstrumentKind, InstrumentWords, INSTRUMENT_KINDS, INSTRUMENT_ROLES,
};
use crate::kinds::checked::CheckedDataKind;
use crate::kinds::keyswitch_slots::KeyswitchSlotsKind;
use crate::objects::instrument::Instrument;
use crate::schema::tables::defaults;
use crate::schema::tables::limits::{
    FIRST_SUBMIXER, MAX_GM_SOUND, MAX_INSTRUMENT_LATENCY, MAX_KEYSWITCH_LEAD, MAX_PAN,
    MAX_VELOCITY_PERCENT, MIN_GM_SOUND, MIN_INSTRUMENT_LATENCY, MIN_KEYSWITCH_LEAD, MIN_PAN,
    MIN_VELOCITY_PERCENT, SUBMIXERS,
};
use crate::schema::tables::settings::Check;

/// A gauge stepped one at a time.
const GAUGE: ControlKind = ControlKind::Gauge(Gauge::even(Strides::ONES));
/// A time in milliseconds, as the Engine tab shows it.
const MILLISECONDS: Format = Format::filled(synths::MSG_KEYSWITCH_LEAD_SHOWN, fill::MILLISECONDS);
/// How many milliseconds before its note a keyswitch is sent where the instrument leaves it out: at the same moment.
const KEYSWITCH_LEAD_LEFT_OUT: i64 = 0;
/// What an accented step adds where the instrument leaves it out.
const ACCENT_LEFT_OUT: i64 = 0;

/// The MIDI output port it plays through; it plays through none where it is left out.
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
/// What plays it: nothing, MIDI, the built-in synth or another track's instrument; MIDI where it is left out, and
/// written whenever it is set.
pub static KIND: SettingDeclaration<WordListKind> = SettingDeclaration::optional(
    InstrumentWords::KIND,
    synths::MSG_ENGINE_LABEL,
    WordListKind::as_written(INSTRUMENT_KINDS),
)
.defaulting_to(InstrumentKind::MIDI)
.refused_with(errors::ERR_BAD_INSTRUMENT_KIND);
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
/// The built-in synth's sound, kept as its data until its parts are objects of their own; a kit listing fewer voices
/// than its slots is read filled.
pub static SOUND: SettingDeclaration<CheckedDataKind> = SettingDeclaration::optional(
    InstrumentWords::SOUND,
    labels::MSG_INSTRUMENT_SOUND_LABEL,
    CheckedDataKind::by(Check::Sound),
);
/// Whether it plays drums or notes; as its track does where it is left out.
pub static ROLE: SettingDeclaration<WordListKind> = SettingDeclaration::optional(
    InstrumentWords::ROLE,
    labels::MSG_INSTRUMENT_ROLE_LABEL,
    WordListKind::as_written(INSTRUMENT_ROLES),
)
.refused_with(errors::ERR_BAD_INSTRUMENT_ROLE);

/// A number's prompt, titled with its limits.
fn limited_prompt(title: &str, lowest: i64, highest: i64) -> String {
    named(title, &[(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())])
}

/// An instrument's settings in the file's order, its preview pattern and its scale written after them.
pub(crate) fn instrument_layout() -> ObjectLayout<Instrument> {
    let channel = limited_prompt(messages::MSG_CHANNEL_PROMPT, MIN_CHANNEL, MAX_CHANNEL);
    let lead =
        limited_prompt(messages::MSG_KEYSWITCH_LEAD_PROMPT, MIN_KEYSWITCH_LEAD, MAX_KEYSWITCH_LEAD);
    let latency = limited_prompt(
        messages::MSG_LATENCY_PROMPT,
        MIN_INSTRUMENT_LATENCY,
        MAX_INSTRUMENT_LATENCY,
    );
    ObjectLayout::filed(vec![
        ObjectSetting::of(&DEVICE),
        ObjectSetting::of(&CHANNEL).prompted(channel),
        ObjectSetting::of(&GM_SOUND),
        ObjectSetting::of(&PAN),
        ObjectSetting::of(&MIXER),
        ObjectSetting::of(&GLIDES),
        ObjectSetting::of(&KEYSWITCHES),
        ObjectSetting::of(&KEYSWITCH_LEAD).prompted(lead),
        ObjectSetting::of(&DEFAULT_VELOCITY),
        ObjectSetting::of(&ACCENT),
        ObjectSetting::of(&VELOCITY),
        ObjectSetting::of(&KIND),
        ObjectSetting::of(&TRACK),
        ObjectSetting::of(&LATENCY).prompted(latency),
        ObjectSetting::of(&SOUND),
        ObjectSetting::of(&ROLE),
    ])
}
