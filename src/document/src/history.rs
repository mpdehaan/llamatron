// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and redo, of the open set and of an object filled in before it changes the set, and the items they rename in the
//! set.

use std::collections::VecDeque;

use llamatron_model::file::constants::file_format;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::setlist::Setlist;

pub(crate) const HISTORY_DEPTH: usize = 100;

/// A step of the history: a copy of the set's objects, and the song open.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Snapshot {
    pub(crate) set: Setlist,
    pub(crate) song: String,
}

/// Where a gesture began in a history, so that every change it makes joins one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GestureStart(u64);

/// A thing a person changes as it stands, with the steps back to how it stood before and forward again: the open set,
/// or an object a person fills in before it changes the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History<T> {
    current: T,
    undo: VecDeque<T>,
    redo: Vec<T>,
    /// The steps made so far, which an undo never lowers.
    pub(crate) steps_made: u64,
    continues_last_step: bool,
}

const SETLIST_SECTIONS: [&str; 12] = [
    file_format::SetSectionWords::SCALES,
    file_format::SetSectionWords::PATTERNS,
    generators::ARPS,
    generators::CHORDS,
    generators::ACCOMPANIMENTS,
    generators::HOCKETS,
    generators::MUSICIANS,
    generators::PHRASINGS,
    generators::SHAPES,
    generators::TIMINGS,
    file_format::SetSectionWords::GROOVES,
    file_format::SetSectionWords::SONGS,
];

impl<T> History<T> {
    /// The history of a thing as it now stands, with no step yet.
    pub fn new(current: T) -> History<T> {
        History {
            current,
            undo: VecDeque::new(),
            redo: Vec::new(),
            steps_made: 0,
            continues_last_step: false,
        }
    }

    /// The thing as it now stands.
    pub fn current(&self) -> &T {
        &self.current
    }

    /// The thing as it now stands, for what is changed of it with no step, such as the song a person looks at.
    pub(crate) fn current_mut(&mut self) -> &mut T {
        &mut self.current
    }

    /// Every copy the history holds: the thing as it now stands, and as each step back and forward again makes it.
    pub(crate) fn copies_mut(&mut self) -> impl Iterator<Item = &mut T> {
        std::iter::once(&mut self.current).chain(&mut self.undo).chain(&mut self.redo)
    }

    /// Record the thing as a change left it: a step, or part of the last step where the change continues that; whether
    /// it changed anything. A change to the same, as the caller compares, makes no step, and a step continued back to
    /// where it began is no step any more.
    pub fn record(&mut self, changed: T, is_same: impl Fn(&T, &T) -> bool) -> bool {
        let continues = std::mem::take(&mut self.continues_last_step);
        let before = std::mem::replace(&mut self.current, changed);
        if is_same(&before, &self.current) {
            return false;
        }
        match self.undo.back().filter(|_| continues) {
            Some(start) if is_same(start, &self.current) => {
                self.undo.pop_back();
                self.steps_made -= 1;
                return false;
            }
            Some(_) => {}
            None => self.add_step(before),
        }
        self.redo.clear();
        true
    }

    /// Forget every step, the thing left as it stands.
    pub fn start_over(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.continues_last_step = false;
    }

    /// Add a step back to how the thing stood, the oldest step dropped where there are too many.
    fn add_step(&mut self, before: T) {
        if self.undo.len() == HISTORY_DEPTH {
            self.undo.pop_front();
        }
        self.undo.push_back(before);
        self.steps_made += 1;
    }

    /// Whether the next change joins the last step.
    pub(crate) fn is_continuing(&self) -> bool {
        self.continues_last_step
    }

    /// The mark of a gesture, such as digits typed or a drag, starting now.
    pub fn gesture_start(&self) -> GestureStart {
        GestureStart(self.steps_made)
    }

    /// Join the next change to a gesture's one step, once the gesture has made one.
    pub fn continue_gesture(&mut self, start: GestureStart) {
        if self.steps_made > start.0 {
            self.continues_last_step = true;
        }
    }

    /// Whether there is a step to go back.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether there is a step to go forward again.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Go back a step; the thing as it then stands, none where there is no step.
    pub fn undo(&mut self) -> Option<&T> {
        let before = self.undo.pop_back()?;
        self.redo.push(std::mem::replace(&mut self.current, before));
        Some(&self.current)
    }

    /// Go forward again a step undone; the thing as it then stands, none where there is no such step.
    pub fn redo(&mut self) -> Option<&T> {
        let after = self.redo.pop()?;
        self.undo.push_back(std::mem::replace(&mut self.current, after));
        Some(&self.current)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Renames {
    pub(crate) named: Vec<(String, String, String)>,
    /// Indexed by the old index of each scene. Empty if no scene moved.
    moved_scenes: Vec<usize>,
}

impl Renames {
    /// Follow a name through a rename of its section's item, where one was made.
    pub fn follow(&self, name: &mut String, section: &str) {
        if let Some(new) = self.new_name(section, name) {
            *name = new.to_string();
        }
    }

    pub fn new_name(&self, section: &str, old: &str) -> Option<&str> {
        self.named
            .iter()
            .find(|(found, before, _)| found == section && before == old)
            .map(|(_, _, after)| after.as_str())
    }

    pub fn one(section: &str, old: &str, new: &str) -> Renames {
        Renames {
            named: vec![(section.to_string(), old.to_string(), new.to_string())],
            moved_scenes: Vec::new(),
        }
    }
}

pub(crate) fn renamed_items(leaving: &Snapshot, arriving: &Snapshot) -> Renames {
    let mut renames = Renames::default();
    for section in SETLIST_SECTIONS {
        let before = leaving.set.items(section);
        let after = arriving.set.items(section);
        add_renames(&mut renames, section, before, after);
    }
    let before = leaving.set.song(&arriving.song);
    let after = arriving.set.song(&arriving.song);
    if let (Some(before), Some(after)) = (before, after) {
        renames.moved_scenes = moved_scenes(before.scenes(), after.scenes());
    }

    renames
}

/// The items renamed between two lists of the same length: those that kept their place and their content.
fn add_renames<T: PartialEq>(
    renames: &mut Renames,
    section: &str,
    before: &[(String, T)],
    after: &[(String, T)],
) {
    if before.len() != after.len() {
        return;
    }
    for ((old, old_item), (new, new_item)) in before.iter().zip(after) {
        if old != new && old_item == new_item {
            renames.named.push((section.to_string(), old.clone(), new.clone()));
        }
    }
}

fn moved_scenes<T: PartialEq>(before: &[T], after: &[T]) -> Vec<usize> {
    if before == after || before.len() != after.len() {
        return Vec::new();
    }
    // A scene that did not move keeps its index, even if an identical scene did.
    let mut taken: Vec<bool> = before.iter().zip(after).map(|(old, new)| old == new).collect();
    let mut new_indexes = Vec::new();
    for (index, scene) in before.iter().enumerate() {
        if after[index] == *scene {
            new_indexes.push(index);
            continue;
        }
        let Some(found) = (0..after.len()).find(|new| !taken[*new] && after[*new] == *scene) else {
            return Vec::new();
        };
        taken[found] = true;
        new_indexes.push(found);
    }
    new_indexes
}
