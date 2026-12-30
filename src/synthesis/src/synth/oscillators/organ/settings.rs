// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Organ's settings as an object: its nine drawbars, its percussion, and its tone: Key Click, Leakage, Wheel Age
//! and the vibrato scanner.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{
    constants, text, DECAY, DRAWBARS, HARMONIC, KEY_CLICK, LEAKAGE, PERCUSSION, VIBRATO, VOLUME,
    WHEEL_AGE,
};
use crate::constants::tabs;
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};
use crate::FULL_PERCENT;

/// Whether the percussion sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Percussion {
    Off,
    On,
}

impl ClosedSet for Percussion {
    const ALL: &'static [Percussion] = &[Percussion::Off, Percussion::On];
    const WORDS: &'static [&'static str] = &[constants::OFF, constants::ON];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The harmonic the percussion strikes: the key's octave or its twelfth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PercussionHarmonic {
    Second,
    Third,
}

impl ClosedSet for PercussionHarmonic {
    const ALL: &'static [PercussionHarmonic] =
        &[PercussionHarmonic::Second, PercussionHarmonic::Third];
    const WORDS: &'static [&'static str] = &[constants::SECOND, constants::THIRD];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// How fast the percussion dies away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PercussionDecay {
    Fast,
    Slow,
}

impl ClosedSet for PercussionDecay {
    const ALL: &'static [PercussionDecay] = &[PercussionDecay::Fast, PercussionDecay::Slow];
    const WORDS: &'static [&'static str] = &[constants::FAST, constants::SLOW];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// How loud the percussion strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PercussionVolume {
    Normal,
    Soft,
}

impl ClosedSet for PercussionVolume {
    const ALL: &'static [PercussionVolume] = &[PercussionVolume::Normal, PercussionVolume::Soft];
    const WORDS: &'static [&'static str] = &[constants::NORMAL, constants::SOFT];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The vibrato scanner: off, three depths of vibrato, or each of them mixed with the sound unmoved, a chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scanner {
    Off,
    V1,
    V2,
    V3,
    C1,
    C2,
    C3,
}

impl ClosedSet for Scanner {
    const ALL: &'static [Scanner] = &[
        Scanner::Off,
        Scanner::V1,
        Scanner::V2,
        Scanner::V3,
        Scanner::C1,
        Scanner::C2,
        Scanner::C3,
    ];
    const WORDS: &'static [&'static str] = &[
        constants::OFF,
        constants::V1,
        constants::V2,
        constants::V3,
        constants::C1,
        constants::C2,
        constants::C3,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OrganOscillators {
    settings: Settings,
}

impl OrganOscillators {
    /// A percent setting's value as a share from 0 to 1.
    pub(super) fn share_of(&self, setting: &Setting<WholeKind>) -> f64 {
        (self.get(setting) as f64 / FULL_PERCENT as f64).clamp(0.0, 1.0)
    }
}

impl HasSettings for OrganOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for OrganOscillators {
    fn of(settings: Settings) -> OrganOscillators {
        OrganOscillators { settings }
    }

    /// The nine drawbars are under no heading of their own: a panel's column is nine rows high, and under a heading the
    /// last would be in the next column.
    fn layout() -> ObjectLayout<OrganOscillators> {
        let mut entries: Vec<_> = DRAWBARS.iter().map(ObjectSetting::of).collect();
        entries.extend([
            ObjectSetting::of(&PERCUSSION),
            ObjectSetting::of(&HARMONIC),
            ObjectSetting::of(&DECAY),
            ObjectSetting::of(&VOLUME),
            ObjectSetting::of(&KEY_CLICK),
            ObjectSetting::of(&LEAKAGE),
            ObjectSetting::of(&WHEEL_AGE),
            ObjectSetting::of(&VIBRATO),
        ]);
        let drawbars = DRAWBARS.iter().map(Setting::id).collect();
        let percussion = vec![PERCUSSION.id(), HARMONIC.id(), DECAY.id(), VOLUME.id()];
        let tone = vec![VIBRATO.id(), KEY_CLICK.id(), LEAKAGE.id(), WHEEL_AGE.id()];
        let columns =
            vec![(text::MSG_PERCUSSION_HEADING, percussion), (text::MSG_TONE_HEADING, tone)];
        let tab = SettingsTab::new(tabs::OSCILLATORS, columns).with_first_column_of_place(drawbars);
        ObjectLayout::filed(entries).with_tab(tab)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}

impl OscillatorSettings for OrganOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        CompiledOscillators::Organ(Box::new(super::Organ::compiled(self, rate)))
    }
}
