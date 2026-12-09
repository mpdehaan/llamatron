// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The retired program's answers, frozen in development/py_legacy/frozen_test_data/answers/ before it was retired: for
//! each step, an index naming each set's bytes by their SHA-256, and each set's answer compressed beside it.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use llamatron_exporters::constants::export_kinds;
use llamatron_model::file::data::loading::load;
use llamatron_model::file::data::Data;

use crate::digests::sha256_hex;

const INDEX: &str = "index.json";
const ANSWER_SUFFIX: &str = ".json.gz";
/// The frozen sets saved in a layout llamatron no longer reads, whose migrations were removed while no older file needs
/// opening: counted apart, as a set changed since the freeze is.
const OLDER_LAYOUTS: [&str; 8] = [
    "test_data/migrations/arp_before_lists.yml",
    "test_data/migrations/arp_now.yml",
    "test_data/migrations/out_of_range_before_lists.yml",
    "test_data/sample_sets/generator_without_plugin.yml",
    "test_data/song_wizard_inputs/aunt_clara.yml",
    "test_data/song_wizard_inputs/rick_rolling.yml",
    "test_data/song_wizard_inputs/three_hour_tour.yml",
    "test_data/wizard_songs/rock_everything.yml",
];

/// What the frozen answers hold for a set at a step.
pub(super) enum Frozen {
    /// The retired program's answer.
    Answer(String),
    /// The step is not one for the set.
    NotApplicable,
    /// The set is not the file the answer was frozen for, or the step is llamatron's own.
    Changed,
    /// The set was saved in a layout llamatron no longer reads.
    Older,
}

/// One step's frozen answers.
pub(super) struct FrozenStep {
    folder: PathBuf,
    step: String,
    index: BTreeMap<String, String>,
}

impl FrozenStep {
    /// A step's frozen answers under the answers' folder; none for the WAV step, which the retired program never had.
    pub(super) fn of(answers: PathBuf, step: &str) -> FrozenStep {
        let index = if step == export_kinds::WAV {
            BTreeMap::new()
        } else {
            read_index(&answers.join(step).join(INDEX))
        };
        FrozenStep {
            folder: answers,
            step: step.to_string(),
            index,
        }
    }

    /// What the frozen answers hold for a set, named by its place as they name it, with its bytes as they stand.
    pub(super) fn answer(&self, key: &str, bytes: &[u8]) -> Frozen {
        if OLDER_LAYOUTS.contains(&key) {
            return Frozen::Older;
        }
        if self.index.get(key) != Some(&sha256_hex(bytes)) {
            return Frozen::Changed;
        }
        let path = self
            .folder
            .join(&self.step)
            .join(format!("{key}{ANSWER_SUFFIX}"));
        let mut text = String::new();
        let read = std::fs::File::open(&path)
            .and_then(|file| GzDecoder::new(file).read_to_string(&mut text));
        match read.ok().and_then(|_| load(&text).ok()) {
            Some(Data::Text(answer)) => Frozen::Answer(answer),
            _ => Frozen::NotApplicable,
        }
    }
}

/// The index of a step's frozen sets, each set's place and its bytes' SHA-256; empty where there is none.
fn read_index(path: &Path) -> BTreeMap<String, String> {
    let Some(Data::Map(pairs)) = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| load(&text).ok())
    else {
        return BTreeMap::new();
    };
    pairs
        .into_iter()
        .filter_map(|pair| match pair {
            (Data::Text(key), Data::Text(digest)) => Some((key, digest)),
            _ => None,
        })
        .collect()
}
