// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs a built-in sound's parts and a song's mixers are placed on, each named once.

use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::synths;

pub const OSCILLATORS: TabName = TabName::new("oscillators", synths::MSG_OSCILLATORS_TAB);
pub const ENVELOPES: TabName = TabName::new("envelopes", synths::MSG_ENVELOPES_TAB);
pub const FILTER: TabName = TabName::new("filter", synths::MSG_FILTER_TAB);
pub const AMP: TabName = TabName::new("amp", synths::MSG_AMP_TAB);
pub const FX: TabName = TabName::new("fx", synths::MSG_FX_TAB);
pub const MODULATORS: TabName = TabName::new("modulators", synths::MSG_LFOS_TAB);
pub const MATRIX: TabName = TabName::new("matrix", synths::MSG_MATRIX_TAB);
/// A submixer's tab, at the submixer's place.
pub const SUBMIXER: TabName = TabName::new("submixer", synths::MSG_MIXER_TAB);
pub const MASTER: TabName = TabName::new("master", synths::MSG_MASTER_TAB);
