// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reverb 1: halls and plates of small wandering tanks, at 20 kHz.

mod arithmetic;
mod chorus;
pub mod constants;
mod converter;
mod filters;
mod machine_settings;
mod programs;
mod settings;
mod sound;
mod tank;
pub mod text;

use llamatron_strings::synths;

pub use self::settings::Reverb1Effect;
pub use self::sound::*;
use crate::constants::spec;
use crate::{Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Setting, Unit};

/// The machine's own rate.
const INNER_RATE: f64 = 20_000.0;
/// The longest pre-delay, in samples at that rate.
const LONGEST_PRE_DELAY: usize = 2_000;
const START_MIX: i64 = 30;
const SHORTEST_DECAY: i64 = 2;
const LONGEST_DECAY: i64 = 700;
const LOWEST_HERTZ: i64 = 100;
const HIGHEST_HERTZ: i64 = 10_900;

const fn field(shown: &'static str, setting: Setting) -> Setting {
    Setting { shown: Some(shown), ..setting }
}

pub static PROGRAM: Setting = field(
    text::MSG_PROGRAM_SHOWN,
    Setting::new(
        constants::PROGRAM,
        text::MSG_PROGRAM_LABEL,
        Control::named(
            &[
                constants::SMALL_HALL,
                constants::VOCAL_PLATE,
                constants::LARGE_HALL,
                constants::CHAMBER,
                constants::PERCUSSION_PLATE,
                constants::SMALL_HALL_2,
                constants::ROOM,
                constants::CONSTANT_PLATE,
                constants::CHORUS,
            ],
            text::MSG_PROGRAM_NAMES,
        ),
        Preset::Text(constants::SMALL_HALL),
    ),
);
pub static BASS: Setting = field(
    text::MSG_BASS_SHOWN,
    Setting::new(
        constants::BASS,
        text::MSG_BASS_LABEL,
        Control::gauge(SHORTEST_DECAY, LONGEST_DECAY, Unit::TenthSeconds),
        Preset::Whole(30),
    ),
);
pub static MID: Setting = field(
    text::MSG_MID_SHOWN,
    Setting::new(
        constants::MID,
        text::MSG_MID_LABEL,
        Control::gauge(SHORTEST_DECAY, LONGEST_DECAY, Unit::TenthSeconds),
        Preset::Whole(25),
    ),
);
pub static CROSSOVER: Setting = field(
    text::MSG_CROSSOVER_SHOWN,
    Setting::new(
        constants::CROSSOVER,
        text::MSG_CROSSOVER_LABEL,
        Control::gauge(LOWEST_HERTZ, HIGHEST_HERTZ, Unit::Hertz),
        Preset::Whole(500),
    ),
);
pub static TREBLE_DECAY: Setting = field(
    text::MSG_TREBLE_DECAY_SHOWN,
    Setting::new(
        constants::TREBLE_DECAY,
        text::MSG_TREBLE_DECAY_LABEL,
        Control::gauge(LOWEST_HERTZ, HIGHEST_HERTZ, Unit::Hertz),
        Preset::Whole(5000),
    ),
);
pub static DEPTH: Setting = field(
    text::MSG_DEPTH_SHOWN,
    Setting::new(
        constants::DEPTH,
        text::MSG_DEPTH_LABEL,
        Control::bounded(0, 71, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(35),
    ),
);
pub static PRE_DELAY: Setting = field(
    text::MSG_PRE_DELAY_SHOWN,
    Setting::new(
        constants::PRE_DELAY,
        text::MSG_PRE_DELAY_LABEL,
        Control::gauge(0, 100, Unit::Milliseconds),
        Preset::Whole(24),
    ),
);
pub static DIFFUSION: Setting = field(
    text::MSG_DIFFUSION_SHOWN,
    Setting::new(
        constants::DIFFUSION,
        text::MSG_DIFFUSION_LABEL,
        Control::bounded(1, 63, synths::MSG_NUMBER_SHOWN),
        Preset::Whole(40),
    ),
);
pub static MODE_ENHANCE: Setting = field(
    text::MSG_MODE_ENHANCE_SHOWN,
    Setting::new(
        constants::MODE_ENHANCE,
        text::MSG_MODE_ENHANCE_LABEL,
        Control::Toggle,
        Preset::Flag(true),
    ),
);
pub static DECAY_OPTIMUM: Setting = field(
    text::MSG_DECAY_OPTIMUM_SHOWN,
    Setting::new(
        constants::DECAY_OPTIMUM,
        text::MSG_DECAY_OPTIMUM_LABEL,
        Control::Toggle,
        Preset::Flag(true),
    ),
);

const REVERBERATES: Condition = Condition::IsNot(constants::PROGRAM, constants::CHORUS);

pub static REVERB1: Part = Part {
    name: constants::NAME,
    shown_name: text::MSG_NAME_SHOWN,
    settings: &[
        &PROGRAM,
        &BASS,
        &MID,
        &CROSSOVER,
        &TREBLE_DECAY,
        &DEPTH,
        &PRE_DELAY,
        &DIFFUSION,
        &MODE_ENHANCE,
        &DECAY_OPTIMUM,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&PROGRAM),
        LayoutItem::When(REVERBERATES, &BASS),
        LayoutItem::When(REVERBERATES, &MID),
        LayoutItem::When(REVERBERATES, &CROSSOVER),
        LayoutItem::Setting(&TREBLE_DECAY),
        LayoutItem::Setting(&DEPTH),
        LayoutItem::Setting(&PRE_DELAY),
        LayoutItem::When(REVERBERATES, &DIFFUSION),
        LayoutItem::When(REVERBERATES, &MODE_ENHANCE),
        LayoutItem::When(REVERBERATES, &DECAY_OPTIMUM),
    ]),
    starts_on: &[(spec::MIX, Preset::Whole(START_MIX))],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
