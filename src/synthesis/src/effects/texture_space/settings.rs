// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Texture Space's settings as an object, in two columns: its Decay (free, or its swell synced to the beat), Sync, Size,
//! Pre-delay, Damping, the Low and High levels, Motion and Pace; then Shimmer and its Interval, Hold, Kill and its
//! block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{
    constants, text, DAMPING, DECAY, HIGH, HOLD, INTERVAL, KILL, LOW, MIX, MOTION, PACE, PRE_DELAY,
    SHIMMER, SIZE, SYNC, SYNCED_DECAY,
};
use crate::constants::tabs;
use crate::registry::part_heading;

/// What the shimmer moves each pass of the tail by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShimmerInterval {
    OctaveDown,
    FifthUp,
    OctaveUp,
    TwoOctavesUp,
}

impl ClosedSet for ShimmerInterval {
    const ALL: &'static [ShimmerInterval] = &[
        ShimmerInterval::OctaveDown,
        ShimmerInterval::FifthUp,
        ShimmerInterval::OctaveUp,
        ShimmerInterval::TwoOctavesUp,
    ];
    const WORDS: &'static [&'static str] = &[
        constants::OCTAVE_DOWN,
        constants::FIFTH_UP,
        constants::OCTAVE_UP,
        constants::TWO_OCTAVES_UP,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextureSpaceEffect {
    settings: Settings,
}

impl TextureSpaceEffect {
    fn is_synced(&self) -> bool {
        self.get(&SYNC)
    }

    fn is_free(&self) -> bool {
        !self.is_synced()
    }

    /// The Decay as it stands: the synced one's value while Sync is on, else the free one's.
    pub(crate) fn decay(&self) -> i64 {
        if self.is_synced() {
            self.get(&SYNCED_DECAY)
        } else {
            self.get(&DECAY)
        }
    }
}

impl HasSettings for TextureSpaceEffect {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for TextureSpaceEffect {
    fn of(settings: Settings) -> TextureSpaceEffect {
        TextureSpaceEffect { settings }
    }

    fn layout() -> ObjectLayout<TextureSpaceEffect> {
        let entries = vec![
            ObjectSetting::of(&DECAY).when(TextureSpaceEffect::is_free),
            ObjectSetting::of(&SYNCED_DECAY).when(TextureSpaceEffect::is_synced),
            ObjectSetting::of(&SYNC),
            ObjectSetting::of(&SIZE),
            ObjectSetting::of(&PRE_DELAY),
            ObjectSetting::of(&DAMPING),
            ObjectSetting::of(&LOW),
            ObjectSetting::of(&HIGH),
            ObjectSetting::of(&MOTION),
            ObjectSetting::of(&PACE),
            ObjectSetting::of(&SHIMMER),
            ObjectSetting::of(&INTERVAL),
            ObjectSetting::of(&HOLD),
            ObjectSetting::of(&KILL),
            ObjectSetting::of(&MIX),
        ];
        // Motion's Pace and Shimmer's Interval stay under the gauges they belong to.
        let shimmer = vec![SHIMMER.id(), INTERVAL.id(), MIX.id(), HOLD.id(), KILL.id()];
        let space =
            entries.iter().map(ObjectSetting::id).filter(|id| !shimmer.contains(id)).collect();
        let tab = SettingsTab::new(tabs::FX, vec![(text::MSG_SHIMMER_HEADING, shimmer)])
            .with_first_column_of_place(space);
        ObjectLayout::filed(entries).with_tab(tab).with_last(&[SYNC.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}
