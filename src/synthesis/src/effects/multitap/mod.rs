// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiTap: four echoes, each its own time, synced to the beat or in milliseconds, level and switch, fed back from a
//! tap, and an analog mode with the darkness, noise, drive, wow and flutter of a bucket-brigade line. Its tab is drawn
//! by a layout of its own, a row a tap; its echoes start mixed in under the sound.

pub mod bucket_brigade;
pub mod constants;
mod settings;
mod sound;
pub mod text;

pub use self::settings::{DelayMode, MultiTapEffect, TapSettings, TimeChange};
pub use self::sound::*;
use crate::constants::spec;
use crate::{
    Cell, Change, Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Row, Setting,
    Unit,
};

/// How much of the echoes a new MultiTap mixes in.
const STARTING_MIX: i64 = 35;
/// The longest a tap's own time may be, in milliseconds; the most feedback, in percent; and the Tone's and the Low
/// cut's ranges, in hertz.
pub const MAX_TAP_MS: i64 = 4000;
pub const MAX_TAP_FEEDBACK: i64 = 90;
pub const MIN_TAP_TONE: i64 = 500;
pub const MAX_TAP_TONE: i64 = 18000;
pub const MIN_TAP_LOW_CUT: i64 = 20;
pub const MAX_TAP_LOW_CUT: i64 = 2000;

/// A third, for the triplet divisions; each division of the beat a synced tap may take, with the quarter notes it
/// lasts; and how many taps there are, the last of which feeds back unless another is chosen.
const THIRD: f64 = 1.0 / 3.0;
pub const DELAY_DIVISIONS: [(&str, f64); 13] = [
    ("1/32", 0.125),
    ("1/16t", 0.25 * 2.0 * THIRD),
    ("1/16", 0.25),
    ("1/16d", 0.375),
    ("1/8t", THIRD),
    ("1/8", 0.5),
    ("1/8d", 0.75),
    ("1/4t", 2.0 * THIRD),
    ("1/4", 1.0),
    ("1/4d", 1.5),
    ("1/2", 2.0),
    ("1/2d", 3.0),
    ("1/1", 4.0),
];

/// MultiTap's modes, a clean digital delay or a bucket-brigade device's darker echoes on one clock; how a changed time
/// is reached; the taps it may feed back from, the last by default; and the shortest tap time in milliseconds.
const MODES: [&str; 2] = [spec::ANALOG, spec::DIGITAL];
const TIME_CHANGES: [&str; 2] = [constants::FADE, spec::GLIDE];
const LAST_TAP: &str = "4";
const FEEDBACK_FROM_TAPS: [&str; 4] = ["1", "2", "3", LAST_TAP];
const SHORTEST_TAP_MS: i64 = 1;
/// The widths a tap's time takes, as a division and in milliseconds, so that its row keeps its columns; and the cells
/// of its level's gauge, narrow to share the row.
const DIVISION_WIDTH: usize = 5;
const TAP_MS_WIDTH: usize = 7;
const TAP_LEVEL_CELLS: usize = 3;
/// The Analog starting point's levels and feedback in percent, its tone and low cut in hertz.
const ANALOG_TAP1_LEVEL: i64 = 80;
const ANALOG_TAP3_LEVEL: i64 = 55;
const ANALOG_TAP4_LEVEL: i64 = 35;
const ANALOG_FEEDBACK_PERCENT: i64 = 40;
const ANALOG_TONE_HERTZ: i64 = 3500;
const ANALOG_LOW_CUT_HERTZ: i64 = 120;
const ANALOG_FEEDBACK_FROM: &str = "3";

pub static MODE: Setting = Setting {
    shown: Some(text::MSG_EFFECT_MODE_SHOWN),
    ..Setting::new(
        spec::MODE,
        text::MSG_EFFECT_MODE_LABEL,
        Control::named(&MODES, text::MSG_DELAY_MODE_NAMES),
        Preset::Text(spec::DIGITAL),
    )
};

pub static SYNC: Setting = Setting {
    shown: Some(text::MSG_EFFECT_SYNC_SHOWN),
    ..Setting::on(spec::SYNC, text::MSG_EFFECT_SYNC_LABEL)
};

pub static TIME_CHANGE: Setting = Setting {
    shown: Some(text::MSG_EFFECT_TIME_CHANGE_SHOWN),
    ..Setting::new(
        constants::TIME_CHANGE,
        text::MSG_EFFECT_TIME_CHANGE_LABEL,
        Control::named(&TIME_CHANGES, text::MSG_TIME_CHANGE_NAMES),
        Preset::Text(constants::FADE),
    )
};

