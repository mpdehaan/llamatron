// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's settings as an object, and its modes: each mode one table of the settings it shows and reads, its
//! strings, pickups and circuit, so that the columns, the sound and the fretting hand follow the mode.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::board::BoardFeel;
use super::electric::{PickupCircuit, PickupPlaces};
use super::fingering::{FrettingHand, OpenTuning};
use super::strings::StringPhysics;
use super::touches::{GuitarHands, GuitarTechnique, TechniqueSlots};
use super::{
    bass, constants as words, electric, text, ALWAYS_PALM_MUTE, BASS_PLAYED_WITH, BASS_STRINGS,
    BASS_TUNING, BEND_AMOUNT, BEND_TIME, BODY, FRETLESS, HARDNESS, LET_RING, MODE, MWAH,
    PALM_MUTE_DEPTH, PICKUPS, PICKUP_TYPE, PICK_POSITION, PLAYED_WITH, POSITION, STRINGS, TONE,
    TUNING,
};
use crate::constants::tabs;
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};
use crate::FULL_PERCENT;

/// Millimeters in a meter.
const MILLIMETERS: f64 = 1_000.0;

/// What the Guitar is: an electric guitar, or an electric bass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GuitarMode {
    Electric,
    Bass,
}

impl ClosedSet for GuitarMode {
    const ALL: &'static [GuitarMode] = &[GuitarMode::Bass, GuitarMode::Electric];
    const WORDS: &'static [&'static str] = &[words::BASS, words::ELECTRIC];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl GuitarMode {
    /// Its table.
    pub(crate) fn table(self) -> &'static ModeTable {
        match self {
            GuitarMode::Electric => &electric::ELECTRIC_GUITAR,
            GuitarMode::Bass => &bass::BASS,
        }
    }
}

/// One mode of the Guitar: the heading of its first column; its techniques in the order of the keyswitch slots that
/// choose them; the settings that choose how it is played and its tuning; how far a pluck pulls its strings, as a
/// multiple of a guitar's; whether Fretless takes its frets away; its strings, each string's pickups and the pickups'
/// circuit as its settings build them; and the settings of its own, shown only in this mode.
pub(crate) struct ModeTable {
    pub(crate) heading: &'static str,
    pub(crate) techniques: &'static [GuitarTechnique],
    pub(crate) played_with: &'static Setting<ChoiceKind<PlayedWith, NamedWords>>,
    pub(crate) tuning: &'static Setting<ChoiceKind<OpenTuning, NamedWords>>,
    pub(crate) pull: f64,
    pub(crate) can_be_fretless: bool,
    pub(crate) strung: fn(&GuitarOscillators) -> Vec<StringPhysics>,
    pub(crate) pickups: fn(&GuitarOscillators, usize, usize) -> PickupPlaces,
    pub(crate) circuit: fn(&GuitarOscillators, f64) -> PickupCircuit,
    pub(crate) own: &'static [SettingId],
}

/// What sets the strings moving: a plectrum, fingers, a tapping finger, a slapping thumb and popping finger, or a
/// thumb with the palm resting on the strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlayedWith {
    Plectrum,
    Fingers,
    Tapping,
    Slap,
    MutedThumb,
}

impl ClosedSet for PlayedWith {
    const ALL: &'static [PlayedWith] = &[
        PlayedWith::Plectrum,
        PlayedWith::Fingers,
        PlayedWith::Tapping,
        PlayedWith::Slap,
        PlayedWith::MutedThumb,
    ];
    const WORDS: &'static [&'static str] =
        &[words::PLECTRUM, words::FINGERS, words::TAPPING, words::SLAP, words::MUTED_THUMB];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GuitarOscillators {
    settings: Settings,
}

impl GuitarOscillators {
    /// A percent setting's value as a share from 0 to 1.
    pub(super) fn share_of(&self, setting: &Setting<WholeKind>) -> f64 {
        (self.get(setting) as f64 / FULL_PERCENT as f64).clamp(0.0, 1.0)
    }

