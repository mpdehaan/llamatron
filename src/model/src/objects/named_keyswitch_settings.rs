// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of one of an instrument's keyswitches, each declared once, in the file's order: the name a pattern's
//! Keyswitch row shows it by, and the MIDI note that switches the articulation.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_strings::labels;

use crate::file::constants::file_format::{FileLayout, KeyswitchWords};
use crate::objects::named_keyswitch::NamedKeyswitch;

/// The keyswitch's name; its slot's number shows where it is left out.
pub static NAME: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(FileLayout::NAME, labels::MSG_NAME_LABEL, TypedTextKind);
/// The MIDI note sent to switch to it; none is sent where it is left out.
pub static NOTE: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    KeyswitchWords::NOTE,
    labels::MSG_KEYSWITCH_NOTE_LABEL,
    WholeKind::between(MIN_MIDI_NUMBER, MAX_MIDI_NUMBER),
);

/// A keyswitch's settings in the file's order.
pub(crate) fn named_keyswitch_layout() -> ObjectLayout<NamedKeyswitch> {
    ObjectLayout::filed(vec![ObjectSetting::of(&NAME), ObjectSetting::of(&NOTE)])
}