pub static TAP1_DIVISION: Setting = Setting::new(
    constants::TAP1_DIVISION,
    text::MSG_EFFECT_TAP_TIME_LABEL,
    Control::division(&DELAY_DIVISIONS, text::MSG_DELAY_DIVISION_NAMES),
    Preset::Text("1/8"),
);

pub static TAP2_DIVISION: Setting = Setting::new(
    constants::TAP2_DIVISION,
    text::MSG_EFFECT_TAP_TIME_LABEL,
    Control::division(&DELAY_DIVISIONS, text::MSG_DELAY_DIVISION_NAMES),
    Preset::Text("1/4"),
);

pub static TAP3_DIVISION: Setting = Setting::new(
    constants::TAP3_DIVISION,
    text::MSG_EFFECT_TAP_TIME_LABEL,
    Control::division(&DELAY_DIVISIONS, text::MSG_DELAY_DIVISION_NAMES),
    Preset::Text("1/4d"),
);

pub static TAP4_DIVISION: Setting = Setting::new(
    constants::TAP4_DIVISION,
    text::MSG_EFFECT_TAP_TIME_LABEL,
    Control::division(&DELAY_DIVISIONS, text::MSG_DELAY_DIVISION_NAMES),
    Preset::Text("1/2"),
);

pub static TAP1_MS: Setting = Setting::new(
    constants::TAP1_MS,
    text::MSG_EFFECT_TAP_TIME_LABEL,
    Control::milliseconds(SHORTEST_TAP_MS, MAX_TAP_MS),
    Preset::Whole(250),
);

pub static TAP2_MS: Setting = Setting::new(
    constants::TAP2_MS,
    text::MSG_EFFECT_TAP_TIME_LABEL,
    Control::milliseconds(SHORTEST_TAP_MS, MAX_TAP_MS),
    Preset::Whole(500),
);

pub static TAP3_MS: Setting = Setting::new(
    constants::TAP3_MS,
    text::MSG_EFFECT_TAP_TIME_LABEL,
    Control::milliseconds(SHORTEST_TAP_MS, MAX_TAP_MS),
    Preset::Whole(750),
);

pub static TAP4_MS: Setting = Setting::new(
    constants::TAP4_MS,
    text::MSG_EFFECT_TAP_TIME_LABEL,
    Control::milliseconds(SHORTEST_TAP_MS, MAX_TAP_MS),
    Preset::Whole(1000),
);

pub static TAP1_LEVEL: Setting = Setting {
    read: Read::Fraction,
    ..Setting::new(
        constants::TAP1_LEVEL,
        text::MSG_EFFECT_TAP_LEVEL_LABEL,
        Control::NarrowPercent { cells: TAP_LEVEL_CELLS },
        Preset::Whole(70),
    )
};

pub static TAP2_LEVEL: Setting = Setting {
    read: Read::Fraction,
    ..Setting::new(
        constants::TAP2_LEVEL,
        text::MSG_EFFECT_TAP_LEVEL_LABEL,
        Control::NarrowPercent { cells: TAP_LEVEL_CELLS },
        Preset::Whole(50),
    )
};

pub static TAP3_LEVEL: Setting = Setting {
    read: Read::Fraction,
    ..Setting::new(
        constants::TAP3_LEVEL,
        text::MSG_EFFECT_TAP_LEVEL_LABEL,
        Control::NarrowPercent { cells: TAP_LEVEL_CELLS },
        Preset::Whole(35),
    )
};

pub static TAP4_LEVEL: Setting = Setting {
    read: Read::Fraction,
    ..Setting::new(
        constants::TAP4_LEVEL,
        text::MSG_EFFECT_TAP_LEVEL_LABEL,
        Control::NarrowPercent { cells: TAP_LEVEL_CELLS },
        Preset::Whole(25),
    )
};

pub static TAP1_ON: Setting = Setting::on(constants::TAP1_ON, text::MSG_EFFECT_TAP_ON_LABEL);

pub static TAP2_ON: Setting = Setting::on(constants::TAP2_ON, text::MSG_EFFECT_TAP_ON_LABEL);

pub static TAP3_ON: Setting = Setting::on(constants::TAP3_ON, text::MSG_EFFECT_TAP_ON_LABEL);

pub static TAP4_ON: Setting = Setting::on(constants::TAP4_ON, text::MSG_EFFECT_TAP_ON_LABEL);

