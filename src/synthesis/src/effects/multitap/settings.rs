// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiTap's settings as an object: its Mode and Sync, how a changed time is reached, its four taps, the tap it feeds
//! back from and how much, its Tone and Low cut, the analog mode's darkness, noise, drive, wow and flutter, and its
//! block's Mix.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::{Line, Row};
use llamatron_core::editing::shown::Shown;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::Word;

use super::{
    constants, text, DARKNESS, DIVISION_WIDTH, DRIVE, FEEDBACK, FEEDBACK_FROM, FLUTTER, LOW_CUT,
    MODE, MULTITAP, NOISE, SYNC, TAP1_DIVISION, TAP1_LEVEL, TAP1_MS, TAP1_ON, TAP2_DIVISION,
    TAP2_LEVEL, TAP2_MS, TAP2_ON, TAP3_DIVISION, TAP3_LEVEL, TAP3_MS, TAP3_ON, TAP4_DIVISION,
    TAP4_LEVEL, TAP4_MS, TAP4_ON, TAP_COUNT, TAP_MS_WIDTH, TIME_CHANGE, TONE, WOW,
};
use crate::constants::spec;
use crate::effects::{effect_tab, MIX};
use crate::settings::{part_data, Chosen, Flag, Listed, Whole, Written};
use crate::Setting;

/// How a tap reaches a changed time: fading from the old to the new, or gliding the head along the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeChange {
    Fade,
    Glide,
}

impl Word for TimeChange {
    const ALL: &'static [TimeChange] = &[TimeChange::Fade, TimeChange::Glide];
    const WORDS: &'static [&'static str] = &[constants::FADE, spec::GLIDE];
}

/// A clean digital delay, or a bucket-brigade device's darker echoes on one clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelayMode {
    Analog,
    Digital,
}

impl Word for DelayMode {
    const ALL: &'static [DelayMode] = &[DelayMode::Analog, DelayMode::Digital];
    const WORDS: &'static [&'static str] = &[spec::ANALOG, spec::DIGITAL];
}

/// One tap: its time as a division of the beat where it is synced and in milliseconds where not, its level, and
/// whether it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TapSettings {
    division: Listed,
    ms: Whole,
    level: Whole,
    on: Flag,
}

/// How many settings a tap has: its division, milliseconds, level and switch.
const SETTINGS_A_TAP: usize = 4;

/// Each tap's settings, by its place.
const TAP_SETTINGS: [[&Setting; SETTINGS_A_TAP]; TAP_COUNT] = [
    [&TAP1_DIVISION, &TAP1_MS, &TAP1_LEVEL, &TAP1_ON],
    [&TAP2_DIVISION, &TAP2_MS, &TAP2_LEVEL, &TAP2_ON],
    [&TAP3_DIVISION, &TAP3_MS, &TAP3_LEVEL, &TAP3_ON],
    [&TAP4_DIVISION, &TAP4_MS, &TAP4_LEVEL, &TAP4_ON],
];

impl TapSettings {
    fn read(settings: [&'static Setting; SETTINGS_A_TAP], data: &Data) -> TapSettings {
        let [division, ms, level, on] = settings;
        TapSettings {
            division: Listed::read(division, data),
            ms: Whole::read(ms, data),
            level: Whole::read(level, data),
            on: Flag::read(on, data),
        }
    }

    /// The word of the division of the beat its time is where it is synced.
    pub fn division(&self) -> &'static str {
        self.division.played()
    }

    pub fn set_division(&mut self, division: Option<&str>) -> Result<(), Refusal> {
        self.division.set(division)
    }

    /// Its time where it is not synced, in milliseconds.
    pub fn ms(&self) -> i64 {
        self.ms.played()
    }

    pub fn set_ms(&mut self, milliseconds: Option<i64>) -> Result<(), Refusal> {
        self.ms.set(milliseconds)
    }

    /// How loud its echo is, in percent.
    pub fn level(&self) -> i64 {
        self.level.played()
    }

    pub fn set_level(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.level.set(percent)
    }

    pub fn on(&self) -> bool {
        self.on.played()
    }

