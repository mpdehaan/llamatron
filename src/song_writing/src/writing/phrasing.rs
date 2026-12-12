// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the tune is sung (WIZ-28.37): a Phrasing on the tune's track, its lines two bars long, each rising a little to
//! its goal and falling away, with a quick breath at its end, the notes as written.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::generators::constants::generators::PHRASING;
use llamatron_model::objects::generators::phrasing::{
    Breath, NoteJoin, RiseAndFall, BREATH, LINE_BARS, NOTES, RISE_AND_FALL,
};
use llamatron_model::objects::generators::GeneratorSettings;

/// The bars of one line of the tune.
const TUNE_LINE_BARS: i64 = 2;

/// The tune's Phrasing.
pub(crate) fn tune_phrasing() -> Option<GeneratorSettings> {
    let mut phrasing = GeneratorSettings::of_kind(PHRASING)?;
    phrasing.set(&LINE_BARS, Some(TUNE_LINE_BARS)).ok()?;
    phrasing.set(&BREATH, Some(Breath::Quick)).ok()?;
    phrasing.set(&RISE_AND_FALL, Some(RiseAndFall::ALittle)).ok()?;
    phrasing.set(&NOTES, Some(NoteJoin::AsWritten)).ok()?;
    Some(phrasing)
}
