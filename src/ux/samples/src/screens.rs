// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracker's screen after a list of keys, as a person reads it: the set opened afresh from its copy for each list,
//! so that what one list changes never reaches the next.

use std::path::{Path, PathBuf};

use llamatron_session::document::Document;
use llamatron_tracker::main::tracker::Tracker;
use llamatron_tracker::screen::constants::styles::REVERSE;
use llamatron_tracker::screen::text::Text;

use crate::constants::{BLANK, CURSOR};

/// A screen's size in character cells.
#[derive(Clone, Copy)]
pub struct UiScreenSize {
    pub width: usize,
    pub height: usize,
}

/// The set's copy the tracker opens, never the example itself.
#[derive(Clone)]
pub struct UiScreenReader {
    set: PathBuf,
}

impl UiScreenReader {
    /// A reader of the set at a path, copied into a folder first; refused where the set cannot be read or copied. No
    /// screen read opens a MIDI port or the sound card: the tracker's sound stays silent until the program's own start
    /// chooses a device, which this never does.
    pub fn of(set: &Path, folder: &Path) -> Result<UiScreenReader, String> {
        let name = set.file_name().ok_or_else(|| set.display().to_string())?;
        std::fs::create_dir_all(folder).map_err(|problem| problem.to_string())?;
        let copy = folder.join(name);
        std::fs::copy(set, &copy).map_err(|problem| problem.to_string())?;
        Ok(UiScreenReader { set: copy })
    }

    /// The lines of a screen of a size after the keys, each with its trailing spaces cut; none where the set does not
    /// open.
    pub fn screen(&self, keys: &[&str], size: UiScreenSize) -> Option<Vec<String>> {
        self.tracker(keys, size).map(|tracker| text_lines(&tracker.screen_drawn().lines))
    }

    /// The tracker on the set, its screen of a size, after the keys; none where the set does not open.
    pub fn tracker(&self, keys: &[&str], size: UiScreenSize) -> Option<Tracker> {
        let mut tracker = Tracker::new(Document::open(&self.set).ok()?);
        tracker.app.session.fluidsynth_installed = true;
        tracker.resize(size.width, size.height);
        for key in keys {
            tracker.press(key);
        }
        Some(tracker)
    }
}

/// Drawn lines as text, each with its trailing spaces cut.
/// A screen's lines as text_lines gives them, a table's cell the tracker draws reversed under the cursor marked with the
/// cursor's mark in the blank before it, as a field's mark stands before its label.
pub fn cursor_lines(lines: &[Text]) -> Vec<String> {
    let marked = |line: &Text| {
        let mut cells: Vec<char> = Vec::new();
        for segment in line.segments() {
            let is_cell = segment.style.is_on(REVERSE) && !segment.text.trim().is_empty();
            if is_cell && cells.last() == Some(&BLANK) {
                cells.pop();
                cells.push(CURSOR);
            }
            cells.extend(segment.text.chars());
        }
        cells.into_iter().collect::<String>().trim_end().to_string()
    };
    lines.iter().map(marked).collect()
}

pub fn text_lines(lines: &[Text]) -> Vec<String> {
    let joined = |line: &Text| {
        let segments = line.segments();
        let text: String = segments.iter().map(|segment| segment.text.as_str()).collect();
        text.trim_end().to_string()
    };
    lines.iter().map(joined).collect()
}
