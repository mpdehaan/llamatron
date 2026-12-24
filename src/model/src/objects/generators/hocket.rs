// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hocket generator's settings, each declared once and reached through its declaration (`hocket.own(&SOURCE)`): the
//! track whose notes it deals out among the tracks that play it; and its layout, in its file's order.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::setting::Setting;

use crate::constants::tabs;
use crate::kinds::checked::CheckedKind;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, followed_track, followed_track_entry, GeneratorSettings,
    GeneratorSettingsContext, RESTART,
};
use crate::objects::ids::TrackId;

pub const MSG_LABEL: &str = "Hocket";
pub const MSG_CAPTION_WORD: &str = "hocket";
pub const MSG_CHANGED_WORD: &str = "Hocket";
pub const MSG_INFO: &str = "Splits the notes of one track among several tracks.";
pub const MSG_SOURCE_HEADING: &str = "Source";
pub const MSG_SOURCE_TRACK_LABEL: &str = "Source track";

/// The track whose notes the Hocket deals out; left out, none.
pub static SOURCE: Setting<CheckedKind<TrackId>> =
    followed_track(generators::SOURCE, MSG_SOURCE_TRACK_LABEL);

/// A Hocket's settings in its file's order, its page showing all but Enabled.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let entries = vec![enabled_entry(), followed_track_entry(&SOURCE), ObjectSetting::of(&RESTART)];
    let placed = vec![SOURCE.id(), RESTART.id()];
    ObjectLayout::filed(entries).tab(tabs::HOCKET, vec![(MSG_SOURCE_HEADING, placed)])
}
