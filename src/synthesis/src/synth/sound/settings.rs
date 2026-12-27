// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a whole sound, each declared once in its file's order: its volume, its glide, its voices, how its notes share a filter, the two connections it may switch off,
//! and its parts, each kept as its data for its type's object to read.

use std::ops::RangeInclusive;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings as _, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::synths;

use super::kind::SoundPartKind;
use super::SynthSound;
use crate::constants::file_format::{FilterSharingWords, GlideShapeWords, SoundWords};
use crate::constants::spec;
use crate::declared::{gauge, milliseconds};
use crate::synth::text::{MSG_FILTER_SHARING_NAMES, MSG_GLIDE_SHAPE_NAMES};
use crate::{Unit, FULL_PERCENT};

/// The loudest a sound's Volume goes, in percent.
pub(crate) const MAX_VOLUME_PERCENT: i64 = 150;
/// The most notes a sound plays at once.
pub const MAX_VOICES: i64 = 8;
/// The longest Glide time, in milliseconds.
pub(crate) const MAX_GLIDE_MS: i64 = 2000;
/// The Volume a sound plays at where it leaves it out, in percent.
const STARTING_VOLUME: i64 = 90;
/// The Volume at which a sound plays at its full level, in percent: a sound made outside the built-in synth as
/// FluidSynth or its plugin makes it.
pub const FULL_VOLUME: i64 = FULL_PERCENT;
/// The fewest notes a sound plays at once, as it plays where nothing gives its Voices.
const ONE_VOICE: i64 = 1;

/// How a glide moves from one pitch to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlideShape {
    /// A capacitor charging: fast at first, then settling.
    FixedLog,
    /// A straight line that takes the glide's time whatever the distance.
    FixedLinear,
    /// A straight line that takes the glide's time to cross an octave.
    Linear,
}

impl ClosedSet for GlideShape {
    const ALL: &'static [GlideShape] =
        &[GlideShape::FixedLog, GlideShape::FixedLinear, GlideShape::Linear];
    const WORDS: &'static [&'static str] =
        &[GlideShapeWords::FIXED_LOG, GlideShapeWords::FIXED_LINEAR, GlideShapeWords::LINEAR];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Whether a sound's notes share one filter or each have a filter of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterSharing {
    Shared,
    PerNote,
}

impl ClosedSet for FilterSharing {
    const ALL: &'static [FilterSharing] = &[FilterSharing::Shared, FilterSharing::PerNote];
    const WORDS: &'static [&'static str] =
        &[FilterSharingWords::SHARED, FilterSharingWords::PER_NOTE];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// How loud it plays, stepped a percent at a time.
pub static VOLUME: Setting<WholeKind> =
    gauge(spec::VOLUME, synths::MSG_VOLUME_LABEL, (0, MAX_VOLUME_PERCENT), Unit::Percent)
        .drawn(ControlKind::GAUGE)
        .defaulting_to(STARTING_VOLUME);
/// Whether the glides of its track's steps play.
pub static GLIDES: Setting<FlagKind> =
    Setting::new(spec::GLIDES, synths::MSG_GLIDE_LABEL, FlagKind);
/// How long a glide takes, in milliseconds.
pub static GLIDE: Setting<WholeKind> =
    milliseconds(spec::GLIDE, synths::MSG_GLIDE_TIME_LABEL, (0, MAX_GLIDE_MS));
pub static GLIDE_SHAPE: Setting<ChoiceKind<GlideShape>> = Setting::new(
    spec::GLIDE_SHAPE,
    synths::MSG_GLIDE_SHAPE_LABEL,
    ChoiceKind::named(MSG_GLIDE_SHAPE_NAMES),
);
/// How many notes it plays at once.
pub static VOICES: Setting<WholeKind> =
    Setting::new(spec::VOICES, synths::MSG_VOICES_LABEL, WholeKind::between(ONE_VOICE, MAX_VOICES))
        .defaulting_to(ONE_VOICE);
