// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFO: a cycle of its Shape, free at a Rate across its Speed's span, synced to a division of the beat, or at
//! audio rate following the key at a ratio to the note; its depth fading in after a note, its cycle restarting as its
//! Restart says.

use llamatron_names::file_format::{LFO_RESTARTS, LFO_SHAPES};
use llamatron_names::{part_values, spec};

use super::{names, texts, ON};
use crate::parts::synth::speeds as speed;
use crate::parts::{Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting};

pub static SHAPE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SHAPE),
    ..Setting::new(
        spec::SHAPE,
        texts::MSG_SHAPE,
        Control::choice(LFO_SHAPES, &texts::MSG_SHAPE_NAMES),
        Preset::Text(spec::SINE),
    )
};
pub static SYNC: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SYNC),
    ..Setting::off(spec::SYNC, texts::MSG_SYNC)
};
pub static SPEED: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SPEED),
    ..Setting::new(
        spec::SPEED,
        texts::MSG_SPEED,
        Control::choice(speed::SPEED_NAMES, &texts::MSG_SPEED_NAMES),
        Preset::Text(speed::DEFAULT_SPEED),
    )
};
pub static DIVISION: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RATE),
    ..Setting::new(
        spec::DIVISION,
        texts::MSG_DIVISION,
        Control::choice(speed::DIVISIONS, &texts::MSG_DIVISION_NAMES),
        Preset::Text(speed::DEFAULT_DIVISION),
    )
};
pub static RATE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RATE),
    ..Setting::new(
        spec::RATE_PERCENT,
        texts::MSG_RATE,
        Control::Rate { speed: spec::SPEED },
        Preset::Whole(DEFAULT_RATE_PERCENT),
    )
};
pub static RATIO: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RATE),
    ..Setting::new(
        spec::RATIO,
        texts::MSG_RATIO,
        Control::choice(speed::RATIOS, &texts::MSG_RATIO_NAMES),
        Preset::Text(speed::DEFAULT_RATIO),
    )
};
pub static KEY: Setting = Setting {
    shown: Some(texts::MSG_SHORT_KEY),
    ..Setting::off(spec::KEY, texts::MSG_KEY)
};
pub static FADE_IN: Setting = Setting {
    shown: Some(texts::MSG_SHORT_FADE_IN),
    read: Read::Seconds,
    ..Setting::new(
        spec::FADE_IN,
        texts::MSG_FADE_IN,
        Control::TimeOrOff {
            highest: 10_000,
            off: texts::MSG_FADE_IN_OFF,
        },
        Preset::Whole(0),
    )
};
pub static RESTART: Setting = Setting {
    shown: Some(texts::MSG_SHORT_RESTART),
    ..Setting::new(
        spec::RESTART,
        texts::MSG_RESTART,
        Control::choice(LFO_RESTARTS, &texts::MSG_RESTART_NAMES),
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
    shown_name: texts::MSG_LFO_NAME,
    settings: &[
        &SHAPE, &SYNC, &SPEED, &DIVISION, &RATE, &RATIO, &KEY, &FADE_IN, &RESTART, &ON,
    ],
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
    offers: Offers {
        sources: &[names::SLOT_ITSELF],
        destinations: &[names::RATE],
    },
    unhooks: &[],
};
