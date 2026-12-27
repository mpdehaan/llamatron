// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs that the parts of an instrument's sound and of a mixer's are placed on, each named once.

use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::synths;

use crate::effects::text::MSG_EFFECT_BLOCK_LABEL;

pub const OSCILLATORS: TabName = TabName::new("oscillators", synths::MSG_OSCILLATORS_TAB);
/// A drum of a kit, at its place in the kit.
pub const DRUMS: TabName = TabName::new("drums", synths::MSG_DRUM_TAB);
/// An envelope, at its place among the voice's.
pub const ENVELOPES: TabName = TabName::new("envelopes", synths::MSG_ENVELOPE_TAB);
pub const FILTER: TabName = TabName::new("filter", synths::MSG_FILTER_TAB);
pub const AMP: TabName = TabName::new("amp", synths::MSG_AMP_TAB);
/// An effect block, at its place among the sound's.
pub const FX: TabName = TabName::new("fx", MSG_EFFECT_BLOCK_LABEL);
/// A modulator, at its place among the sound's.
pub const MODULATORS: TabName = TabName::new("modulators", synths::MSG_LFO_LABEL);
pub const MATRIX: TabName = TabName::new("matrix", synths::MSG_MATRIX_TAB);
/// The key of the tab that shows where the sound goes.
pub const OUTPUT_KEY: &str = "output";
pub const OUTPUT: TabName = TabName::new(OUTPUT_KEY, synths::MSG_OUTPUT_TAB);
