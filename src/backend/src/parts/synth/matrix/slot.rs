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
    key: spec::SOURCE,
    label: texts::MSG_SOURCE,
    shown: Some(texts::MSG_SHORT_SOURCE),
    control: Control::ByTab,
    default: Preset::Text(spec::NONE),
    read: Read::AsWritten,
};
/// What scales what the slot reads, from the same sources.
pub static VIA: Setting = Setting {
    key: spec::VIA,
    label: texts::MSG_VIA,
    shown: Some(texts::MSG_SHORT_VIA),
    control: Control::ByTab,
    default: Preset::Text(spec::NONE),
    read: Read::AsWritten,
};
/// What the slot moves.
pub static DESTINATION: Setting = Setting {
    key: spec::DESTINATION,
    label: texts::MSG_DESTINATION,
    shown: Some(texts::MSG_SHORT_DESTINATION),
    control: Control::ByTab,
    default: Preset::Text(spec::NONE),
    read: Read::AsWritten,
};
/// Whether a source that swings both ways moves its destination both ways, or one way alone.
pub static POLARITY: Setting = Setting {
    key: spec::POLARITY,
    label: texts::MSG_POLARITY,
    shown: Some(texts::MSG_SHORT_POLARITY),
    control: Control::Choice {
        choices: MATRIX_POLARITIES,
        names: &texts::MSG_POLARITY_NAMES,
    },
    default: Preset::Text(spec::BIPOLAR),
    read: Read::AsWritten,
};
/// How far the slot moves its destination, either way, in percent; the tab shows the range it moves it over.
pub static AMOUNT: Setting = Setting {
    key: spec::AMOUNT,
    label: texts::MSG_AMOUNT,
    shown: Some(texts::MSG_SHORT_AMOUNT),
    control: Control::ByTab,
    default: Preset::Whole(0),
    read: Read::Fraction,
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
