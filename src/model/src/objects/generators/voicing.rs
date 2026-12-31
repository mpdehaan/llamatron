// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings by which a mode of the Style generator voices its chords, each chord in the inversion and octave nearest
//! to the one before.

use std::ops::RangeInclusive;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::format::{Format, ReadoutKind};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_strings::figures::{MSG_HIGHEST_NOTE_LABEL, MSG_LOWEST_NOTE_LABEL};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, marks};

use crate::file::constants::file_format::AccompanimentWords;
use crate::objects::generators::accompaniment::MODE;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{GeneratorSettings, GeneratorSettingsContext};

pub const MSG_VOICE_LEADING_LABEL: &str = "Voice leading";
pub const MSG_KEEP_ROOT_IN_BASS_LABEL: &str = "Keep root in bass";

/// The lowest and the highest note of the MIDI range, which leave every note where it is.
pub(crate) const EVERY_NOTE: (i64, i64) = (MIN_MIDI_NUMBER, MAX_MIDI_NUMBER);

/// How a mode voices its chords. `limits` are its lowest and highest note where none is set. `is_optional` says that it
/// voices only with Voice leading on, `limits_every_note` that the limits also move the notes it does not voice, and
/// `plays_chords` whether it plays any chords as it is set.
#[derive(Clone, Copy)]
pub(crate) struct ModeVoicing {
    pub(crate) limits: (i64, i64),
    pub(crate) is_optional: bool,
    pub(crate) limits_every_note: bool,
    pub(crate) plays_chords: fn(&GeneratorSettings) -> bool,
}

pub static VOICE_LEADING: Setting<FlagKind> =
    Setting::new(generators::VOICE_LEADING, MSG_VOICE_LEADING_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_VOICE_LEADING_NOT_TRUE_OR_FALSE);
pub static LOWEST_NOTE: Setting<WholeKind> =
    midi_note(AccompanimentWords::LOWEST_NOTE, MSG_LOWEST_NOTE_LABEL);
pub static HIGHEST_NOTE: Setting<WholeKind> =
    midi_note(AccompanimentWords::HIGHEST_NOTE, MSG_HIGHEST_NOTE_LABEL);
pub static ROOT_IN_BASS: Setting<FlagKind> =
    Setting::new(generators::ROOT_IN_BASS, MSG_KEEP_ROOT_IN_BASS_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_ROOT_IN_BASS_NOT_TRUE_OR_FALSE);

const fn midi_note(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::optional(name, label, WholeKind::between(MIN_MIDI_NUMBER, MAX_MIDI_NUMBER))
        .drawn(ControlKind::GAUGE)
        .formatted_as(
            Format::filled(marks::MSG_KEYSWITCH_NOTE, fill::NUMBER)
                .measured(fill::NAME, ReadoutKind::NoteName),
        )
}

/// Whether each chord plays nearest to the one before.
pub fn is_voiced(style: &GeneratorSettings) -> bool {
    can_voice(style) && (!is_optional(style) || style.get(&VOICE_LEADING))
}

/// The lowest note that plays: as set, else its mode's, or the highest note where that is lower.
pub fn lowest_note(style: &GeneratorSettings) -> i64 {
    let (lowest, highest) = mode_limits(style);
    let highest = style.own(&HIGHEST_NOTE).unwrap_or(highest);
    style.own(&LOWEST_NOTE).unwrap_or(lowest.min(highest))
}

/// The highest note that plays: as set, else its mode's, or the lowest note where that is higher.
pub fn highest_note(style: &GeneratorSettings) -> i64 {
    let (lowest, highest) = mode_limits(style);
    let lowest = style.own(&LOWEST_NOTE).unwrap_or(lowest);
    style.own(&HIGHEST_NOTE).unwrap_or(highest.max(lowest))
}

/// The settings with the lowest and the highest note both left out where they cross, as only a file can write them.
pub(crate) fn leave_out_crossed_limits(style: &mut GeneratorSettings) {
    let crosses = |lowest: i64| style.own(&HIGHEST_NOTE).is_some_and(|highest| lowest > highest);
    if style.own(&LOWEST_NOTE).is_some_and(crosses) {
        style.unset(&LOWEST_NOTE);
        style.unset(&HIGHEST_NOTE);
    }
}

fn mode_voicing(style: &GeneratorSettings) -> Option<ModeVoicing> {
    style.get(&MODE).voicing()
}

fn mode_limits(style: &GeneratorSettings) -> (i64, i64) {
    mode_voicing(style).map_or(EVERY_NOTE, |voicing| voicing.limits)
}

fn has_voicing(style: &GeneratorSettings) -> bool {
    mode_voicing(style).is_some()
}

fn can_voice(style: &GeneratorSettings) -> bool {
    mode_voicing(style).is_some_and(|voicing| (voicing.plays_chords)(style))
}

fn is_optional(style: &GeneratorSettings) -> bool {
    mode_voicing(style).is_some_and(|voicing| voicing.is_optional)
}

fn limits_every_note(style: &GeneratorSettings) -> bool {
    mode_voicing(style).is_some_and(|voicing| voicing.limits_every_note)
}

fn limits_voiced_notes(style: &GeneratorSettings) -> bool {
    has_voicing(style) && !limits_every_note(style)
}

fn uses_limits(style: &GeneratorSettings) -> bool {
    limits_every_note(style) || is_voiced(style)
}

fn lowest_notes(style: &GeneratorSettings, _: &GeneratorSettingsContext) -> RangeInclusive<i64> {
    MIN_MIDI_NUMBER..=highest_note(style)
}

fn highest_notes(style: &GeneratorSettings, _: &GeneratorSettingsContext) -> RangeInclusive<i64> {
    lowest_note(style)..=MAX_MIDI_NUMBER
}

/// The settings of the box Chords. A mode whose limits move every note has them in the box of what it plays.
pub(crate) fn chord_settings() -> Vec<SettingId> {
    vec![VOICE_LEADING.id(), LOWEST_NOTE.id(), HIGHEST_NOTE.id(), ROOT_IN_BASS.id()]
}

fn limit_entries() -> Vec<ObjectSetting<GeneratorSettings, GeneratorSettingsContext>> {
    let lowest = ObjectSetting::of(&LOWEST_NOTE)
        .ranged(lowest_notes)
        .defaulting_by(|style, _| PlainValue::Whole(lowest_note(style)));
    let highest = ObjectSetting::of(&HIGHEST_NOTE)
        .ranged(highest_notes)
        .defaulting_by(|style, _| PlainValue::Whole(highest_note(style)));
    vec![lowest.used_while(uses_limits), highest.used_while(uses_limits)]
}

/// Every setting, in the order of the file, the two limits a second time for a mode whose limits move every note.
pub(crate) fn entries() -> Vec<ObjectSetting<GeneratorSettings, GeneratorSettingsContext>> {
    let mut entries =
        vec![ObjectSetting::of(&VOICE_LEADING).when(is_optional).used_while(can_voice)];
    let of_chords = limit_entries().into_iter().map(|entry| entry.when(limits_voiced_notes));
    entries.extend(of_chords);
    entries.push(ObjectSetting::of(&ROOT_IN_BASS).when(has_voicing).used_while(is_voiced));
    for entry in limit_entries() {
        entries.push(entry.again().when(limits_every_note));
    }
    entries
}
