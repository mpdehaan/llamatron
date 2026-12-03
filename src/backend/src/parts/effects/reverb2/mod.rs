// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 2: rooms and plates, dense and smooth from their first moment.

pub mod names;
mod programs;
mod sound;
pub mod texts;

use llamatron_names::spec;
use llamatron_strings::{marks, synths};

pub use self::sound::*;
use crate::parts::{Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, Unit};

const START_MIX: i64 = 30;

const fn field(shown: &'static str, setting: Setting) -> Setting {
    Setting {
        shown: Some(shown),
        ..setting
    }
}

const fn tenth_seconds(key: &'static str, highest: i64, default: i64) -> Setting {
    let shortest = 2;
    field(
        texts::MSG_DECAY_SHOWN,
        Setting::new(
            key,
            texts::MSG_DECAY_LABEL,
            Control::gauge(shortest, highest, Unit::TenthSeconds),
            Preset::Whole(default),
        ),
    )
}

pub static PROGRAM: Setting = field(
    texts::MSG_PROGRAM_SHOWN,
    Setting::new(
        names::PROGRAM,
        texts::MSG_PROGRAM_LABEL,
        Control::named(
            &[
                names::STEREO_ROOM,
                names::ROOM,
                names::PLATE,
                names::DENSE_PLATE,
            ],
            texts::MSG_PROGRAM_NAMES,
        ),
        Preset::Text(names::STEREO_ROOM),
    ),
);
pub static HALL_DECAY: Setting = tenth_seconds(names::HALL_DECAY, 300, 30);
pub static DECAY: Setting = tenth_seconds(names::DECAY, 100, 30);
pub static DENSE_DECAY: Setting = tenth_seconds(names::DENSE_DECAY, 1000, 25);
pub static HALL_PRE_DELAY: Setting = field(
    texts::MSG_PRE_DELAY_SHOWN,
    Setting::new(
        names::HALL_PRE_DELAY,
        texts::MSG_PRE_DELAY_LABEL,
        Control::gauge(1, 250, Unit::Milliseconds),
        Preset::Whole(25),
    ),
);
pub static PRE_DELAY: Setting = field(
    texts::MSG_PRE_DELAY_SHOWN,
    Setting::new(
        names::PRE_DELAY,
        texts::MSG_PRE_DELAY_LABEL,
        Control::gauge(0, 999, Unit::Milliseconds),
        Preset::Whole(0),
    ),
);
pub static HALL_POSITION: Setting = field(
    texts::MSG_POSITION_SHOWN,
    Setting::new(
        names::HALL_POSITION,
        texts::MSG_POSITION_LABEL,
        Control::bounded(1, 14, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(10),
    ),
);
pub static POSITION: Setting = field(
    texts::MSG_POSITION_SHOWN,
    Setting::new(
        names::POSITION,
        texts::MSG_POSITION_LABEL,
        Control::bounded(1, 7, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(5),
    ),
);
pub static DIFFUSION: Setting = field(
    texts::MSG_DIFFUSION_SHOWN,
    Setting::new(
        names::DIFFUSION,
        texts::MSG_DIFFUSION_LABEL,
        Control::named(
            &[names::LOW, names::MEDIUM, names::HIGH],
            texts::MSG_DIFFUSION_NAMES,
        ),
        Preset::Text(names::HIGH),
    ),
);
pub static LOW_FACTOR: Setting = field(
    texts::MSG_LOW_FACTOR_SHOWN,
    Setting::new(
        names::LOW_FACTOR,
        texts::MSG_LOW_FACTOR_LABEL,
        Control::bounded(-8, 4, marks::MSG_SIGNED_NUMBER_SHOWN),
        Preset::Whole(-4),
    ),
);
pub static LOW_ROLLOFF: Setting = field(
    texts::MSG_LOW_ROLLOFF_SHOWN,
    Setting::new(
        names::LOW_ROLLOFF,
        texts::MSG_LOW_ROLLOFF_LABEL,
        Control::gauge(50, 500, Unit::Hertz),
        Preset::Whole(250),
    ),
);
pub static HIGH_FACTOR: Setting = field(
    texts::MSG_HIGH_FACTOR_SHOWN,
    Setting::new(
        names::HIGH_FACTOR,
        texts::MSG_HIGH_FACTOR_LABEL,
        Control::bounded(-8, 0, marks::MSG_SIGNED_NUMBER_SHOWN),
        Preset::Whole(-4),
    ),
);
pub static HIGH_ROLLOFF: Setting = field(
    texts::MSG_HIGH_ROLLOFF_SHOWN,
    Setting::new(
        names::HIGH_ROLLOFF,
        texts::MSG_HIGH_ROLLOFF_LABEL,
        Control::gauge(1000, 8000, Unit::Hertz),
        Preset::Whole(5000),
    ),
);

const STEREO_ROOM: Condition = Condition::Is(names::PROGRAM, names::STEREO_ROOM);
const ROOM: Condition = Condition::Is(names::PROGRAM, names::ROOM);
const DENSE_PLATE: Condition = Condition::Is(names::PROGRAM, names::DENSE_PLATE);
const NOT_STEREO_ROOM: Condition = Condition::IsNot(names::PROGRAM, names::STEREO_ROOM);
const ROOM_OR_PLATE: Condition =
    Condition::Any(&[ROOM, Condition::Is(names::PROGRAM, names::PLATE)]);

pub static REVERB2: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &PROGRAM,
        &HALL_DECAY,
        &DECAY,
        &DENSE_DECAY,
        &HALL_PRE_DELAY,
        &PRE_DELAY,
        &HALL_POSITION,
        &POSITION,
        &DIFFUSION,
        &LOW_FACTOR,
        &LOW_ROLLOFF,
        &HIGH_FACTOR,
        &HIGH_ROLLOFF,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&PROGRAM),
        LayoutItem::When(STEREO_ROOM, &HALL_DECAY),
        LayoutItem::When(ROOM_OR_PLATE, &DECAY),
        LayoutItem::When(DENSE_PLATE, &DENSE_DECAY),
        LayoutItem::When(STEREO_ROOM, &HALL_PRE_DELAY),
        LayoutItem::When(NOT_STEREO_ROOM, &PRE_DELAY),
        LayoutItem::When(STEREO_ROOM, &HALL_POSITION),
        LayoutItem::When(ROOM, &POSITION),
        LayoutItem::When(STEREO_ROOM, &DIFFUSION),
        LayoutItem::When(STEREO_ROOM, &LOW_FACTOR),
        LayoutItem::When(STEREO_ROOM, &LOW_ROLLOFF),
        LayoutItem::When(STEREO_ROOM, &HIGH_FACTOR),
        LayoutItem::When(STEREO_ROOM, &HIGH_ROLLOFF),
    ]),
    starts_on: &[(spec::MIX, Preset::Whole(START_MIX))],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
