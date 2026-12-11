// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFO's settings as an object: its Shape, whether it is synced, its Speed and Rate free or its Division synced,
//! its Ratio and Key at audio rate, its Fade in and Restart, and its slot's On switch.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::shown::Visibility;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::{DIVISION, FADE_IN, KEY, RATE, RATIO, RESTART, SHAPE, SPEED, SYNC};
use crate::constants::spec;
use crate::registry;
use crate::settings::{part_data, Chosen, Flag, Listed, Whole, Written};
use crate::synth::modulators::{slot_tab, CompiledLfo, LfoRestart, LfoShape, ON, SHAPES};
use crate::synth::speeds as speed;

impl ClosedSet for LfoRestart {
    const ALL: &'static [LfoRestart] =
        &[LfoRestart::OnPlay, LfoRestart::EachNote, LfoRestart::EachScene, LfoRestart::Never];
    const WORDS: &'static [&'static str] =
        &[spec::ON_PLAY, spec::EACH_NOTE, spec::EACH_SCENE, spec::NEVER];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LfoModulator {
    shape: Listed,
    sync: Flag,
    speed: Listed,
    division: Listed,
    rate: Whole,
    ratio: Listed,
    key: Flag,
    fade_in: Whole,
    restart: Chosen<LfoRestart>,
    on: Flag,
}

impl LfoModulator {
    /// The word of its Shape.
    pub fn shape(&self) -> &'static str {
        self.shape.played()
    }

    pub fn set_shape(&mut self, shape: Option<&str>) -> Result<(), Refusal> {
        self.shape.set(shape)
    }

    /// Whether its cycle is a division of the beat.
    pub fn sync(&self) -> bool {
        self.sync.played()
    }

    pub fn set_sync(&mut self, synced: Option<bool>) {
        self.sync.set(synced);
    }

    /// The word of the Speed whose span its Rate sweeps.
    pub fn speed(&self) -> &'static str {
        self.speed.played()
    }

    pub fn set_speed(&mut self, speed: Option<&str>) -> Result<(), Refusal> {
        self.speed.set(speed)
    }

    /// The word of the division of the beat a synced cycle lasts.
    pub fn division(&self) -> &'static str {
        self.division.played()
    }

    pub fn set_division(&mut self, division: Option<&str>) -> Result<(), Refusal> {
        self.division.set(division)
    }

    /// Its Rate, in percent across its Speed's span.
    pub fn rate(&self) -> i64 {
        self.rate.played()
    }

    pub fn set_rate(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.rate.set(percent)
    }

    /// The word of the ratio to the note it runs at where it follows the key.
    pub fn ratio(&self) -> &'static str {
        self.ratio.played()
    }

    pub fn set_ratio(&mut self, ratio: Option<&str>) -> Result<(), Refusal> {
        self.ratio.set(ratio)
    }

    /// Whether, at audio rate, it follows the key.
    pub fn key(&self) -> bool {
        self.key.played()
    }

    pub fn set_key(&mut self, follows: Option<bool>) {
        self.key.set(follows);
    }

    /// How long its depth takes to rise after a note, in milliseconds; 0 for no fade.
    pub fn fade_in(&self) -> i64 {
        self.fade_in.played()
    }

    pub fn set_fade_in(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.fade_in.set(milliseconds)
    }

    pub fn restart(&self) -> LfoRestart {
        self.restart.played()
    }

    pub fn set_restart(&mut self, restart: Option<LfoRestart>) -> Result<(), Refusal> {
        self.restart.set(restart)
    }

    /// Whether its slot is on.
    pub fn on(&self) -> bool {
        self.on.played()
    }

    pub fn set_on(&mut self, on: Option<bool>) {
        self.on.set(on);
    }

    /// Whether it runs free at audio rate, where it may follow the key.
    fn is_free_at_audio_rate(&self) -> bool {
        !self.sync() && self.speed() == speed::AUDIO_SPEED
    }

    /// Whether it follows the key, running at its ratio to the note in place of its Rate.
    fn follows_the_key(&self) -> bool {
        self.is_free_at_audio_rate() && self.key()
    }

    /// The hertz it runs at free: its Rate across its Speed's span.
    pub fn hertz(&self) -> f64 {
        speed::hertz(self.speed(), self.rate.as_read())
    }

    /// Its settings as its sound reads them.
    pub fn settings(&self) -> CompiledLfo {
        CompiledLfo {
            shape: registry::named(SHAPES, self.shape()).unwrap_or(LfoShape::Sine),
            quarters: self.sync().then(|| speed::quarters_of(self.division())),
            hertz: self.hertz(),
            ratio: self.follows_the_key().then(|| speed::ratio_multiple(self.ratio())),
            fade: self.fade_in.as_read(),
            restart: self.restart(),
        }
    }

    /// Its Rate's row, showing beside the percent the hertz it gives at its Speed.
    fn rate_row(&self) -> SettingRow<LfoModulator, ()> {
        let mut row = self.rate.row(|o: &LfoModulator| &o.rate, |o, v| o.set_rate(v));
        row.measured = Some(Box::new(LfoModulator::hertz));
        // The Rate's place holds a length of the beat when synced, a ratio to the note when following the key, and a
        // Rate across the Speed otherwise.
        row.shown = Visibility::when(|o: &LfoModulator| !o.sync() && !o.follows_the_key());
        row
    }
}

