// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Snail.

pub(crate) const MSG_SNAIL_NAME: &str = "Snail";
/// The pictures of the paths that its circuits take, and each one's name with its speed.
pub(super) const MSG_PATH_PICTURE: &str = "Movement";
pub(super) const MSG_SLOW_PATH: &str = "Slow, {value}";
pub(super) const MSG_SLOWER_PATH: &str = "Slower, {value}";
pub(super) const MSG_SLOWEST_PATH: &str = "Slowest, {value}";
pub(crate) const MSG_SHORT_SLOW: &str = "A";
pub(crate) const MSG_SLOWER: &str = "LFO {number} slower";
pub(crate) const MSG_SHORT_SLOWER: &str = "B";
pub(crate) const MSG_SLOW_SPEED: &str = "LFO {number} slow speed";
pub(crate) const MSG_SHORT_SLOW_SPEED: &str = "Slow speed";
pub(crate) const MSG_SLOWER_SPEED: &str = "LFO {number} slower speed";
pub(crate) const MSG_SHORT_SLOWER_SPEED: &str = "Slower speed";
pub(crate) const MSG_SLOWEST_SPEED: &str = "LFO {number} slowest speed";
pub(crate) const MSG_SHORT_SLOWEST_SPEED: &str = "Slowest speed";
pub(crate) const MSG_TENTH_MINUTES: &str = "{number:.1f} min";
pub(crate) const MSG_MINUTES: &str = "{number} min";
/// What the Snail offers the Mod Matrix, after its slot's name: its outputs and its weightings.
pub(crate) const MSG_SLOW_X_OFFER: &str = "Slow X";
pub(crate) const MSG_SLOW_Y_OFFER: &str = "Slow Y";
pub(crate) const MSG_SLOW_Z_OFFER: &str = "Slow Z";
pub(crate) const MSG_SLOWER_X_OFFER: &str = "Slower X";
pub(crate) const MSG_SLOWER_Y_OFFER: &str = "Slower Y";
pub(crate) const MSG_SLOWER_Z_OFFER: &str = "Slower Z";
pub(crate) const MSG_SLOWEST_X_OFFER: &str = "Slowest X";
pub(crate) const MSG_SLOWEST_Y_OFFER: &str = "Slowest Y";
pub(crate) const MSG_SLOWEST_Z_OFFER: &str = "Slowest Z";
pub(crate) const MSG_SLOW_OFFER: &str = "A";
pub(crate) const MSG_SLOWER_OFFER: &str = "B";
