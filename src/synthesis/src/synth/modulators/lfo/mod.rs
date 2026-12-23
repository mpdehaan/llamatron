// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFO: a cycle of its Shape, free at a Rate across its Speed's span, synced to a division of the beat, or at
//! audio rate following the key at a ratio to the note; its depth fading in after a note, its cycle restarting as its
//! Restart says.

mod settings;
pub(crate) mod text;

use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_rational::ListedRationalKind;
use llamatron_core::editing::kinds::listed_word::ListedWordKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::text::fill;

pub(crate) use self::settings::LfoModulator;
use super::{constants, pictures, text as shared, LfoRestart};
use crate::constants::spec;
use crate::pictures::{MovedBy, PicturePlan};
use crate::synth::matrix::offered::{DestinationOffer, SourceOffer};
use crate::synth::matrix::{Destination, Source};
use crate::synth::{speeds as speed, text as synth_text};
use crate::{declared, MatrixOffers, Part, Unit};

/// The longest an LFO fades in, in milliseconds.
const LONGEST_FADE_IN: i64 = 10_000;

pub(crate) static SHAPE: Setting<ListedWordKind> =
    Setting::new(spec::SHAPE, text::MSG_SHAPE, ListedWordKind::built(super::shape_names))
        .short(synth_text::MSG_SHORT_SHAPE);
pub(crate) static SYNC: Setting<FlagKind> =
    Setting::new(spec::SYNC, text::MSG_SYNC, FlagKind).short(text::MSG_SHORT_SYNC);
pub(crate) static SPEED: Setting<ChoiceKind<speed::LfoSpeed>> =
    Setting::new(spec::SPEED, text::MSG_SPEED, ChoiceKind::named(shared::MSG_SPEED_NAMES))
        .defaulting_to(speed::DEFAULT_SPEED)
        .short(synth_text::MSG_SHORT_SPEED);
/// The division of the beat a synced LFO's cycle lasts, in whole notes.
pub(crate) static DIVISION: Setting<ListedRationalKind> = Setting::new(
    spec::DIVISION,
    text::MSG_DIVISION,
    ListedRationalKind::read_by(
        ListedWordKind::named(shared::MSG_DIVISION_NAMES),
        speed::division_of,
    ),
)
.defaulting_to(speed::DEFAULT_DIVISION)
.short(synth_text::MSG_SHORT_RATE);
/// The Rate, in percent across its Speed's span, shown with the hertz it gives there.
pub(crate) static RATE: Setting<WholeKind> =
    declared::lfo_rate(spec::RATE_PERCENT, shared::MSG_RATE).short(synth_text::MSG_SHORT_RATE);
/// A Key LFO's rate as a ratio to the note's frequency.
pub(crate) static RATIO: Setting<ListedRationalKind> = Setting::new(
    spec::RATIO,
    shared::MSG_RATIO,
    ListedRationalKind::read_by(ListedWordKind::as_written(speed::RATIOS), speed::ratio_of),
)
.defaulting_to(speed::DEFAULT_RATIO)
.short(synth_text::MSG_SHORT_RATE);
pub(crate) static KEY: Setting<FlagKind> =
    Setting::new(spec::KEY, shared::MSG_KEY, FlagKind).short(text::MSG_SHORT_KEY);
/// How long its depth takes to rise after a note, in milliseconds, none shown as off.
pub(crate) static FADE_IN: Setting<WholeKind> =
    declared::milliseconds(spec::FADE_IN, text::MSG_FADE_IN, (0, LONGEST_FADE_IN))
        .formatted_as(
            Format::filled(Unit::Milliseconds.template(), fill::NUMBER)
                .with_zero(Some(text::MSG_FADE_IN_OFF)),
        )
        .short(text::MSG_SHORT_FADE_IN);
pub(crate) static RESTART: Setting<ChoiceKind<LfoRestart>> =
    Setting::new(spec::RESTART, text::MSG_RESTART, ChoiceKind::named(text::MSG_RESTART_NAMES))
        .defaulting_to(LfoRestart::OnPlay)
        .short(text::MSG_SHORT_RESTART);

/// A Key LFO has a speed only once a note plays, so its Key and its Ratio move no picture; and its Restart says when a
/// cycle starts, not what it is.
pub(crate) const PICTURES: PicturePlan = PicturePlan::Pictures(&[pictures::cycles(
    MovedBy::EveryBut(const { &[KEY.id(), RATIO.id(), RESTART.id()] }),
)]);

pub(crate) static LFO: Part = Part {
    name: spec::LFO,
    shown_name: text::MSG_LFO_NAME,
    // The LFO's value to read, and its rate to move.
    offers: MatrixOffers {
        sources: &[SourceOffer::of_part(Source::Lfo(0))],
        destinations: &[DestinationOffer::new(
            constants::RATE,
            text::MSG_RATE_OFFER,
            Destination::Rate(0),
        )],
    },
    unhooks: &[],
};
