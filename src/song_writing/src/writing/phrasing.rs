// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the tune is sung (WIZ-28.37): a Phrasing on the tune's track, its lines two bars long, each rising a little to
//! its goal and falling away, with a quick breath at its end, the notes as written.

use llamatron_model::objects::generators::names::generator_names::PHRASING;
use llamatron_model::objects::generators::phrasing::{
    Breath, NoteJoin, PhrasingSettings, RiseAndFall,
};
use llamatron_model::objects::generators::GeneratorSettings;

/// The bars of one line of the tune.
const TUNE_LINE_BARS: i64 = 2;

/// The tune's Phrasing.
pub fn tune_phrasing() -> Option<GeneratorSettings> {
    let mut phrasing = GeneratorSettings::of_kind(PHRASING)?;
    phrasing.set_line_bars(Some(TUNE_LINE_BARS)).ok()?;
    phrasing.set_breath(Some(Breath::Quick)).ok()?;
    phrasing.set_rise_and_fall(Some(RiseAndFall::ALittle)).ok()?;
    phrasing.set_note_join(Some(NoteJoin::AsWritten)).ok()?;
    Some(phrasing)
}
