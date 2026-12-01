// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The key tour: the frozen screens' stops replayed, the keys pressed between them, and each stop's screen.

use llamatron_names::generator_names;

use super::{characters, file_format, json_written, Data, UNIT_SEPARATOR};

pub(super) fn folder_of(path: &str) -> std::path::PathBuf {
    std::path::Path::new(path)
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default()
}
/// A stop of the key tour, read from its line: the pages open, the set it opens on, whether that is unsaved, its song,
/// the kinds of page open, and the keys pressed there.
pub(super) fn tour_stop(line: &str, path: &str) -> llamatron_tracker::testing::tour::TourStop {
    let mut parts = line.split(characters::TAB);
    let stack = parts
        .next()
        .unwrap_or("")
        .split(characters::LIST_SEPARATOR)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect();
    let set = parts
        .next()
        .filter(|name| !name.is_empty())
        .map(|name| folder_of(path).join(name));
    let dirty = parts.next() == Some("True");
    let song = parts.next().unwrap_or("").to_string();
    let open_types = parts
        .next()
        .unwrap_or("")
        .split(characters::LIST_SEPARATOR)
        .filter(|kind| !kind.is_empty())
        .map(str::to_string)
        .collect();
    let keys = parts
        .filter(|key| !key.is_empty())
        .map(|key| tour_key(key, path))
        .collect();
    llamatron_tracker::testing::tour::TourStop {
        stack,
        set,
        dirty,
        song,
        open_types,
        keys,
    }
}

/// A key of a tour stop, read from its field: the key, the pages it leaves open, and the set it leaves, where it
/// changes it.
pub(super) fn tour_key(key: &str, path: &str) -> llamatron_tracker::testing::tour::TourKey {
    let mut parts = key.split(UNIT_SEPARATOR);
    let name = parts.next().unwrap_or("").to_string();
    let stack = parts
        .next()
        .unwrap_or("")
        .split(characters::LIST_SEPARATOR)
        .filter(|page| !page.is_empty())
        .map(str::to_string)
        .collect();
    let set = match (parts.next(), parts.next(), parts.next()) {
        (Some(file), Some(dirty), Some(song)) => Some((
            folder_of(path).join(file),
            dirty == "True",
            song.to_string(),
        )),
        _ => None,
    };
    llamatron_tracker::testing::tour::TourKey {
        key: name,
        stack,
        set,
    }
}

/// The screen tour played on a set: the keys file holds a line for each stop, its keys between tabs; the answer is every
/// stop's page and screen as JSON, the set's folder written as FOLDER, as the Python capture writes it.
pub(super) fn toured(
    path: &str,
    keys: &str,
    width: usize,
    height: usize,
) -> Result<String, String> {
    let document = llamatron_tracker::document::Document::open(std::path::Path::new(path))?;
    let text = std::fs::read_to_string(keys).map_err(|problem| problem.to_string())?;
    let stops: Vec<llamatron_tracker::testing::tour::TourStop> =
        text.lines().map(|line| tour_stop(line, path)).collect();
    let mut tracker = llamatron_tracker::ui::app::Tracker::new(document);
    // The folder by every name it goes by, the longer first, so that a resolved name such as /private/tmp is not left half
    // written.
    let parent = std::path::Path::new(path)
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    let mut folders: Vec<String> = vec![parent.to_string_lossy().to_string()];
    if let Ok(resolved) = parent.canonicalize() {
        folders.push(resolved.to_string_lossy().to_string());
    }
    folders.retain(|folder| !folder.is_empty());
    folders.sort_by_key(|folder| std::cmp::Reverse(folder.len()));
    let mut out = String::from("[");
    let recorded = llamatron_tracker::testing::tour::tour(&mut tracker, width, height, &stops)?;
    for (number, stop) in recorded.into_iter().enumerate() {
        if number > 0 {
            out.push(characters::LIST_SEPARATOR);
        }
        out.push_str("{\"page\":");
        json_written(&Data::Text(stop.page), &mut out);
        out.push_str(",\"screen\":[");
        for (line_number, line) in stop.screen.iter().enumerate() {
            if line_number > 0 {
                out.push(characters::LIST_SEPARATOR);
            }
            line_written(line, &folders, &mut out);
        }
        out.push_str("]}");
    }
    out.push(characters::CLOSING_BRACKET);
    Ok(out)
}

/// One line of a stop's screen as JSON, each piece its text and style, the set's folder written as FOLDER.
fn line_written(line: &[(String, String)], folders: &[String], out: &mut String) {
    out.push(characters::OPENING_BRACKET);
    for (piece_number, (text, style)) in line.iter().enumerate() {
        if piece_number > 0 {
            out.push(characters::LIST_SEPARATOR);
        }
        out.push(characters::OPENING_BRACKET);
        let shown = folders.iter().fold(text.clone(), |shown, folder| {
            shown.replace(folder.as_str(), "FOLDER")
        });
        json_written(&Data::Text(shown), out);
        out.push(characters::LIST_SEPARATOR);
        json_written(&Data::Text(style.clone()), out);
        out.push(characters::CLOSING_BRACKET);
    }
    out.push(characters::CLOSING_BRACKET);
}

/// What the note munges of the pattern_edits step are given, as the Python's: the step length long notes are divided by, how
/// often a step is cleared, and the scale and default octave a melody is inverted in.
pub(super) const DIVIDED_STEP_PARTS: i128 = 16;
pub(super) const EVERY_OTHER: i64 = 2;
pub(super) const INVERTED_SCALE: i64 = 7;
pub(super) const INVERTED_OCTAVE: i64 = 3;
/// The octave a step's chord tones are worked out in, as a step with none takes the default.
pub(super) const TONES_OCTAVE: i64 = 3;

/// The sections whose first item the edits step renames, copies, deletes, moves and sorts, and what a renamed item's name adds.
pub(super) const EDITED_SECTIONS: [&str; 15] = [
    file_format::Section::SCALES,
    file_format::Section::PATTERNS,
    file_format::Section::INSTRUMENTS,
    file_format::Section::GROOVES,
    file_format::Section::CHAINS,
    generator_names::ARPS,
    generator_names::CHORDS,
    generator_names::DRIFTS,
    generator_names::GUITARIFIES,
    generator_names::HOCKETS,
    generator_names::MUSICIANS,
    generator_names::PHRASINGS,
    generator_names::SHAPES,
    generator_names::TIMINGS,
    file_format::Section::SONGS,
];
pub(super) const RENAMED: &str = "-renamed";