pub static FEEDBACK_FROM: Setting = Setting {
    shown: Some(text::MSG_EFFECT_FEEDBACK_FROM_SHOWN),
    ..Setting::new(
        constants::FEEDBACK_FROM,
        text::MSG_EFFECT_FEEDBACK_FROM_LABEL,
        Control::named(&FEEDBACK_FROM_TAPS, text::MSG_FEEDBACK_FROM_NAMES),
        Preset::Text(LAST_TAP),
    )
};

pub static FEEDBACK: Setting = Setting {
    shown: Some(text::MSG_EFFECT_FEEDBACK_SHOWN),
    read: Read::Fraction,
    ..Setting::new(
        spec::FEEDBACK,
        text::MSG_EFFECT_FEEDBACK_LABEL,
        Control::gauge(0, MAX_TAP_FEEDBACK, Unit::Percent),
        Preset::Whole(25),
    )
};

pub static TONE: Setting = Setting {
    shown: Some(text::MSG_EFFECT_TONE_SHOWN),
    ..Setting::new(
        constants::TONE,
        text::MSG_EFFECT_TONE_LABEL,
        Control::gauge(MIN_TAP_TONE, MAX_TAP_TONE, Unit::Hertz),
        Preset::Whole(6000),
    )
};

pub static LOW_CUT: Setting = Setting {
    shown: Some(text::MSG_EFFECT_LOW_CUT_SHOWN),
    ..Setting::new(
        constants::LOW_CUT,
        text::MSG_EFFECT_LOW_CUT_LABEL,
        Control::gauge(MIN_TAP_LOW_CUT, MAX_TAP_LOW_CUT, Unit::Hertz),
        Preset::Whole(80),
    )
};

pub static DARKNESS: Setting = Setting {
    shown: Some(text::MSG_EFFECT_DARKNESS_SHOWN),
    ..Setting::percent(constants::DARKNESS, text::MSG_EFFECT_DARKNESS_LABEL, 35)
};

pub static NOISE: Setting = Setting {
    shown: Some(text::MSG_EFFECT_NOISE_SHOWN),
    ..Setting::percent(spec::NOISE, text::MSG_EFFECT_NOISE_LABEL, 15)
};

pub static DRIVE: Setting = Setting {
    shown: Some(text::MSG_EFFECT_DRIVE_SHOWN),
    ..Setting::percent(spec::DRIVE, text::MSG_EFFECT_DRIVE_LABEL, 30)
};

pub static WOW: Setting = Setting {
    shown: Some(text::MSG_EFFECT_WOW_SHOWN),
    ..Setting::percent(constants::WOW, text::MSG_EFFECT_WOW_LABEL, 10)
};

pub static FLUTTER: Setting = Setting {
    shown: Some(text::MSG_EFFECT_FLUTTER_SHOWN),
    ..Setting::percent(constants::FLUTTER, text::MSG_EFFECT_FLUTTER_LABEL, 5)
};

