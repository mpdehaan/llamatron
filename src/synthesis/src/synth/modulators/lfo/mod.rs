// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFO: a cycle of its Shape, free at a Rate across its Speed's span, synced to a division of the beat, or at
//! audio rate following the key at a ratio to the note; its depth fading in after a note, its cycle restarting as its
//! Restart says.

mod settings;

pub use self::settings::LfoModulator;
use super::{constants, text, ON};
use crate::constants::file_format::{LFO_RESTARTS, LFO_SHAPES};
use crate::constants::spec;
use crate::synth::constants::part_values;
use crate::synth::speeds as speed;
use crate::{Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting};

pub static SHAPE: Setting = Setting {
    shown: Some(text::MSG_SHORT_SHAPE),
    ..Setting::new(
        spec::SHAPE,
        text::MSG_SHAPE,
        Control::choice(LFO_SHAPES, &text::MSG_SHAPE_NAMES),
        Preset::Text(spec::SINE),
    )
};
pub static SYNC: Setting =
    Setting { shown: Some(text::MSG_SHORT_SYNC), ..Setting::off(spec::SYNC, text::MSG_SYNC) };
pub static SPEED: Setting = Setting {
    shown: Some(text::MSG_SHORT_SPEED),
    ..Setting::new(
        spec::SPEED,
        text::MSG_SPEED,
        Control::choice(speed::SPEED_NAMES, &text::MSG_SPEED_NAMES),
        Preset::Text(speed::DEFAULT_SPEED),
    )
};
pub static DIVISION: Setting = Setting {
    shown: Some(text::MSG_SHORT_RATE),
    ..Setting::new(
        spec::DIVISION,
        text::MSG_DIVISION,
        Control::choice(speed::DIVISIONS, &text::MSG_DIVISION_NAMES),
        Preset::Text(speed::DEFAULT_DIVISION),
    )
};
pub static RATE: Setting = Setting {
    shown: Some(text::MSG_SHORT_RATE),
    ..Setting::new(
        spec::RATE_PERCENT,
        text::MSG_RATE,
        Control::Rate { speed: spec::SPEED },
        Preset::Whole(DEFAULT_RATE_PERCENT),
    )
};
pub static RATIO: Setting = Setting {
    shown: Some(text::MSG_SHORT_RATE),
    ..Setting::new(
        spec::RATIO,
        text::MSG_RATIO,
        Control::choice(speed::RATIOS, &text::MSG_RATIO_NAMES),
        Preset::Text(speed::DEFAULT_RATIO),
    )
};
pub static KEY: Setting =
    Setting { shown: Some(text::MSG_SHORT_KEY), ..Setting::off(spec::KEY, text::MSG_KEY) };
pub static FADE_IN: Setting = Setting {
    shown: Some(text::MSG_SHORT_FADE_IN),
    read: Read::Seconds,
    ..Setting::new(
        spec::FADE_IN,
        text::MSG_FADE_IN,
        Control::TimeOrOff { highest: 10_000, off: text::MSG_FADE_IN_OFF },
        Preset::Whole(0),
    )
};
pub static RESTART: Setting = Setting {
    shown: Some(text::MSG_SHORT_RESTART),
    ..Setting::new(
        spec::RESTART,
        text::MSG_RESTART,
        Control::choice(LFO_RESTARTS, &text::MSG_RESTART_NAMES),
        Preset::Text(spec::ON_PLAY),
    )
};
/// A new LFO's Rate, in percent across its Speed's span.
const DEFAULT_RATE_PERCENT: i64 = 74;

/// Free, the LFO runs at a Speed; synced, at a division of the beat.
const FREE: Condition = Condition::Off(spec::SYNC);
const SYNCED: Condition = Condition::On(spec::SYNC);
/// At audio rate a free LFO may follow the key, running at a ratio to the note in place of its Rate.
const AT_AUDIO_RATE: Condition = Condition::Is(spec::SPEED, part_values::VERY_HIGH);
const FOLLOWS_THE_KEY: Condition = Condition::All(&[FREE, AT_AUDIO_RATE, Condition::On(spec::KEY)]);
const AT_ITS_RATE: Condition = Condition::All(&[
    FREE,
    Condition::Any(&[
        Condition::IsNot(spec::SPEED, part_values::VERY_HIGH),
        Condition::Off(spec::KEY),
    ]),
]);

pub static LFO: Part = Part {
    name: spec::LFO,
    shown_name: text::MSG_LFO_NAME,
    settings: &[&SHAPE, &SYNC, &SPEED, &DIVISION, &RATE, &RATIO, &KEY, &FADE_IN, &RESTART, &ON],
    layout: Layout::Items(&[
        LayoutItem::Setting(&SHAPE),
        LayoutItem::Setting(&SYNC),
        LayoutItem::When(FREE, &SPEED),
        // The Rate's place holds a length of the beat when synced, a ratio to the note when following the key, and
        // a Rate across the Speed otherwise.
        LayoutItem::When(SYNCED, &DIVISION),
        LayoutItem::When(AT_ITS_RATE, &RATE),
        LayoutItem::When(FOLLOWS_THE_KEY, &RATIO),
        LayoutItem::When(Condition::All(&[FREE, AT_AUDIO_RATE]), &KEY),
        LayoutItem::Setting(&FADE_IN),
        LayoutItem::Setting(&RESTART),
        // The switch stands last, under the settings it turns on.
        LayoutItem::Setting(&ON),
    ]),
    starts_on: &[],
    changes: &[],
    // The LFO's value to read, and its rate to move.
    offers: Offers { sources: &[constants::SLOT_ITSELF], destinations: &[constants::RATE] },
    unhooks: &[],
};
