// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts several filters share: each setting's name, beside the Filter's own label; each type's own are in its
//! folder.

pub const MSG_CUTOFF: &str = "Cutoff";
pub(crate) const MSG_ENV_AMOUNT: &str = "Env amount";
/// The names of the outputs more than one type's Mode offers.
pub(crate) const MSG_LOW_PASS: &str = "Low-pass";
pub(crate) const MSG_BAND_PASS: &str = "Band-pass";
/// What every filter offers the Mod Matrix, as its pickers name it.
pub(crate) const MSG_CUTOFF_OFFER: &str = "Filter / Cutoff";
pub(crate) const MSG_RESONANCE_OFFER: &str = "Filter / Resonance";
