// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Mod Matrix slot: what it reads, what scales it, what it moves, which way and how far. Its source, via, destination
//! and amount are drawn by the Mod Matrix tab, which offers what the instrument's parts give the matrix, and a MIDI CC.

use llamatron_names::file_format::MATRIX_POLARITIES;
use llamatron_names::spec;

use super::texts;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting};

/// How far a slot's Amount reaches either way, in percent.
pub const MOST_AMOUNT: i64 = 100;

/// What the slot reads: none, an envelope, a modulator, the oscillators, the note, or a MIDI CC.
pub static SOURCE: Setting = Setting {
    shown: Some(texts::MSG_SHORT_SOURCE),
    ..Setting::new(
        spec::SOURCE,
        texts::MSG_SOURCE,
        Control::ByTab,
        Preset::Text(spec::NONE),
    )
};
/// What scales what the slot reads, from the same sources.
pub static VIA: Setting = Setting {
    shown: Some(texts::MSG_SHORT_VIA),
    ..Setting::new(
        spec::VIA,
        texts::MSG_VIA,
        Control::ByTab,
        Preset::Text(spec::NONE),
    )
};
/// What the slot moves.
pub static DESTINATION: Setting = Setting {
    shown: Some(texts::MSG_SHORT_DESTINATION),
    ..Setting::new(
        spec::DESTINATION,
        texts::MSG_DESTINATION,
        Control::ByTab,
        Preset::Text(spec::NONE),
    )
};
/// Whether a source that swings both ways moves its destination both ways, or one way alone.
pub static POLARITY: Setting = Setting {
    shown: Some(texts::MSG_SHORT_POLARITY),
    ..Setting::new(
        spec::POLARITY,
        texts::MSG_POLARITY,
        Control::choice(MATRIX_POLARITIES, &texts::MSG_POLARITY_NAMES),
        Preset::Text(spec::BIPOLAR),
    )
};
/// How far the slot moves its destination, either way, in percent; the tab shows the range it moves it over.
pub static AMOUNT: Setting = Setting {
    shown: Some(texts::MSG_SHORT_AMOUNT),
    read: Read::Fraction,
    ..Setting::new(
        spec::AMOUNT,
        texts::MSG_AMOUNT,
        Control::ByTab,
        Preset::Whole(0),
    )
};

/// A Mod Matrix slot, every one alike.
pub static SLOT: Part = Part {
    name: spec::MATRIX,
    shown_name: texts::MSG_SHORT_SOURCE,
    settings: &[&SOURCE, &VIA, &DESTINATION, &POLARITY, &AMOUNT],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
