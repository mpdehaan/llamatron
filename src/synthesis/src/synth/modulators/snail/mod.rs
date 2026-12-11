// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snail: slow chaotic circuits, two weighted against each other, A and B, whose paths wander over seconds to an
//! hour, each lane's speed about how long one trip of it from side to side takes.

mod settings;
mod sound;

use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::text::fill;

pub use self::settings::{CompiledSnail, SnailModulator};
pub use self::sound::*;
use super::{constants, text};
use crate::constants::spec;
use crate::{declared, Layout, MatrixOffers, Part};

/// Each lane's speed: Slow's in seconds, Slower's in tenths of a minute and Slowest's in minutes, each its lowest,
/// highest and where it starts; and the tenths Slower's is shown divided by.
const SLOW_SECONDS: (i64, i64) = (5, 60);
const STARTING_SLOW_SECONDS: i64 = 30;
const SLOWER_TENTH_MINUTES: (i64, i64) = (10, 100);
const STARTING_SLOWER_TENTH_MINUTES: i64 = 50;
const SLOWEST_MINUTES: (i64, i64) = (10, 60);
const STARTING_SLOWEST_MINUTES: i64 = 30;
const TENTHS: i64 = 10;

pub static SLOW: SettingDeclaration<WholeKind> =
    declared::signed_percent(spec::SLOW, text::MSG_SLOW).short(text::MSG_SHORT_SLOW);
pub static SLOWER: SettingDeclaration<WholeKind> =
    declared::signed_percent(spec::SLOWER, text::MSG_SLOWER).short(text::MSG_SHORT_SLOWER);
pub static SLOW_SPEED: SettingDeclaration<WholeKind> =
    declared::bounded(spec::SLOW_SPEED, text::MSG_SLOW_SPEED, SLOW_SECONDS, text::MSG_SECONDS)
        .defaulting_to(STARTING_SLOW_SECONDS)
        .short(text::MSG_SHORT_SLOW_SPEED);
pub static SLOWER_SPEED: SettingDeclaration<WholeKind> = declared::bounded(
    spec::SLOWER_SPEED,
    text::MSG_SLOWER_SPEED,
    SLOWER_TENTH_MINUTES,
    text::MSG_TENTH_MINUTES,
)
.shown_as(Format::filled(text::MSG_TENTH_MINUTES, fill::NUMBER).divided_by(TENTHS))
.defaulting_to(STARTING_SLOWER_TENTH_MINUTES)
.short(text::MSG_SHORT_SLOWER_SPEED);
pub static SLOWEST_SPEED: SettingDeclaration<WholeKind> = declared::bounded(
    spec::SLOWEST_SPEED,
    text::MSG_SLOWEST_SPEED,
    SLOWEST_MINUTES,
    text::MSG_MINUTES,
)
.defaulting_to(STARTING_SLOWEST_MINUTES)
.short(text::MSG_SHORT_SLOWEST_SPEED);

/// Each lane's speed and the seconds one of its units lasts: Slow's in seconds, Slower's in tenths of a minute and
/// Slowest's in minutes.
const LANES: [(&SettingDeclaration<WholeKind>, f64); CIRCUIT_COUNT] =
    [(&SLOW_SPEED, 1.0), (&SLOWER_SPEED, 6.0), (&SLOWEST_SPEED, 60.0)];

pub static SNAIL: Part = Part {
    name: spec::SNAIL,
    shown_name: text::MSG_SNAIL_NAME,
    settings: &[],
    layout: Layout::Object,
    starts_on: &[],
    // Each lane's three outputs to read, and the two weightings to move.
    offers: MatrixOffers {
        sources: &[
            constants::SLOW_X,
            constants::SLOW_Y,
            constants::SLOW_Z,
            constants::SLOWER_X,
            constants::SLOWER_Y,
            constants::SLOWER_Z,
            constants::SLOWEST_X,
            constants::SLOWEST_Y,
            constants::SLOWEST_Z,
        ],
        destinations: &[constants::SLOW, constants::SLOWER],
    },
    unhooks: &[],
};
