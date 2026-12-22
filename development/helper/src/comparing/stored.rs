// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The comparisons' approved answers: one file of checksums for every set, `checksums.json`, naming each set by its place and holding a checksum for each
//! step approved for it; each set's rendered notes stored whole beside it, as text git diffs line by line; and, where a
//! step's answer is the set's own text, as saving a set that llamatron wrote must give, nothing stored, the set itself
//! being the answer.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use llamatron_core::data::Data;
use llamatron_model::file::data::json::json_laid_out;
use llamatron_model::file::data::loading::load;
use llamatron_strings::characters::NEWLINE;

use super::constants::{NOTES_SUFFIX, SET_SUFFIX};
use super::Approval;
use crate::constants::commands;
use crate::digests::sha512_hex;

const CHECKSUMS: &str = "checksums.json";
/// The steps whose answer is the set's own text where the set is written as llamatron saves it.
const SET_STEPS: [&str; 3] = [commands::LAYOUT, commands::MIGRATE, commands::SAVE];

/// An answer held for a set: its whole text, or its checksum alone.
pub(super) enum StoredAnswer {
    Text(String),
    Checksum(String),
}

/// Every set's checksums by step, as the file holds them, in order.
type Checksums = BTreeMap<String, BTreeMap<String, String>>;

/// The approved answers under a folder.
pub(super) struct ApprovedAnswers {
    root: PathBuf,
}

impl ApprovedAnswers {
    pub(super) fn at(root: PathBuf) -> ApprovedAnswers {
        ApprovedAnswers { root }
    }

    /// Where a set's notes are stored, from the set's place as the answers name it: the notes' suffix in place of a
    /// set's, or added to a file that is no set.
    fn notes_path(&self, key: &str) -> PathBuf {
        let place = self.root.join(key);
        if is_set(key) {
            return place.with_extension(NOTES_SUFFIX);
        }
        let mut named = place.into_os_string();
        named.push(".");
        named.push(NOTES_SUFFIX);
        PathBuf::from(named)
    }

    fn checksums(&self) -> Checksums {
        let Ok(text) = std::fs::read_to_string(self.root.join(CHECKSUMS)) else {
            return Checksums::new();
        };
        let Ok(Data::Map(sets)) = load(&text) else {
            return Checksums::new();
        };
        sets.into_iter().filter_map(set_checksums).collect()
    }

    /// Store every set's checksums, the sets and each set's steps in order, so that a change is a line of its own,
    /// laid out as Python's json.dumps with an indent of one writes them.
    fn write_checksums(&self, checksums: &Checksums) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.root)?;
        std::fs::write(self.root.join(CHECKSUMS), checksums_text(checksums))
    }

    /// The answer approved for a step on a set: its text, or its checksum where that alone is stored; none where no
    /// answer of any step was approved for the set.
    pub(super) fn approved(&self, key: &str, step: &str, set_bytes: &[u8]) -> Option<StoredAnswer> {
        let checksums = self.checksums();
        let steps = checksums.get(key)?;
        if step == commands::RENDER {
            let text = std::fs::read_to_string(self.notes_path(key)).ok()?;
            return Some(StoredAnswer::Text(
                text.strip_suffix(NEWLINE).unwrap_or(&text).to_string(),
            ));
        }
        if let Some(digest) = steps.get(step) {
            return Some(StoredAnswer::Checksum(digest.clone()));
        }
        if SET_STEPS.contains(&step) {
            return set_as_answer(key, set_bytes).map(StoredAnswer::Text);
        }
        None
    }

    /// Store answers as approved for a step, each for the set it is given beside, in place of the step's earlier
    /// answer for that set, which goes where the step no longer applies to the set.
    pub(super) fn record(&self, step: &str, approvals: &[Approval]) -> std::io::Result<()> {
        let mut checksums = self.checksums();
        for approval in approvals {
            let steps = checksums.entry(approval.key.clone()).or_default();
            steps.remove(step);
            let Some(answer) = &approval.answer else {
                continue;
            };
            if step == commands::RENDER {
                self.write_notes(&approval.key, answer)?;
            } else if !SET_STEPS.contains(&step) || !is_set_text(approval, answer) {
                steps.insert(step.to_string(), sha512_hex(answer.as_bytes()));
            }
        }
        self.write_checksums(&checksums)
    }

    /// Store a set's rendered notes whole, beside where its checksums are kept.
    fn write_notes(&self, key: &str, notes: &str) -> std::io::Result<()> {
        let path = self.notes_path(key);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(&path, format!("{notes}{NEWLINE}"))
    }
}

/// One set's checksums from the file's data, or none where they are not a mapping of texts.
fn set_checksums((key, steps): (Data, Data)) -> Option<(String, BTreeMap<String, String>)> {
    let (Data::Text(key), Data::Map(steps)) = (key, steps) else {
        return None;
    };
    let read = steps.into_iter().filter_map(|pair| match pair {
        (Data::Text(step), Data::Text(digest)) => Some((step, digest)),
        _ => None,
    });
    Some((key, read.collect()))
}

/// A set's own text as a step prints it, without its last line end, or none for a file that is no set.
fn set_as_answer(key: &str, set_bytes: &[u8]) -> Option<String> {
    if !is_set(key) {
        return None;
    }
    let text = String::from_utf8_lossy(set_bytes);
    Some(text.strip_suffix(NEWLINE).unwrap_or(&text).to_string())
}

/// Whether an approved answer is the set's own text, which is then the answer and needs no checksum.
fn is_set_text(approval: &Approval, answer: &str) -> bool {
    set_as_answer(&approval.key, &approval.bytes).as_deref() == Some(answer)
}

/// Whether a place the answers name is a set, and not a MIDI file the import reads.
fn is_set(key: &str) -> bool {
    Path::new(key)
        .extension()
        .is_some_and(|suffix| suffix == SET_SUFFIX)
}

/// The checksums as Python's json.dumps writes them with an indent of one, and a line end.
fn checksums_text(checksums: &Checksums) -> String {
    let sets = checksums
        .iter()
        .map(|(key, steps)| (Data::text(key), steps_data(steps)))
        .collect();
    format!("{}{NEWLINE}", json_laid_out(&Data::Map(sets)))
}

/// One set's checksums as data, each step's name beside its digest.
fn steps_data(steps: &BTreeMap<String, String>) -> Data {
    let pairs = steps
        .iter()
        .map(|(step, digest)| (Data::text(step), Data::text(digest)))
        .collect();
    Data::Map(pairs)
}
