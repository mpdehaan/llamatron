// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the tune is sung (WIZ-28.37): a Phrasing on the tune's track, its lines two bars long, each rising a little to
//! its goal and falling away, with a quick breath at its end, the notes as written.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::generators::constants::generators::PHRASING;
use llamatron_model::objects::generators::phrasing::{
    Breath, NoteJoin, RiseAndFall, BREATH, LINE_BARS, NOTES, RISE_AND_FALL,
};
use llamatron_model::objects::generators::GeneratorSettings;

use crate::writing::new_generator;

/// The bars of one line of the tune.
const TUNE_LINE_BARS: i64 = 2;

/// The tune's Phrasing.
pub(super) fn tune_phrasing() -> Result<GeneratorSettings, ValueError> {
    let mut phrasing = new_generator(PHRASING)?;
    phrasing.set(&LINE_BARS, Some(TUNE_LINE_BARS))?;
    phrasing.set(&BREATH, Some(Breath::Quick))?;
    phrasing.set(&RISE_AND_FALL, Some(RiseAndFall::ALittle))?;
    phrasing.set(&NOTES, Some(NoteJoin::AsWritten))?;
    Ok(phrasing)
}