    /// The table of its mode.
    pub(crate) fn table(&self) -> &'static ModeTable {
        self.get(&MODE).table()
    }

    /// Whether its mode shows a setting: one every mode has, or one of the mode's own.
    fn shows(&self, setting: SettingId) -> bool {
        let is_own = |mode: &GuitarMode| mode.table().own.contains(&setting);
        !GuitarMode::ALL.iter().any(is_own) || self.table().own.contains(&setting)
    }

    /// Whether it shows Mwah: a fretless bass.
    fn shows_mwah(&self) -> bool {
        self.shows(MWAH.id()) && self.get(&FRETLESS)
    }

    /// The tuning its mode reads.
    pub(crate) fn tuning(&self) -> OpenTuning {
        self.get(self.table().tuning)
    }

    /// The fretting hand its Fingering column sets, which places hand-written notes.
    pub(crate) fn fretting_hand(&self) -> FrettingHand {
        FrettingHand {
            tuning: self.tuning(),
            capo: 0,
            position: self.get(&POSITION),
            techniques: TechniqueSlots::new(self.table().techniques),
        }
    }

    /// The hands that play its strings, as its mode's settings set them.
    pub(crate) fn hands(&self) -> GuitarHands {
        let table = self.table();
        let is_fretless = table.can_be_fretless && self.get(&FRETLESS);
        let mwah = self.get(&MWAH) as f64 / FULL_PERCENT as f64;
        GuitarHands {
            played_with: self.get(table.played_with),
            pick_position: self.get(&PICK_POSITION) as f64 / MILLIMETERS,
            hardness: self.share_of(&HARDNESS),
            palm_mute_depth: self.share_of(&PALM_MUTE_DEPTH),
            pull: table.pull,
            strings: (table.strung)(self).len(),
            fretless: is_fretless.then(|| BoardFeel::from_mwah(mwah)),
            techniques: TechniqueSlots::new(table.techniques),
            always_palm_mute: self.get(&ALWAYS_PALM_MUTE),
        }
    }
}

impl HasSettings for GuitarOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for GuitarOscillators {
    fn of(settings: Settings) -> GuitarOscillators {
        GuitarOscillators { settings }
    }

    /// Three columns: the instrument and how it is played, under its mode's heading, its pickups and tone, and the
    /// fretting hand; each setting a mode has of its own shown only in that mode.
    fn layout() -> ObjectLayout<GuitarOscillators> {
        let guitar: Vec<ObjectSetting<GuitarOscillators>> = vec![
            ObjectSetting::of(&MODE),
            ObjectSetting::of(&PLAYED_WITH).when(|guitar| guitar.shows(PLAYED_WITH.id())),
            ObjectSetting::of(&BASS_PLAYED_WITH).when(|bass| bass.shows(BASS_PLAYED_WITH.id())),
            ObjectSetting::of(&PICK_POSITION),
            ObjectSetting::of(&HARDNESS),
            ObjectSetting::of(&STRINGS).when(|guitar| guitar.shows(STRINGS.id())),
            ObjectSetting::of(&BASS_STRINGS).when(|bass| bass.shows(BASS_STRINGS.id())),
            ObjectSetting::of(&FRETLESS).when(|bass| bass.shows(FRETLESS.id())),
            ObjectSetting::of(&MWAH).when(GuitarOscillators::shows_mwah),
            ObjectSetting::of(&PALM_MUTE_DEPTH),
            ObjectSetting::of(&ALWAYS_PALM_MUTE),
            ObjectSetting::of(&LET_RING),
            ObjectSetting::of(&BEND_AMOUNT),
            ObjectSetting::of(&BEND_TIME),
        ];
        let electric: Vec<ObjectSetting<GuitarOscillators>> = vec![
            ObjectSetting::of(&PICKUPS).when(|guitar| guitar.shows(PICKUPS.id())),
            ObjectSetting::of(&PICKUP_TYPE).when(|guitar| guitar.shows(PICKUP_TYPE.id())),
            ObjectSetting::of(&TONE),
            ObjectSetting::of(&BODY).when(|guitar| guitar.shows(BODY.id())),
        ];
        let fingering: Vec<ObjectSetting<GuitarOscillators>> = vec![
            ObjectSetting::of(&TUNING).when(|guitar| guitar.shows(TUNING.id())),
            ObjectSetting::of(&BASS_TUNING).when(|bass| bass.shows(BASS_TUNING.id())),
            ObjectSetting::of(&POSITION),
        ];
        let played = [MODE.id(), PLAYED_WITH.id(), BASS_PLAYED_WITH.id()];
        let made_of = [STRINGS.id(), BASS_STRINGS.id(), PICKUPS.id(), PICKUP_TYPE.id(), BODY.id()];
        ObjectLayout::columns(
            tabs::OSCILLATORS,
            vec![
                (text::MSG_GUITAR_HEADING, guitar),
                (text::MSG_ELECTRIC_HEADING, electric),
                (text::MSG_FINGERING_HEADING, fingering),
            ],
        )
        .with_first(&[&played[..], &made_of[..]].concat())
        .with_last(&[FRETLESS.id(), ALWAYS_PALM_MUTE.id(), LET_RING.id()])
        .with_heading_by(text::MSG_GUITAR_HEADING, |guitar, _| guitar.table().heading)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(words::NAME)
    }
}

impl OscillatorSettings for GuitarOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        CompiledOscillators::Guitar(Box::new(super::GuitarSound::compiled(self, rate)))
    }
}
