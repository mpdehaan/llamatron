// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snail: slow chaotic circuits, two weighted against each other, A and B, whose paths wander over seconds to an
//! hour, each lane's speed about how long one trip of it from side to side takes.

mod pictures;
mod settings;
mod sound;
pub(crate) mod text;

use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::synths::{MSG_MINUTES_SHOWN, MSG_SECONDS_SHOWN};
use llamatron_strings::text::fill;

pub(crate) use self::pictures::PICTURES;
pub(crate) use self::settings::SnailModulator;
pub use self::sound::*;
use super::{constants, text as shared};
use crate::constants::spec;
use crate::synth::matrix::offered::{DestinationOffer, SourceOffer};
use crate::synth::matrix::{Destination, Source};
use crate::{declared, MatrixOffers, Part};

/// Each lane's speed: Slow's in seconds, Slower's in tenths of a minute and Slowest's in minutes, each its lowest,
/// highest and where it starts; and the tenths Slower's is shown divided by.
const SLOW_SECONDS: (i64, i64) = (5, 60);
const STARTING_SLOW_SECONDS: i64 = 30;
const SLOWER_TENTH_MINUTES: (i64, i64) = (10, 100);
const STARTING_SLOWER_TENTH_MINUTES: i64 = 50;
const SLOWEST_MINUTES: (i64, i64) = (10, 60);
const STARTING_SLOWEST_MINUTES: i64 = 30;
const TENTHS: i64 = 10;

pub(crate) static SLOW: Setting<WholeKind> =
    declared::signed_percent(spec::SLOW, shared::MSG_SLOW).short(text::MSG_SHORT_SLOW);
pub(crate) static SLOWER: Setting<WholeKind> =
    declared::signed_percent(spec::SLOWER, text::MSG_SLOWER).short(text::MSG_SHORT_SLOWER);
pub(crate) static SLOW_SPEED: Setting<WholeKind> =
    declared::bounded(spec::SLOW_SPEED, text::MSG_SLOW_SPEED, SLOW_SECONDS, MSG_SECONDS_SHOWN)
        .defaulting_to(STARTING_SLOW_SECONDS)
        .short(text::MSG_SHORT_SLOW_SPEED);
pub(crate) static SLOWER_SPEED: Setting<WholeKind> = declared::bounded(
    spec::SLOWER_SPEED,
    text::MSG_SLOWER_SPEED,
    SLOWER_TENTH_MINUTES,
    text::MSG_TENTH_MINUTES,
)
.formatted_as(Format::filled(text::MSG_TENTH_MINUTES, fill::NUMBER).divided_by(TENTHS))
.defaulting_to(STARTING_SLOWER_TENTH_MINUTES)
.short(text::MSG_SHORT_SLOWER_SPEED);
pub(crate) static SLOWEST_SPEED: Setting<WholeKind> = declared::bounded(
    spec::SLOWEST_SPEED,
    text::MSG_SLOWEST_SPEED,
    SLOWEST_MINUTES,
    MSG_MINUTES_SHOWN,
)
.defaulting_to(STARTING_SLOWEST_MINUTES)
.short(text::MSG_SHORT_SLOWEST_SPEED);

/// Each lane's speed and the seconds one of its units lasts: Slow's in seconds, Slower's in tenths of a minute and
/// Slowest's in minutes.
const LANES: [(&Setting<WholeKind>, f64); CIRCUIT_COUNT] =
    [(&SLOW_SPEED, 1.0), (&SLOWER_SPEED, 6.0), (&SLOWEST_SPEED, 60.0)];

pub static SNAIL: Part = Part {
    name: spec::SNAIL,
    shown_name: text::MSG_SNAIL_NAME,
    // Each lane's three outputs to read, and the two weightings to move.
    offers: MatrixOffers {
        sources: &[
            SourceOffer::new(constants::SLOW_X, text::MSG_SLOW_X_OFFER, Source::Snail(0, 0)),
            SourceOffer::new(constants::SLOW_Y, text::MSG_SLOW_Y_OFFER, Source::Snail(0, 1)),
            SourceOffer::new(constants::SLOW_Z, text::MSG_SLOW_Z_OFFER, Source::Snail(0, 2)),
            SourceOffer::new(constants::SLOWER_X, text::MSG_SLOWER_X_OFFER, Source::Snail(0, 3)),
            SourceOffer::new(constants::SLOWER_Y, text::MSG_SLOWER_Y_OFFER, Source::Snail(0, 4)),
            SourceOffer::new(constants::SLOWER_Z, text::MSG_SLOWER_Z_OFFER, Source::Snail(0, 5)),
            SourceOffer::new(constants::SLOWEST_X, text::MSG_SLOWEST_X_OFFER, Source::Snail(0, 6)),
            SourceOffer::new(constants::SLOWEST_Y, text::MSG_SLOWEST_Y_OFFER, Source::Snail(0, 7)),
            SourceOffer::new(constants::SLOWEST_Z, text::MSG_SLOWEST_Z_OFFER, Source::Snail(0, 8)),
        ],
        destinations: &[
            DestinationOffer::new(constants::SLOW, text::MSG_SLOW_OFFER, Destination::Weight(0, 0)),
            DestinationOffer::new(
                constants::SLOWER,
                text::MSG_SLOWER_OFFER,
                Destination::Weight(0, 1),
            ),
        ],
    },
    unhooks: &[],
};
