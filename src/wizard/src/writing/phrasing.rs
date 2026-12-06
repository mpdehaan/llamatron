// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the tune is sung (WIZ-28.37): a Phrasing on the tune's track, its lines two bars long, each rising a little to
//! its goal and falling away, with a quick breath at its end, the notes as written.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::GeneratorSettings;
use llamatron_names::file_format::SetlistSetting;
use llamatron_names::generator_names::{
    AS_WRITTEN, A_LITTLE, BREATH, LINE_BARS, PHRASING, QUICK, RISE_AND_FALL,
};

/// The bars of one line of the tune.
const TUNE_LINE_BARS: i64 = 2;

/// The tune's Phrasing.
pub fn tune_phrasing() -> Option<GeneratorSettings> {
    let mut phrasing = GeneratorSettings::of_kind(PHRASING)?;
    phrasing.set_written(LINE_BARS, Some(Data::whole(TUNE_LINE_BARS)));
    phrasing.set_written(BREATH, Some(Data::text(QUICK)));
    phrasing.set_written(RISE_AND_FALL, Some(Data::text(A_LITTLE)));
    phrasing.set_written(SetlistSetting::NOTES, Some(Data::text(AS_WRITTEN)));
    Some(phrasing)
}