impl SavedObject for LfoModulator {
    fn from_data(data: &Data) -> LfoModulator {
        LfoModulator {
            shape: Listed::read(&SHAPE, data),
            sync: Flag::read(&SYNC, data),
            speed: Listed::read(&SPEED, data),
            division: Listed::read(&DIVISION, data),
            rate: Whole::read(&RATE, data),
            ratio: Listed::read(&RATIO, data),
            key: Flag::read(&KEY, data),
            fade_in: Whole::read(&FADE_IN, data),
            restart: Chosen::read(&RESTART, data),
            on: Flag::read(&ON, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.shape.write(&mut written);
        self.sync.write(&mut written);
        self.speed.write(&mut written);
        self.division.write(&mut written);
        self.rate.write(&mut written);
        self.ratio.write(&mut written);
        self.key.write(&mut written);
        self.fade_in.write(&mut written);
        self.restart.write(&mut written);
        self.on.write(&mut written);
        part_data(spec::LFO, written)
    }

    fn tabs(&self) -> Vec<Tab<LfoModulator, ()>> {
        let mut speed = self.speed.row(|o: &LfoModulator| &o.speed, |o, v| o.set_speed(v));
        speed.shown = Visibility::when(|o: &LfoModulator| !o.sync());
        let mut division =
            self.division.row(|o: &LfoModulator| &o.division, |o, v| o.set_division(v));
        division.shown = Visibility::when(LfoModulator::sync);
        let mut ratio = self.ratio.row(|o: &LfoModulator| &o.ratio, |o, v| o.set_ratio(v));
        ratio.shown = Visibility::when(LfoModulator::follows_the_key);
        let mut key = self.key.row(|o: &LfoModulator| &o.key, |o, v| o.set_key(v));
        key.shown = Visibility::when(LfoModulator::is_free_at_audio_rate);
        slot_tab(vec![
            self.shape.row(|o: &LfoModulator| &o.shape, |o, v| o.set_shape(v)),
            self.sync.row(|o: &LfoModulator| &o.sync, |o, v| o.set_sync(v)),
            speed,
            division,
            self.rate_row(),
            ratio,
            key,
            self.fade_in.row(|o: &LfoModulator| &o.fade_in, |o, v| o.set_fade_in(v)),
            self.restart.row(|o: &LfoModulator| &o.restart, |o, v| o.set_restart(v)),
            // The switch stands last, under the settings it turns on.
            self.on.row(|o: &LfoModulator| &o.on, |o, v| o.set_on(v)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn an_lfos_settings_come_back_from_their_data_with_defaults_left_out() {
        let (quick, slow_fade) = (90, 2000);
        let set = part_of(
            spec::LFO,
            &[
                (spec::SHAPE, Data::text(spec::SQUARE)),
                (spec::RATE_PERCENT, Data::whole(quick)),
                (spec::FADE_IN, Data::whole(slow_fade)),
                (spec::RESTART, Data::text(spec::EACH_NOTE)),
            ],
        );
        a_round_trip_keeps_what_is_set::<LfoModulator>(&set);
        let starting = LfoModulator::from_data(&part_of(spec::LFO, &[]));
        assert_eq!(starting.to_data(), part_of(spec::LFO, &[]));
    }

    #[test]
    fn an_lfo_refuses_a_division_it_does_not_offer_and_follows_the_key_only_at_audio_rate() {
        let mut lfo = LfoModulator::from_data(&part_of(spec::LFO, &[]));
        let no_such_division = "1/5";
        assert!(lfo.set_division(Some(no_such_division)).is_err());
        lfo.set_key(Some(true));
        assert!(lfo.settings().ratio.is_none(), "at a slow speed it keeps its Rate");
        assert!(lfo.set_speed(Some(speed::AUDIO_SPEED)).is_ok());
        assert!(lfo.settings().ratio.is_some(), "at audio rate it runs at its ratio");
    }
}
