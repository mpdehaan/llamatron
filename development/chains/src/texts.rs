// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the chain builder prints.

pub(crate) const MSG_USAGE: &str = "usage: llamatron-chains [--figures] SCORE.krn";
/// One bar of a score's figures, as `--figures` prints it.
pub(crate) const MSG_FIGURES_BAR: &str = "bar {bar}: {figures}";