pub static MULTITAP: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    settings: &[
        &SYNC,
        &TAP1_DIVISION,
        &TAP2_DIVISION,
        &TAP3_DIVISION,
        &TAP4_DIVISION,
        &TAP1_MS,
        &TAP2_MS,
        &TAP3_MS,
        &TAP4_MS,
        &TAP1_LEVEL,
        &TAP2_LEVEL,
        &TAP3_LEVEL,
        &TAP4_LEVEL,
        &TAP1_ON,
        &TAP2_ON,
        &TAP3_ON,
        &TAP4_ON,
        &TIME_CHANGE,
        &FEEDBACK_FROM,
        &LOW_CUT,
        &MODE,
        &DARKNESS,
        &NOISE,
        &DRIVE,
        &WOW,
        &FLUTTER,
        &FEEDBACK,
        &TONE,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&MODE),
        LayoutItem::Setting(&SYNC),
        // The analog device's one clock always glides, so it has no choice of how a time changes.
        LayoutItem::When(Condition::IsNot(spec::MODE, spec::ANALOG), &TIME_CHANGE),
        LayoutItem::Row(Row {
            label: text::MSG_EFFECT_TAP_LABEL,
            shown_label: text::MSG_TAP_SHOWN_LABEL,
            place: 1,
            cells: &[
                Cell::Setting(&TAP1_ON),
                Cell::Either {
                    when: Condition::On(spec::SYNC),
                    then: &TAP1_DIVISION,
                    then_width: DIVISION_WIDTH,
                    otherwise: &TAP1_MS,
                    otherwise_width: TAP_MS_WIDTH,
                },
                Cell::Setting(&TAP1_LEVEL),
            ],
        }),
        LayoutItem::Row(Row {
            label: text::MSG_EFFECT_TAP_LABEL,
            shown_label: text::MSG_TAP_SHOWN_LABEL,
            place: 2,
            cells: &[
                Cell::Setting(&TAP2_ON),
                Cell::Either {
                    when: Condition::On(spec::SYNC),
                    then: &TAP2_DIVISION,
                    then_width: DIVISION_WIDTH,
                    otherwise: &TAP2_MS,
                    otherwise_width: TAP_MS_WIDTH,
                },
                Cell::Setting(&TAP2_LEVEL),
            ],
        }),
        LayoutItem::Row(Row {
            label: text::MSG_EFFECT_TAP_LABEL,
            shown_label: text::MSG_TAP_SHOWN_LABEL,
            place: 3,
            cells: &[
                Cell::Setting(&TAP3_ON),
                Cell::Either {
                    when: Condition::On(spec::SYNC),
                    then: &TAP3_DIVISION,
                    then_width: DIVISION_WIDTH,
                    otherwise: &TAP3_MS,
                    otherwise_width: TAP_MS_WIDTH,
                },
                Cell::Setting(&TAP3_LEVEL),
            ],
        }),
        LayoutItem::Row(Row {
            label: text::MSG_EFFECT_TAP_LABEL,
            shown_label: text::MSG_TAP_SHOWN_LABEL,
            place: 4,
            cells: &[
                Cell::Setting(&TAP4_ON),
                Cell::Either {
                    when: Condition::On(spec::SYNC),
                    then: &TAP4_DIVISION,
                    then_width: DIVISION_WIDTH,
                    otherwise: &TAP4_MS,
                    otherwise_width: TAP_MS_WIDTH,
                },
                Cell::Setting(&TAP4_LEVEL),
            ],
        }),
        LayoutItem::Setting(&FEEDBACK_FROM),
        LayoutItem::Setting(&FEEDBACK),
        LayoutItem::Setting(&TONE),
        LayoutItem::Setting(&LOW_CUT),
        LayoutItem::When(Condition::Is(spec::MODE, spec::ANALOG), &DARKNESS),
        LayoutItem::When(Condition::Is(spec::MODE, spec::ANALOG), &NOISE),
        LayoutItem::When(Condition::Is(spec::MODE, spec::ANALOG), &DRIVE),
        LayoutItem::When(Condition::Is(spec::MODE, spec::ANALOG), &WOW),
        LayoutItem::When(Condition::Is(spec::MODE, spec::ANALOG), &FLUTTER),
    ]),
    starts_on: &[(spec::MIX, Preset::Whole(STARTING_MIX))],
    // Where MultiTap starts when its Mode becomes Analog: a warm dotted echo, the second tap off, fed back from the
    // third, darker and thinner than the digital delay.
    changes: &[Change {
        key: spec::MODE,
        value: spec::ANALOG,
        sets: &[
            (spec::MODE, Preset::Text(spec::ANALOG)),
            (constants::TAP1_DIVISION, Preset::Text("1/8d")),
            (constants::TAP1_LEVEL, Preset::Whole(ANALOG_TAP1_LEVEL)),
            (constants::TAP2_DIVISION, Preset::Text("1/4")),
            (constants::TAP2_LEVEL, Preset::Whole(0)),
            (constants::TAP2_ON, Preset::Flag(false)),
            (constants::TAP3_DIVISION, Preset::Text("1/4d")),
            (constants::TAP3_LEVEL, Preset::Whole(ANALOG_TAP3_LEVEL)),
            (constants::TAP4_DIVISION, Preset::Text("1/2")),
            (constants::TAP4_LEVEL, Preset::Whole(ANALOG_TAP4_LEVEL)),
            (constants::FEEDBACK_FROM, Preset::Text(ANALOG_FEEDBACK_FROM)),
            (spec::FEEDBACK, Preset::Whole(ANALOG_FEEDBACK_PERCENT)),
            (constants::TONE, Preset::Whole(ANALOG_TONE_HERTZ)),
            (constants::LOW_CUT, Preset::Whole(ANALOG_LOW_CUT_HERTZ)),
        ],
    }],
    offers: Offers::NOTHING,
    unhooks: &[],
};
