// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes a row of steps longer or shorter, for the setting that shows how many steps the row has.

/// The steps with new ones added at the end or the last ones removed. A count outside the limits stops one past them, so
/// that the setting of the steps refuses it.
pub(crate) fn resized<T: Clone>(
    mut steps: Vec<T>,
    count: i64,
    (fewest, most): (i64, i64),
    new: T,
) -> Vec<T> {
    steps.resize(count.clamp(fewest - 1, most + 1) as usize, new);
    steps
}