/// Whether its notes each have a filter of their own or share one.
pub static FILTER_SHARING: Setting<ChoiceKind<FilterSharing>> = Setting::new(
    spec::FILTER_SHARING,
    synths::MSG_FILTER_SHARING_LABEL,
    ChoiceKind::named(MSG_FILTER_SHARING_NAMES),
);
/// Whether Env 2's connection to the filter is off.
pub static DISCONNECT_FILTER: Setting<FlagKind> =
    Setting::new(spec::DISCONNECT_FILTER, synths::MSG_TO_FILTER_LABEL, FlagKind);
/// Whether Env 1's connection to the Amp is off.
pub static DISCONNECT_AMP: Setting<FlagKind> =
    Setting::new(spec::DISCONNECT_AMP, synths::MSG_TO_AMP_LABEL, FlagKind);
pub static OSCILLATORS: Setting<SoundPartKind> =
    Setting::optional(spec::OSCILLATORS, synths::MSG_OSCILLATORS_TAB, SoundPartKind);
/// Its three envelopes, a list in their slots' order.
pub(crate) static ENVELOPES: Setting<SoundPartKind> =
    Setting::optional(spec::ENVELOPES, synths::MSG_ENVELOPES_TAB, SoundPartKind);
pub(crate) static FILTER: Setting<SoundPartKind> =
    Setting::optional(SoundWords::FILTER, synths::MSG_FILTER_TAB, SoundPartKind);
pub(crate) static AMP: Setting<SoundPartKind> =
    Setting::optional(spec::AMP, synths::MSG_AMP_TAB, SoundPartKind);
/// Its Modulators slots, a list.
pub(crate) static LFOS: Setting<SoundPartKind> =
    Setting::optional(spec::LFOS, synths::MSG_LFOS_TAB, SoundPartKind);
/// Its effect blocks, a list.
pub(crate) static EFFECTS: Setting<SoundPartKind> =
    Setting::optional(spec::EFFECTS, synths::MSG_FX_TAB, SoundPartKind);
/// Its Mod Matrix routes, a list.
pub(crate) static MATRIX: Setting<SoundPartKind> =
    Setting::optional(spec::MATRIX, synths::MSG_MATRIX_TAB, SoundPartKind);

/// The parts and lists a sound holds as their data, each by its word in the file.
pub(super) static PARTS: [&Setting<SoundPartKind>; 7] =
    [&OSCILLATORS, &ENVELOPES, &FILTER, &AMP, &LFOS, &EFFECTS, &MATRIX];

/// One of the connections it may switch off, as its page shows it: on while the connection is, the way round from how
/// the sound stores it, and off where a part's type switches it off unless it is switched on by hand.
fn connection(setting: &'static Setting<FlagKind>) -> ValueAccess<SynthSound> {
    ValueAccess::of(
        move |sound: &SynthSound| sound.own(setting).map(|off| !off),
        move |sound: &mut SynthSound, on: Option<bool>| sound.switch_connection(setting, on),
        move |sound: &SynthSound| !sound.connection_off(setting),
    )
}

/// The Voices a sound may play: one up to the most its oscillators' type plays.
fn voice_counts<C>(sound: &SynthSound, _: &C) -> RangeInclusive<i64> {
    ONE_VOICE..=sound.most_voices()
}

/// A sound's settings in its file's order, each shown while the sound's type offers it.
pub(super) fn sound_layout<C>() -> ObjectLayout<SynthSound, C> {
    ObjectLayout::filed(vec![
        ObjectSetting::of(&VOLUME),
        ObjectSetting::of(&GLIDES).when(SynthSound::glides_offered),
        ObjectSetting::of(&GLIDE).when(SynthSound::glides_offered),
        ObjectSetting::of(&GLIDE)
            .again()
            .labeled(synths::MSG_PITCH_GLIDE_LABEL)
            .when(SynthSound::has_pitch_glide),
        ObjectSetting::of(&GLIDE_SHAPE).when(SynthSound::glides_offered),
        ObjectSetting::of(&VOICES).when(SynthSound::has_voices).ranged(voice_counts),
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
