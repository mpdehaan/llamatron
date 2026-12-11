// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MechaDrum as a kit: twelve voices in place of the oscillators, each a machine of its own with its level and its pan.

pub mod preset;
mod settings;

use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::format::{Format, ReadoutKind};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_midi::drums::GmDrum;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks, synths};

pub use self::settings::{Kit, KitVoiceSettings};
use super::text;
use crate::constants::file_format::KitVoiceWords;
use crate::constants::spec;
use crate::constants::spec::KIT_VOICES;
use crate::{declared, Control, Layout, MatrixOffers, Part, Preset, Setting};

/// A voice's level where it has none of its own, in percent.
pub const DEFAULT_LEVEL: i64 = 100;
/// How far a voice's Pan reaches either way.
pub const MOST_PAN: i64 = 50;
const VOICE_COUNT: usize = 12;
/// The choke group the two hats share.
const HATS_CHOKE: i64 = 1;
const LEFT_TOM_PAN: i64 = -20;
const RIGHT_TOM_PAN: i64 = 20;

/// A voice's name in the kit's list, where it has one of its own.
pub static NAME: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(KitVoiceWords::NAME, labels::MSG_NAME_LABEL, TypedTextKind);
/// How loud a voice is, in percent, stepping by one.
pub static LEVEL: SettingDeclaration<WholeKind> =
    declared::percent(spec::LEVEL, text::MSG_LEVEL, DEFAULT_LEVEL)
        .drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)));
pub static PAN: SettingDeclaration<WholeKind> =
    declared::bounded(KitVoiceWords::PAN, text::MSG_PAN, (-MOST_PAN, MOST_PAN), text::MSG_PAN_UNIT);
/// The note that plays a voice, shown with its name.
pub static NOTE: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    KitVoiceWords::NOTE,
    text::MSG_NOTE,
    WholeKind::between(MIN_MIDI_NUMBER, MAX_MIDI_NUMBER),
)
.shown_as(
    Format::filled(marks::MSG_KEYSWITCH_NOTE, fill::NUMBER)
        .measured(fill::NAME, ReadoutKind::NoteName),
)
.defaulting_to(GmDrum::KICK);

const fn machine(name: &'static str) -> (&'static str, Preset) {
    (spec::MACHINE, Preset::Text(name))
}

const fn note(number: i64) -> (&'static str, Preset) {
    (KitVoiceWords::NOTE, Preset::Whole(number))
}

const fn knobs(numbers: &'static [Preset]) -> (&'static str, Preset) {
    (spec::KNOBS, Preset::List(numbers))
}

const fn pan(amount: i64) -> (&'static str, Preset) {
    (KitVoiceWords::PAN, Preset::Whole(amount))
}

const CHOKED: (&str, Preset) = (spec::CHOKE, Preset::Whole(HATS_CHOKE));

/// The Pitch, Decay, Color, Shape and Sweep of the voices that share a machine.
const CLOSED_HAT: &[Preset] = &[
    Preset::Whole(84),
    Preset::Whole(14),
    Preset::Whole(72),
    Preset::Whole(64),
    Preset::Whole(64),
];
const OPEN_HAT: &[Preset] = &[
    Preset::Whole(80),
    Preset::Whole(84),
    Preset::Whole(72),
    Preset::Whole(64),
    Preset::Whole(64),
];
const LOW_TOM: &[Preset] = &[
    Preset::Whole(36),
    Preset::Whole(64),
    Preset::Whole(40),
    Preset::Whole(64),
    Preset::Whole(40),
];
const MID_TOM: &[Preset] = &[
    Preset::Whole(60),
    Preset::Whole(60),
    Preset::Whole(40),
    Preset::Whole(64),
    Preset::Whole(40),
];
const HIGH_TOM: &[Preset] = &[
    Preset::Whole(84),
    Preset::Whole(56),
    Preset::Whole(40),
    Preset::Whole(64),
    Preset::Whole(40),
];

/// What each voice starts as, in order. Every hit has one peak, so the levels are what balances the kit to the ear
/// (.claude/notes/synthesis/QUALITY_RESEARCH.md, 9.8).
static STARTING_VOICES: [Preset; VOICE_COUNT] = [
    Preset::Map(&[machine(spec::KICK), note(GmDrum::KICK), (spec::LEVEL, Preset::Whole(100))]),
    Preset::Map(&[
        machine(spec::KICK),
        (spec::KICK_MODEL, Preset::Text(spec::HARD)),
        note(GmDrum::KICK_2),
        (spec::LEVEL, Preset::Whole(92)),
    ]),
    Preset::Map(&[machine(spec::SNARE), note(GmDrum::SNARE), (spec::LEVEL, Preset::Whole(68))]),
    Preset::Map(&[
        machine(spec::KARPLUS),
        note(GmDrum::HIGH_CONGA),
        (spec::LEVEL, Preset::Whole(68)),
    ]),
    Preset::Map(&[
        machine(spec::TOM),
        note(GmDrum::LOW_TOM),
        knobs(LOW_TOM),
        pan(LEFT_TOM_PAN),
        (spec::LEVEL, Preset::Whole(88)),
    ]),
    Preset::Map(&[
        machine(spec::TOM),
        note(GmDrum::MID_TOM),
        knobs(MID_TOM),
        (spec::LEVEL, Preset::Whole(88)),
    ]),
    Preset::Map(&[
        machine(spec::TOM),
        note(GmDrum::HIGH_TOM),
        knobs(HIGH_TOM),
        pan(RIGHT_TOM_PAN),
        (spec::LEVEL, Preset::Whole(88)),
    ]),
    Preset::Map(&[
        machine(spec::HATS),
        note(GmDrum::CLOSED_HAT),
        knobs(CLOSED_HAT),
        CHOKED,
        (spec::LEVEL, Preset::Whole(60)),
    ]),
    Preset::Map(&[
        machine(spec::HATS),
        note(GmDrum::OPEN_HAT),
        knobs(OPEN_HAT),
        CHOKED,
        (spec::LEVEL, Preset::Whole(48)),
    ]),
    Preset::Map(&[machine(spec::RIM), note(GmDrum::RIM), (spec::LEVEL, Preset::Whole(60))]),
    Preset::Map(&[machine(spec::CLAP), note(GmDrum::CLAP), (spec::LEVEL, Preset::Whole(68))]),
    Preset::Map(&[machine(spec::COWBELL), note(GmDrum::COWBELL), (spec::LEVEL, Preset::Whole(44))]),
];

pub static VOICES: Setting = Setting::new(
    KIT_VOICES,
    synths::MSG_VOICES_LABEL,
    Control::ByTab,
    Preset::List(&STARTING_VOICES),
);

pub static KIT: Part = Part {
    name: spec::KIT,
    shown_name: text::MSG_KIT_NAME,
    settings: &[&VOICES],
    layout: Layout::Object,
    starts_on: &[],
    offers: MatrixOffers::NOTHING,
    unhooks: &[],
};

#[cfg(test)]
mod tests {
    use llamatron_strings::labels;

    use super::*;
    use crate::constants::file_format::MECHADRUM_SOUNDS;

    #[test]
    fn each_voice_has_a_name_and_starts_on_the_note_of_its_sound() {
        let mut notes = Vec::new();
        for voice in STARTING_VOICES {
            let note = voice.get(KitVoiceWords::NOTE).and_then(Preset::whole);
            notes.extend(note);
        }
        assert_eq!(notes, MECHADRUM_SOUNDS);
        assert_eq!(labels::MSG_KIT_VOICE_NAMES.len(), VOICE_COUNT);
    }
}
