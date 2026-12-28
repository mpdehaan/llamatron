// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum as a kit: twelve voices in place of the oscillators, each a machine of its own with its level and its pan.

pub(crate) mod part_config;
pub mod pictures;
mod presets;
mod settings;
pub mod text;

use llamatron_core::data::Data;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::format::{Format, ReadoutKind};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_midi::drums::GmDrum;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks};

pub use self::settings::{Kit, KitVoiceSettings};
use super::{
    no_techniques, untuned, Aliasing, CompiledOscillators, GlideSupport, OscillatorCount,
    OscillatorEntry, Polyphony, Suitability, Tracking,
};
use crate::constants::file_format::KitVoiceWords;
use crate::constants::spec;
use crate::{declared, MatrixOffers, Part, PartConfig};

/// A voice's level where it has none of its own, in percent.
pub(crate) const DEFAULT_LEVEL: i64 = 100;
/// How far a voice's Pan reaches either way.
pub const MOST_PAN: i64 = 50;
const VOICE_COUNT: usize = 12;
/// The choke group the two hats share.
const HATS_CHOKE: i64 = 1;
const LEFT_TOM_PAN: i64 = -20;
const RIGHT_TOM_PAN: i64 = 20;

/// A voice's name, its slot's where it has none of its own.
pub static NAME: Setting<TypedTextKind> =
    Setting::new(KitVoiceWords::NAME, labels::MSG_NAME_LABEL, TypedTextKind);
/// How loud a voice is, in percent, stepping by one.
pub static LEVEL: Setting<WholeKind> =
    declared::percent(spec::LEVEL, text::MSG_LEVEL, DEFAULT_LEVEL).drawn(ControlKind::GAUGE);
pub static PAN: Setting<WholeKind> =
    declared::bounded(KitVoiceWords::PAN, text::MSG_PAN, (-MOST_PAN, MOST_PAN), text::MSG_PAN_UNIT);
/// The note that plays a voice, shown with its name; written whenever it is set, since each voice answers a note of its
/// own and none is everyone's default: a voice that leaves it out answers no note. It shows the kick's while left out.
pub static NOTE: Setting<WholeKind> = Setting::optional(
    KitVoiceWords::NOTE,
    text::MSG_NOTE,
    WholeKind::between(MIN_MIDI_NUMBER, MAX_MIDI_NUMBER),
)
.formatted_as(
    Format::filled(marks::MSG_KEYSWITCH_NOTE, fill::NUMBER)
        .measured(fill::NAME, ReadoutKind::NoteName),
)
.with_unset_value(GmDrum::KICK);

const fn machine(name: &'static str) -> (&'static str, PartConfig) {
    (spec::MACHINE, PartConfig::Text(name))
}

const fn note(number: i64) -> (&'static str, PartConfig) {
    (KitVoiceWords::NOTE, PartConfig::Whole(number))
}

const fn knobs(numbers: &'static [i64]) -> (&'static str, PartConfig) {
    (spec::KNOBS, PartConfig::Wholes(numbers))
}

const fn pan(amount: i64) -> (&'static str, PartConfig) {
    (KitVoiceWords::PAN, PartConfig::Whole(amount))
}

const fn level(percent: i64) -> (&'static str, PartConfig) {
    (spec::LEVEL, PartConfig::Whole(percent))
}

const CHOKED: (&str, PartConfig) = (spec::CHOKE, PartConfig::Whole(HATS_CHOKE));

/// The Pitch, Decay, Color, Shape and Sweep of the voices that share a machine.
const CLOSED_HAT: &[i64] = &[84, 14, 72, 64, 64];
const OPEN_HAT: &[i64] = &[80, 84, 72, 64, 64];
const LOW_TOM: &[i64] = &[36, 64, 40, 64, 40];
const MID_TOM: &[i64] = &[60, 60, 40, 64, 40];
const HIGH_TOM: &[i64] = &[84, 56, 40, 64, 40];

/// What each voice starts as, in order. Every hit has one peak, so the levels are what balances the kit to the ear
/// (../llamatron_designs/notes/synthesis/QUALITY_RESEARCH.md, 9.8).
static STARTING_VOICES: [PartConfig; VOICE_COUNT] = [
    PartConfig::Map(&[machine(spec::KICK), note(GmDrum::KICK), level(100)]),
    PartConfig::Map(&[
        machine(spec::KICK),
        (spec::KICK_MODEL, PartConfig::Text(spec::HARD)),
        note(GmDrum::KICK_2),
        level(92),
    ]),
    PartConfig::Map(&[machine(spec::SNARE), note(GmDrum::SNARE), level(68)]),
    PartConfig::Map(&[machine(spec::KARPLUS), note(GmDrum::HIGH_CONGA), level(68)]),
    PartConfig::Map(&[
        machine(spec::TOM),
        note(GmDrum::LOW_TOM),
        knobs(LOW_TOM),
        pan(LEFT_TOM_PAN),
        level(88),
    ]),
    PartConfig::Map(&[machine(spec::TOM), note(GmDrum::MID_TOM), knobs(MID_TOM), level(88)]),
    PartConfig::Map(&[
        machine(spec::TOM),
        note(GmDrum::HIGH_TOM),
        knobs(HIGH_TOM),
        pan(RIGHT_TOM_PAN),
        level(88),
    ]),
    PartConfig::Map(&[
        machine(spec::HATS),
        note(GmDrum::CLOSED_HAT),
        knobs(CLOSED_HAT),
        CHOKED,
        level(60),
    ]),
    PartConfig::Map(&[
        machine(spec::HATS),
        note(GmDrum::OPEN_HAT),
        knobs(OPEN_HAT),
        CHOKED,
        level(48),
    ]),
    PartConfig::Map(&[machine(spec::RIM), note(GmDrum::RIM), level(60)]),
    PartConfig::Map(&[machine(spec::CLAP), note(GmDrum::CLAP), level(68)]),
    PartConfig::Map(&[machine(spec::COWBELL), note(GmDrum::COWBELL), level(44)]),
];

/// The voices a kit starts with, as its part's data lists them.
pub fn starting_voices() -> Data {
    PartConfig::List(&STARTING_VOICES).to_data()
}

pub(crate) static KIT: Part = Part {
    name: spec::KIT,
    shown_name: text::MSG_KIT_NAME,
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};

pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: KIT.name,
    part: &KIT,
    build: |_spec, _rate| CompiledOscillators::Silent,
    tuning: untuned,
    editor: settings::EDITOR,
    plays: Polyphony::Kit,
    count: OscillatorCount::None,
    range: Suitability::Kit,
    suggested_range: |_| None,
    register_octaves: |_| 0,
    aliasing: Aliasing::Avoided,
    tracking: Tracking::Exact,
    glide: GlideSupport::Never,
    part_config: Some(&part_config::PART_CONFIG),
    presets: presets::PRESETS,
    pictures: pictures::PLAN,
    gain_decibels: 6.1,
    techniques: no_techniques,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::file_format::MECHADRUM_SOUNDS;

    #[test]
    fn each_voice_starts_on_the_note_of_its_sound() {
        let mut notes = Vec::new();
        for voice in STARTING_VOICES {
            let note = voice.to_data().get(KitVoiceWords::NOTE).and_then(Data::as_i64);
            notes.extend(note);
        }
        assert_eq!(notes, MECHADRUM_SOUNDS);
    }
}
