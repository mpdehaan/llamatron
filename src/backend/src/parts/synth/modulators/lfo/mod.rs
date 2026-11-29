// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFO: a cycle of its Shape, free at a Rate across its Speed's span, synced to a division of the beat, or at
//! audio rate following the key at a ratio to the note; its depth fading in after a note, its cycle restarting as its
//! Restart says.

use llamatron_names::file_format::{LFO_RESTARTS, LFO_SHAPES};
use llamatron_names::{spec, words};

use super::ON;
use super::{names, texts};
use crate::parts::synth::speeds as speed;
use crate::parts::{Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting};

pub static SHAPE: Setting = Setting {
    key: spec::SHAPE,
    label: texts::MSG_SHAPE,
    shown: Some(texts::MSG_SHORT_SHAPE),
    control: Control::Choice {
        choices: LFO_SHAPES,
        names: &texts::MSG_SHAPE_NAMES,
    },
    default: Preset::Text(spec::SINE),
    read: Read::AsWritten,
};
pub static SYNC: Setting = Setting {
    key: spec::SYNC,
    label: texts::MSG_SYNC,
    shown: Some(texts::MSG_SHORT_SYNC),
    control: Control::Toggle,
    default: Preset::Flag(false),
    read: Read::AsWritten,
};
pub static SPEED: Setting = Setting {
    key: spec::SPEED,
    label: texts::MSG_SPEED,
    shown: Some(texts::MSG_SHORT_SPEED),
    control: Control::Choice {
        choices: speed::SPEED_NAMES,
        names: &texts::MSG_SPEED_NAMES,
    },
    default: Preset::Text(speed::DEFAULT_SPEED),
    read: Read::AsWritten,
};
pub static DIVISION: Setting = Setting {
    key: spec::DIVISION,
    label: texts::MSG_DIVISION,
    shown: Some(texts::MSG_SHORT_RATE),
    control: Control::Choice {
        choices: speed::DIVISIONS,
        names: &texts::MSG_DIVISION_NAMES,
    },
    default: Preset::Text(speed::DEFAULT_DIVISION),
    read: Read::AsWritten,
};
pub static RATE: Setting = Setting {
    key: spec::RATE_PERCENT,
    label: texts::MSG_RATE,
    shown: Some(texts::MSG_SHORT_RATE),
    control: Control::Rate { speed: spec::SPEED },
    default: Preset::Whole(DEFAULT_RATE_PERCENT),
    read: Read::AsWritten,
};
pub static RATIO: Setting = Setting {
    key: spec::RATIO,
    label: texts::MSG_RATIO,
    shown: Some(texts::MSG_SHORT_RATE),
    control: Control::Choice {
        choices: speed::RATIOS,
        names: &texts::MSG_RATIO_NAMES,
    },
    default: Preset::Text(speed::DEFAULT_RATIO),
    read: Read::AsWritten,
};
pub static KEY: Setting = Setting {
    key: spec::KEY,
    label: texts::MSG_KEY,
    shown: Some(texts::MSG_SHORT_KEY),
    control: Control::Toggle,
    default: Preset::Flag(false),
    read: Read::AsWritten,
};
pub static FADE_IN: Setting = Setting {
    key: spec::FADE_IN,
    label: texts::MSG_FADE_IN,
    shown: Some(texts::MSG_SHORT_FADE_IN),
    control: Control::TimeOrOff {
        highest: 10_000,
        off: texts::MSG_FADE_IN_OFF,
    },
    default: Preset::Whole(0),
    read: Read::Seconds,
};
pub static RESTART: Setting = Setting {
    key: spec::RESTART,
    label: texts::MSG_RESTART,
    shown: Some(texts::MSG_SHORT_RESTART),
    control: Control::Choice {
        choices: LFO_RESTARTS,
        names: &texts::MSG_RESTART_NAMES,
    },
    default: Preset::Text(spec::ON_PLAY),
    read: Read::AsWritten,
};
/// A new LFO's Rate, in percent across its Speed's span.
const DEFAULT_RATE_PERCENT: i64 = 74;

/// Free, the LFO runs at a Speed; synced, at a division of the beat.
const FREE: Condition = Condition::Off(spec::SYNC);
const SYNCED: Condition = Condition::On(spec::SYNC);
/// At audio rate a free LFO may follow the key, running at a ratio to the note in place of its Rate.
const AT_AUDIO_RATE: Condition = Condition::Is(spec::SPEED, words::VERY_HIGH);
const FOLLOWS_THE_KEY: Condition = Condition::All(&[FREE, AT_AUDIO_RATE, Condition::On(spec::KEY)]);
const AT_ITS_RATE: Condition = Condition::All(&[
    FREE,
    Condition::Any(&[
        Condition::IsNot(spec::SPEED, words::VERY_HIGH),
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
