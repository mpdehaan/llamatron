// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a whole sound, each declared once in its file's order: its engine, whose preset gives what the sound
//! leaves out, its volume, its glide, its voices, how its notes share a filter, the two connections it may switch off,
//! and its parts, each kept as its data for its type's object to read.

use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::described::{HasSettings as _, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::value::ValueAccess;
use llamatron_strings::synths;

use super::kind::SoundPartKind;
use super::SynthSound;
use crate::constants::file_format::{FilterSharing, GlideShape, SoundWords};
use crate::constants::spec;
use crate::declared::{gauge, milliseconds};
use crate::synth::text::{MSG_FILTER_SHARING_NAMES, MSG_GLIDE_SHAPE_NAMES};
use crate::Unit;

/// The loudest a sound's Volume goes, in percent.
pub const MAX_VOLUME_PERCENT: i64 = 150;
/// The most notes a sound plays at once.
pub const MAX_VOICES: i64 = 8;
/// The longest Glide time, in milliseconds.
pub const MAX_GLIDE_MS: i64 = 2000;
/// The Volume a sound plays at where it leaves it out, in percent.
const STARTING_VOLUME: i64 = 90;
/// The fewest notes a sound plays at once, as it plays where nothing gives its Voices.
const ONE_VOICE: i64 = 1;

/// The type of oscillators whose preset gives what the sound leaves out.
pub static ENGINE: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::new(SoundWords::ENGINE, synths::MSG_ENGINE_LABEL, TypedTextKind)
        .defaulting_to(spec::BASIC);
/// How loud it plays, stepped a percent at a time.
pub static VOLUME: SettingDeclaration<WholeKind> =
    gauge(spec::VOLUME, synths::MSG_VOLUME_LABEL, (0, MAX_VOLUME_PERCENT), Unit::Percent)
        .drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
        .defaulting_to(STARTING_VOLUME);
/// Whether the glides of its track's steps play.
pub static GLIDES: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::GLIDES, synths::MSG_GLIDE_LABEL, FlagKind);
/// How long a glide takes, in milliseconds.
pub static GLIDE: SettingDeclaration<WholeKind> =
    milliseconds(spec::GLIDE, synths::MSG_GLIDE_TIME_LABEL, (0, MAX_GLIDE_MS));
pub static GLIDE_SHAPE: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    spec::GLIDE_SHAPE,
    synths::MSG_GLIDE_SHAPE_LABEL,
    WordListKind::named(MSG_GLIDE_SHAPE_NAMES),
)
.defaulting_to(GlideShape::FIXED_LOG);
/// How many notes it plays at once.
pub static VOICES: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    spec::VOICES,
    synths::MSG_VOICES_LABEL,
    WholeKind::between(ONE_VOICE, MAX_VOICES),
)
.defaulting_to(ONE_VOICE);
/// Whether its notes each have a filter of their own or share one.
pub static FILTER_SHARING: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    spec::FILTER_SHARING,
    synths::MSG_FILTER_SHARING_LABEL,
    WordListKind::named(MSG_FILTER_SHARING_NAMES),
)
.defaulting_to(FilterSharing::SHARED);
/// Whether Env 2's connection to the filter is off.
pub static DISCONNECT_FILTER: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::DISCONNECT_FILTER, synths::MSG_TO_FILTER_LABEL, FlagKind);
/// Whether Env 1's connection to the Amp is off.
pub static DISCONNECT_AMP: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::DISCONNECT_AMP, synths::MSG_TO_AMP_LABEL, FlagKind);
pub static OSCILLATORS: SettingDeclaration<SoundPartKind> =
    SettingDeclaration::optional(spec::OSCILLATORS, synths::MSG_OSCILLATORS_TAB, SoundPartKind);
/// Its three envelopes, a list in their slots' order.
pub static ENVELOPES: SettingDeclaration<SoundPartKind> =
    SettingDeclaration::optional(spec::ENVELOPES, synths::MSG_ENVELOPES_TAB, SoundPartKind);
pub static FILTER: SettingDeclaration<SoundPartKind> =
    SettingDeclaration::optional(SoundWords::FILTER, synths::MSG_FILTER_TAB, SoundPartKind);
pub static AMP: SettingDeclaration<SoundPartKind> =
    SettingDeclaration::optional(spec::AMP, synths::MSG_AMP_TAB, SoundPartKind);
/// Its Modulators slots, a list.
pub static LFOS: SettingDeclaration<SoundPartKind> =
    SettingDeclaration::optional(spec::LFOS, synths::MSG_LFOS_TAB, SoundPartKind);
/// Its effect blocks, a list.
pub static EFFECTS: SettingDeclaration<SoundPartKind> =
    SettingDeclaration::optional(spec::EFFECTS, synths::MSG_FX_TAB, SoundPartKind);
/// Its Mod Matrix routes, a list.
pub static MATRIX: SettingDeclaration<SoundPartKind> =
    SettingDeclaration::optional(spec::MATRIX, synths::MSG_MATRIX_TAB, SoundPartKind);

/// The parts and lists a sound holds as their data, each by its word in the file.
pub(super) static PARTS: [&SettingDeclaration<SoundPartKind>; 7] =
    [&OSCILLATORS, &ENVELOPES, &FILTER, &AMP, &LFOS, &EFFECTS, &MATRIX];

/// One of the connections it may switch off, as its page shows it: on while the connection is, the way round from how
/// the sound holds it, and off where a part's type switches it off unless it is switched on by hand.
fn connection(setting: &'static SettingDeclaration<FlagKind>) -> ValueAccess<SynthSound> {
    ValueAccess::of(
        move |sound: &SynthSound| sound.own(setting).map(|off| !off),
        move |sound: &mut SynthSound, on: Option<bool>| sound.set(setting, on.map(|on| !on)),
        move |sound: &SynthSound| !sound.connection_off(setting.name()),
    )
}

/// A sound's settings in its file's order, each shown while the sound's type offers it.
pub(super) fn sound_layout<C>() -> ObjectLayout<SynthSound, C> {
    ObjectLayout::filed(vec![
        ObjectSetting::of(&ENGINE),
        ObjectSetting::of(&VOLUME),
        ObjectSetting::of(&GLIDES).when(SynthSound::glides_offered),
        ObjectSetting::of(&GLIDE).when(SynthSound::glides_offered),
        ObjectSetting::of(&GLIDE_SHAPE).when(SynthSound::glides_offered),
        ObjectSetting::of(&VOICES).when(SynthSound::has_voices),
        ObjectSetting::of(&FILTER_SHARING).when(SynthSound::plays_chords),
        ObjectSetting::with_access(&DISCONNECT_FILTER, || connection(&DISCONNECT_FILTER))
            .when(SynthSound::reaches_filter),
        ObjectSetting::with_access(&DISCONNECT_AMP, || connection(&DISCONNECT_AMP)),
        ObjectSetting::of(&OSCILLATORS),
        ObjectSetting::of(&ENVELOPES),
        ObjectSetting::of(&FILTER),
        ObjectSetting::of(&AMP),
        ObjectSetting::of(&LFOS),
        ObjectSetting::of(&EFFECTS),
        ObjectSetting::of(&MATRIX),
    ])
}
