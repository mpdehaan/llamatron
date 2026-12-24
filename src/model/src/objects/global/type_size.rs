// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How large the window's type is, as the global settings have it, so that it is the same the next time the program
//! starts.

use llamatron_core::editing::described::ObjectSetting;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use super::GlobalSettings;
use crate::file::constants::file_format::GlobalWords;

/// The sizes that Larger Type and Smaller Type step through, smallest first, as percentages of the size that the
/// window's look declares, and the one the type starts at.
pub const TYPE_SIZES: [i64; 9] = [80, 90, 100, 110, 120, 130, 140, 150, 160];
const STARTING_TYPE_SIZE: i64 = 110;

/// The size of the window's type. Larger Type and Smaller Type alone change it: no row shows it, so its label is its
/// name in the file.
pub static TYPE_SIZE: Setting<WholeKind> = Setting::new(
    GlobalWords::TYPE_SIZE,
    GlobalWords::TYPE_SIZE,
    WholeKind::between(TYPE_SIZES[0], TYPE_SIZES[TYPE_SIZES.len() - 1]),
)
.defaulting_to(STARTING_TYPE_SIZE);

/// The type's size as the global settings' file has it.
pub(super) fn type_size_entry() -> ObjectSetting<GlobalSettings, ()> {
    ObjectSetting::of(&TYPE_SIZE)
}
