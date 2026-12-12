// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracker's screen after a list of keys, as a person reads it: the set opened afresh from its copy for each list,
//! so that what one list changes never reaches the next.

use std::path::{Path, PathBuf};

use llamatron_tracker::document::Document;
use llamatron_tracker::main::tracker::Tracker;

/// A screen's size in character cells.
#[derive(Clone, Copy)]
pub struct ScreenSize {
    pub width: usize,
    pub height: usize,
}

/// The set's copy the tracker opens, never the example itself.
pub struct ScreenReader {
    set: PathBuf,
}

impl ScreenReader {
    /// A reader of the set at a path, copied into a folder first; refused where it cannot be read or copied.
    pub fn of(set: &Path, folder: &Path) -> Result<ScreenReader, String> {
        let name = set.file_name().ok_or_else(|| set.display().to_string())?;
        std::fs::create_dir_all(folder).map_err(|problem| problem.to_string())?;
        let copy = folder.join(name);
        std::fs::copy(set, &copy).map_err(|problem| problem.to_string())?;
        Ok(ScreenReader { set: copy })
    }

    /// The lines of a screen of a size after the keys, each with its trailing spaces cut; none where the set does not
    /// open.
    pub fn screen(&self, keys: &[&str], size: ScreenSize) -> Option<Vec<String>> {
        let mut tracker = Tracker::new(Document::open(&self.set).ok()?);
        tracker.app.fluidsynth_installed = true;
        tracker.resize(size.width, size.height);
        for key in keys {
            tracker.press(key);
        }
        let lines = tracker.screen_drawn().lines;
        let joined = |line: &llamatron_tracker::screen::text::Text| {
            let segments = line.segments();
            segments
                .iter()
                .map(|segment| segment.text.as_str())
                .collect::<String>()
                .trim_end()
                .to_string()
        };
        Some(lines.iter().map(joined).collect())
    }
}