    pub fn set_on(&mut self, on: Option<bool>) {
        self.on.set(on);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiTapEffect {
    sync: Flag,
    taps: [TapSettings; TAP_COUNT],
    time_change: Chosen<TimeChange>,
    feedback_from: Listed,
    low_cut: Whole,
    mode: Chosen<DelayMode>,
    darkness: Whole,
    noise: Whole,
    drive: Whole,
    wow: Whole,
    flutter: Whole,
    feedback: Whole,
    tone: Whole,
    mix: Whole,
}

impl MultiTapEffect {
    /// Whether its taps' times are divisions of the beat.
    pub fn sync(&self) -> bool {
        self.sync.played()
    }

    pub fn set_sync(&mut self, synced: Option<bool>) {
        self.sync.set(synced);
    }

    /// Its taps, the first first.
    pub fn taps(&self) -> &[TapSettings; TAP_COUNT] {
        &self.taps
    }

    pub fn time_change(&self) -> TimeChange {
        self.time_change.played()
    }

    pub fn set_time_change(&mut self, change: Option<TimeChange>) -> Result<(), Refusal> {
        self.time_change.set(change)
    }

    /// The tap it feeds back from, counted from 1.
    pub fn feedback_from(&self) -> &'static str {
        self.feedback_from.played()
    }

    pub fn set_feedback_from(&mut self, tap: Option<&str>) -> Result<(), Refusal> {
        self.feedback_from.set(tap)
    }

    /// Where its low cut takes away what is under it, in hertz.
    pub fn low_cut(&self) -> i64 {
        self.low_cut.played()
    }

    pub fn set_low_cut(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.low_cut.set(hertz)
    }

    pub fn mode(&self) -> DelayMode {
        self.mode.played()
    }

    pub fn set_mode(&mut self, mode: Option<DelayMode>) -> Result<(), Refusal> {
        self.mode.set(mode)
    }

    /// How dark the analog echoes are, in percent.
    pub fn darkness(&self) -> i64 {
        self.darkness.played()
    }

    pub fn set_darkness(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.darkness.set(percent)
    }

    /// How much the analog line hisses, in percent.
    pub fn noise(&self) -> i64 {
        self.noise.played()
    }

    pub fn set_noise(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.noise.set(percent)
    }

    /// How hard the analog line is driven, in percent.
    pub fn drive(&self) -> i64 {
        self.drive.played()
    }

    pub fn set_drive(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.drive.set(percent)
    }

    /// How much the analog clock's slow sway bends the echoes, in percent.
    pub fn wow(&self) -> i64 {
        self.wow.played()
    }

    pub fn set_wow(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.wow.set(percent)
    }

    /// How much the analog clock's fast flutter bends the echoes, in percent.
    pub fn flutter(&self) -> i64 {
        self.flutter.played()
    }

    pub fn set_flutter(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.flutter.set(percent)
    }

    /// How much of the echoes comes round again, in percent.
    pub fn feedback(&self) -> i64 {
        self.feedback.played()
    }

    pub fn set_feedback(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.feedback.set(percent)
    }

    /// Where its echoes darken, in hertz.
    pub fn tone(&self) -> i64 {
        self.tone.played()
    }

    pub fn set_tone(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.tone.set(hertz)
    }

    /// How much of it is mixed in, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }

    fn is_analog(&self) -> bool {
        self.mode() == DelayMode::Analog
    }

    fn is_digital(&self) -> bool {
        !self.is_analog()
    }

    fn is_free(&self) -> bool {
        !self.sync()
    }

    /// The analog mode's settings, in its description's order.
    fn analog(&self) -> Vec<Whole> {
        vec![self.darkness, self.noise, self.drive, self.wow, self.flutter]
    }
}

/// A row shown only while a condition of the delay's holds.
fn shown_when(
    mut row: Row<MultiTapEffect, ()>,
    acts: fn(&MultiTapEffect) -> bool,
) -> Row<MultiTapEffect, ()> {
    row.shown = Shown::when(acts);
    row
}

/// A tap's row drawn as a cell of the tap's line, the tap counted from 0, the cell taking a width of its own where it
/// needs one so that every tap's cells stand in line.
fn in_tap_line(
    mut row: Row<MultiTapEffect, ()>,
    place: usize,
    width: usize,
) -> Row<MultiTapEffect, ()> {
    let (label, short_label) = (text::MSG_EFFECT_TAP_LABEL, text::MSG_TAP_SHOWN_LABEL);
    row.line = Some(Line { label, short_label, place: place + 1, width });
    row
}

/// A tap's rows, written once for every tap, drawn as one line of cells: its switch, its time as a division where
/// synced and in milliseconds where not, and its level.
fn tap_rows(effect: &MultiTapEffect, place: usize) -> Vec<Row<MultiTapEffect, ()>> {
    let tap = &effect.taps[place];
    let on = tap
        .on
        .row(move |o: &MultiTapEffect| &o.taps[place].on, move |o, v| o.taps[place].set_on(v));
    let division = shown_when(
        tap.division.row(
            move |o: &MultiTapEffect| &o.taps[place].division,
            move |o, v| o.taps[place].set_division(v),
        ),
        MultiTapEffect::sync,
    );
    let ms = shown_when(
        tap.ms
            .row(move |o: &MultiTapEffect| &o.taps[place].ms, move |o, v| o.taps[place].set_ms(v)),
        MultiTapEffect::is_free,
    );
    let level = tap.level.row(
        move |o: &MultiTapEffect| &o.taps[place].level,
        move |o, v| o.taps[place].set_level(v),
    );
    let unpadded = 0;
    vec![
        in_tap_line(on, place, unpadded),
        in_tap_line(division, place, DIVISION_WIDTH),
        in_tap_line(ms, place, TAP_MS_WIDTH),
        in_tap_line(level, place, unpadded),
    ]
}

impl Edited for MultiTapEffect {
    fn from_data(data: &Data) -> MultiTapEffect {
        MultiTapEffect {
            sync: Flag::read(&SYNC, data),
            taps: TAP_SETTINGS.map(|settings| TapSettings::read(settings, data)),
            time_change: Chosen::read(&TIME_CHANGE, data),
            feedback_from: Listed::read(&FEEDBACK_FROM, data),
            low_cut: Whole::read(&LOW_CUT, data),
            mode: Chosen::read(&MODE, data),
            darkness: Whole::read(&DARKNESS, data),
            noise: Whole::read(&NOISE, data),
            drive: Whole::read(&DRIVE, data),
            wow: Whole::read(&WOW, data),
            flutter: Whole::read(&FLUTTER, data),
            feedback: Whole::read(&FEEDBACK, data),
            tone: Whole::read(&TONE, data),
            mix: Whole::read_in(&MULTITAP, &MIX, data),
        }
    }

