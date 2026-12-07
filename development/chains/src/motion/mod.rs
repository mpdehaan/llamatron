// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The melodic motion of the corpus: every listed collection's scores are read once, each movement's melody counted
//! for how it steps, leaps, turns back and ends, its opening theme apart from the rest, and the counts printed by
//! collection, by period and for all; then the short figures common across pieces and composers. Nothing of a single
//! score is kept or printed.

pub(crate) mod collections;
pub(crate) mod counts;
pub(crate) mod figure_counts;
pub(crate) mod melody;
pub(crate) mod report;

use std::path::{Path, PathBuf};

use crate::figures::figures_of;
use crate::kern::read_score;
use crate::motion::collections::{collection_place, Collection, COLLECTIONS};
use crate::motion::counts::MotionCounts;
use crate::motion::figure_counts::{FigureCounts, PieceFigures};
use crate::motion::melody::{melody_of, Melody, MelodyNote};
use crate::motion::report::motion_report;
use crate::names::KERN_ENDING;

/// The counts of one group of scores: its opening themes, the rest, and how many moments it read and left out.
#[derive(Clone, Debug, Default)]
pub(crate) struct GroupCounts {
    pub(crate) theme: MotionCounts,
    pub(crate) rest: MotionCounts,
    pub(crate) moments_read: u64,
    pub(crate) moments_left_out: u64,
}

impl GroupCounts {
    fn add_melody(&mut self, melody: &Melody) {
        self.moments_read += melody.moments_read;
        self.moments_left_out += melody.moments_left_out;
        let (mut theme_pitches, mut rest_pitches) = (Vec::new(), Vec::new());
        for phrase in &melody.phrases {
            let (theme, rest): (Vec<MelodyNote>, Vec<MelodyNote>) =
                phrase.iter().partition(|note| note.in_theme);
            self.theme.add_phrase(&theme, melody.middle);
            self.rest.add_phrase(&rest, melody.middle);
            theme_pitches.extend(theme.iter().map(|note| note.pitch));
            rest_pitches.extend(rest.iter().map(|note| note.pitch));
        }
        self.theme.add_piece(span_of(&theme_pitches));
        self.rest.add_piece(span_of(&rest_pitches));
    }

    pub(crate) fn add(&mut self, other: &GroupCounts) {
        self.theme.add(&other.theme);
        self.rest.add(&other.rest);
        self.moments_read += other.moments_read;
        self.moments_left_out += other.moments_left_out;
    }
}

/// The counts of each listed collection, in the list's order, and the figures of them all.
pub(crate) struct CorpusCounts {
    pub(crate) collections: Vec<GroupCounts>,
    pub(crate) figures: FigureCounts,
}

impl CorpusCounts {
    /// The collections with their counts.
    pub(crate) fn by_collection(&self) -> impl Iterator<Item = (&Collection, &GroupCounts)> {
        COLLECTIONS.iter().zip(&self.collections)
    }
}

/// The report of the corpus's melodic motion, measured from every score under a folder.
pub(crate) fn measure_corpus(root: &Path) -> Result<Vec<String>, String> {
    let mut corpus = CorpusCounts {
        collections: vec![GroupCounts::default(); COLLECTIONS.len()],
        figures: FigureCounts::default(),
    };
    for (piece, path) in score_paths(root)?.iter().enumerate() {
        let Some(collection) = collection_of(root, path) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        let score = read_score(&text);
        let melody = melody_of(&score);
        corpus.collections[collection].add_melody(&melody);
        corpus.figures.add_piece(&PieceFigures {
            score: &score,
            figures: &figures_of(&score).figures,
            melody: &melody,
            piece,
            collection,
        });
    }
    Ok(motion_report(&corpus))
}

/// The listed collection a score is in: the first folder of its path under the corpus's.
fn collection_of(root: &Path, path: &Path) -> Option<usize> {
    let folder = path.strip_prefix(root).ok()?.components().next()?;
    collection_place(folder.as_os_str().to_str()?)
}

/// Every **kern score under a folder, at any depth.
fn score_paths(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder).map_err(|problem| problem.to_string())?;
        for path in entries.flatten().map(|entry| entry.path()) {
            sort_path(path, &mut paths, &mut folders);
        }
    }
    paths.sort();
    Ok(paths)
}

/// A path found while walking: a folder to walk, or a **kern score to read.
fn sort_path(path: PathBuf, paths: &mut Vec<PathBuf>, folders: &mut Vec<PathBuf>) {
    if path.is_dir() {
        folders.push(path);
        return;
    }
    let is_kern = path.extension().is_some_and(|ending| ending == KERN_ENDING);
    if is_kern {
        paths.push(path);
    }
}

/// The span from the lowest pitch to the highest, or None where there are none.
fn span_of(pitches: &[i64]) -> Option<i64> {
    Some(pitches.iter().max()? - pitches.iter().min()?)
}
