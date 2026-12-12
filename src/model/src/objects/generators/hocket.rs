// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hocket generator's settings, each declared once and reached through its declaration (`hocket.own(&SOURCE)`): the
//! track whose notes it deals out among the tracks that play it; and its layout, in its file's order.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, GeneratorSettings, GeneratorSettingsContext, RESTART,
};

pub const MSG_LABEL: &str = "Hocket";
pub const MSG_CAPTION_WORD: &str = "hocket";
pub const MSG_CHANGED_WORD: &str = "Hocket";
pub const MSG_SOURCE_TRACK_LABEL: &str = "Source track";

/// The track whose notes the Hocket deals out; left out, none.
pub static SOURCE: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(generators::SOURCE, MSG_SOURCE_TRACK_LABEL, TypedTextKind);

/// A Hocket's settings in its file's order, its page showing all but Enabled.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let entries = vec![enabled_entry(), ObjectSetting::of(&SOURCE), ObjectSetting::of(&RESTART)];
    ObjectLayout::filed(entries).tab(MSG_LABEL, vec![(None, vec![SOURCE.id(), RESTART.id()])])
}