    /// Its data in its description's order: Sync, each tap's division, then milliseconds, then level, then switch,
    /// and the rest.
    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.sync.write(&mut written);
        for tap in &self.taps {
            tap.division.write(&mut written);
        }
        for tap in &self.taps {
            tap.ms.write(&mut written);
        }
        for tap in &self.taps {
            tap.level.write(&mut written);
        }
        for tap in &self.taps {
            tap.on.write(&mut written);
        }
        self.time_change.write(&mut written);
        self.feedback_from.write(&mut written);
        self.low_cut.write(&mut written);
        self.mode.write(&mut written);
        for setting in self.analog() {
            setting.write(&mut written);
        }
        self.feedback.write(&mut written);
        self.tone.write(&mut written);
        self.mix.write(&mut written);
        part_data(constants::NAME, written)
    }

    fn tabs(&self) -> Vec<Tab<MultiTapEffect, ()>> {
        let mut rows = vec![
            self.mode.row(|o: &MultiTapEffect| &o.mode, |o, v| o.set_mode(v)),
            self.sync.row(|o: &MultiTapEffect| &o.sync, |o, v| o.set_sync(v)),
            // The analog device's one clock always glides, so it has no choice of how a time changes.
            shown_when(
                self.time_change
                    .row(|o: &MultiTapEffect| &o.time_change, |o, v| o.set_time_change(v)),
                MultiTapEffect::is_digital,
            ),
        ];
        for place in 0..self.taps.len() {
            rows.extend(tap_rows(self, place));
        }
        rows.extend([
            self.feedback_from
                .row(|o: &MultiTapEffect| &o.feedback_from, |o, v| o.set_feedback_from(v)),
            self.feedback.row(|o: &MultiTapEffect| &o.feedback, |o, v| o.set_feedback(v)),
            self.tone.row(|o: &MultiTapEffect| &o.tone, |o, v| o.set_tone(v)),
            self.low_cut.row(|o: &MultiTapEffect| &o.low_cut, |o, v| o.set_low_cut(v)),
            shown_when(
                self.darkness.row(|o: &MultiTapEffect| &o.darkness, |o, v| o.set_darkness(v)),
                MultiTapEffect::is_analog,
            ),
            shown_when(
                self.noise.row(|o: &MultiTapEffect| &o.noise, |o, v| o.set_noise(v)),
                MultiTapEffect::is_analog,
            ),
            shown_when(
                self.drive.row(|o: &MultiTapEffect| &o.drive, |o, v| o.set_drive(v)),
                MultiTapEffect::is_analog,
            ),
            shown_when(
                self.wow.row(|o: &MultiTapEffect| &o.wow, |o, v| o.set_wow(v)),
                MultiTapEffect::is_analog,
            ),
            shown_when(
                self.flutter.row(|o: &MultiTapEffect| &o.flutter, |o, v| o.set_flutter(v)),
                MultiTapEffect::is_analog,
            ),
            self.mix.row(|o: &MultiTapEffect| &o.mix, |o, v| o.set_mix(v)),
        ]);
        effect_tab(rows)
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn a_multitaps_settings_come_back_from_their_data_with_defaults_left_out() {
        let (dotted_eighth, quiet) = ("1/8d", 20);
        let set = part_of(
            constants::NAME,
            &[
                (constants::TAP2_DIVISION, Data::text(dotted_eighth)),
                (constants::TAP3_LEVEL, Data::whole(quiet)),
                (spec::MODE, Data::text(spec::ANALOG)),
            ],
        );
        a_round_trip_keeps_what_is_set::<MultiTapEffect>(&set);
        let starting = MultiTapEffect::from_data(&part_of(constants::NAME, &[]));
        assert_eq!(starting.to_data(), part_of(constants::NAME, &[]));
    }

    #[test]
    fn a_taps_division_refuses_one_the_beat_does_not_offer() {
        let mut delay = MultiTapEffect::from_data(&part_of(constants::NAME, &[]));
        let (triplet_eighth, no_such) = ("1/8t", "1/7");
        let tap = &mut delay.taps[0];
        assert!(tap.set_division(Some(triplet_eighth)).is_ok());
        assert!(tap.set_division(Some(no_such)).is_err());
        assert_eq!(delay.taps()[0].division(), triplet_eighth);
    }
}
