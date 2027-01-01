// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFO's settings as an object: its Shape, whether it is synced, its Speed and Rate free or its Division synced,
//! its Ratio and Key at audio rate, its Fade in and Restart, and its slot's On switch.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_core::units::seconds;

use super::{DIVISION, FADE_IN, KEY, RATE, RATIO, RESTART, SHAPE, SPEED, SYNC};
use crate::constants::spec;
use crate::registry;
use crate::registry::part_heading;
use crate::synth::modulators::{slot_layout, CompiledLfo, DrawnShape, LfoRestart, ON, SHAPES};
use crate::synth::speeds as speed;

impl ClosedSet for LfoRestart {
    const ALL: &'static [LfoRestart] =
        &[LfoRestart::EachNote, LfoRestart::EachScene, LfoRestart::Never];
    const WORDS: &'static [&'static str] = &[spec::EACH_NOTE, spec::EACH_SCENE, spec::NEVER];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LfoModulator {
    settings: Settings,
}

impl LfoModulator {
    /// Whether it runs free, at a Rate across its Speed's span, rather than synced to a division of the beat.
    fn is_free(&self) -> bool {
        !self.get(&SYNC)
    }

    /// Whether it runs free at audio rate, where it may follow the key.
    fn is_free_at_audio_rate(&self) -> bool {
        self.is_free() && self.get(&SPEED) == speed::LfoSpeed::VeryHigh
    }

    /// Whether it follows the key, running at its ratio to the note in place of its Rate.
    fn follows_the_key(&self) -> bool {
        self.is_free_at_audio_rate() && self.get(&KEY)
    }

    /// Whether it runs at its Rate: free and not following the key.
    fn runs_at_its_rate(&self) -> bool {
        self.is_free() && !self.follows_the_key()
    }

    /// The hertz it runs at free: its Rate across its Speed's span.
    pub(crate) fn hertz(&self) -> f64 {
        self.hertz_at(self.get(&RATE))
    }

    /// The hertz a Rate, in percent, gives at its Speed.
    fn hertz_at(&self, percent: i64) -> f64 {
        speed::hertz(self.get(&SPEED).word(), percent as f64)
    }

    /// The shape its Shape names, the first of them where its word is unknown.
    pub(crate) fn shape(&self) -> DrawnShape {
        registry::named(SHAPES, self.get(&SHAPE)).unwrap_or(SHAPES[0].value)
    }

    /// Its settings as its sound reads them.
    pub(crate) fn compiled(&self) -> CompiledLfo {
        CompiledLfo {
            shape: self.shape().shape,
            quarters: self.get(&SYNC).then(|| speed::quarters_in(self.get(&DIVISION))),
            hertz: self.hertz(),
            ratio: self.follows_the_key().then(|| self.get(&RATIO).to_float()),
            fade: seconds(self.get(&FADE_IN)),
            restart: self.get(&RESTART),
        }
    }
}

impl HasSettings for LfoModulator {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for LfoModulator {
    fn of(settings: Settings) -> LfoModulator {
        LfoModulator { settings }
    }

    fn layout() -> ObjectLayout<LfoModulator> {
        slot_layout(vec![
            ObjectSetting::of(&SHAPE),
            ObjectSetting::of(&SYNC),
            ObjectSetting::of(&SPEED).when(LfoModulator::is_free),
            // It runs at a length of the beat when synced, at a ratio to the note when following the key, and at a Rate
            // across the Speed otherwise.
            ObjectSetting::of(&DIVISION).when(|lfo: &LfoModulator| lfo.get(&SYNC)),
            ObjectSetting::of(&RATE)
                .heard_by(|lfo: &LfoModulator, _, percent| lfo.hertz_at(percent))
                .when(LfoModulator::runs_at_its_rate),
            ObjectSetting::of(&RATIO).when(LfoModulator::follows_the_key),
            ObjectSetting::of(&KEY).when(LfoModulator::is_free_at_audio_rate),
            ObjectSetting::of(&FADE_IN),
            ObjectSetting::of(&RESTART),
            ObjectSetting::of(&ON),
        ])
        .with_first(&[SHAPE.id(), SPEED.id(), RESTART.id(), FADE_IN.id()])
        .with_last(&[KEY.id(), SYNC.id(), ON.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::LFO)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::edited::SavedObject;

    use super::*;
    use crate::synth::testing::part_of;

    #[test]
    fn an_lfo_follows_the_key_only_at_audio_rate() {
        let mut lfo = LfoModulator::from_data(&part_of(spec::LFO, &[]));
        assert!(lfo.set(&KEY, Some(true)).is_ok());
        assert!(lfo.compiled().ratio.is_none(), "at a slow speed it keeps its Rate");
        assert!(lfo.set(&SPEED, Some(speed::LfoSpeed::VeryHigh)).is_ok());
        assert!(lfo.compiled().ratio.is_some(), "at audio rate it runs at its ratio");
    }
}
