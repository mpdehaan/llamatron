// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The open set's current song rendered into clips, as the tests take it.

use llamatron_document::Document;
use llamatron_engine::error::RenderError;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::realizer::SongRealizer;

/// The current song rendered into clips. Without a seed every call is a new take, as playing and exporting must be; a
/// test gives one to repeat a take.
pub fn rendered_song(document: &Document, seed: Option<i64>) -> Result<ExportedSong, String> {
    let realizer = SongRealizer::new(document.setlist(), document.song(), seed);
    realizer.render().map_err(|error| match error {
        RenderError::Refused(problem) => problem,
    })
}
