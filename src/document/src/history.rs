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

/// A gesture going on, such as a drag, whose changes are one step made as it ends.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Gesture<T> {
    /// The thing as it was before the gesture's first change; none until it makes one.
    before: Option<T>,
}

/// A thing a person changes, as it is now, with the steps back to how it was before and forward again: the open set, or
/// an object a person fills in before it changes the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History<T> {
    current: T,
    pub(crate) undo: VecDeque<T>,
    redo: Vec<T>,
    gesture: Option<Gesture<T>>,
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
    /// The history of a thing as it is now, with no step yet.
    pub fn new(current: T) -> History<T> {
        History { current, undo: VecDeque::new(), redo: Vec::new(), gesture: None }
    }

    /// The thing as it is now.
    pub fn current(&self) -> &T {
        &self.current
    }

    /// The thing as it is now, for what is changed of it with no step, such as the song a person looks at.
    pub(crate) fn current_mut(&mut self) -> &mut T {
        &mut self.current
    }

    /// Every copy the history contains: the thing as it is now, as it was before the gesture going on, and as each step
    /// back and forward again makes it.
    pub(crate) fn copies_mut(&mut self) -> impl Iterator<Item = &mut T> {
        let before = self.gesture.as_mut().and_then(|gesture| gesture.before.as_mut());
        std::iter::once(&mut self.current).chain(before).chain(&mut self.undo).chain(&mut self.redo)
    }

    /// Record the thing as a change left it: a step, or part of the step the gesture going on makes as it ends; whether
    /// it changed anything. A change to the same, as the caller compares, makes no step.
    pub fn record(&mut self, changed: T, is_same: impl Fn(&T, &T) -> bool) -> bool {
        let before = std::mem::replace(&mut self.current, changed);
        if is_same(&before, &self.current) {
            return false;
        }
        match &mut self.gesture {
            Some(gesture) => {
                gesture.before.get_or_insert(before);
            }
            None => self.add_step(before),
        }
        true
    }

    /// Forget every step and the gesture going on, the thing left as it is.
    pub fn start_over(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.gesture = None;
    }

    /// Add a step back to how the thing was, after which there is none forward, the oldest step dropped where there are
    /// too many.
    fn add_step(&mut self, before: T) {
        if self.undo.len() == HISTORY_DEPTH {
            self.undo.pop_front();
        }
        self.undo.push_back(before);
        self.redo.clear();
    }

    /// Begin a gesture: every change recorded until it ends is part of one step.
    pub fn begin_gesture(&mut self) {
        self.gesture = Some(Gesture { before: None });
    }

    /// End the gesture going on, where one is: its changes are one step, or none where the thing is, as the caller
    /// compares, as it was before them.
    pub fn end_gesture(&mut self, is_same: impl Fn(&T, &T) -> bool) {
        let before = self.gesture.take().and_then(|gesture| gesture.before);
        if let Some(before) = before.filter(|before| !is_same(before, &self.current)) {
            self.add_step(before);
        }
    }

    /// Put the thing back as it was before the gesture going on, which continues.
    pub fn revert_gesture(&mut self) {
        let before = self.gesture.as_mut().and_then(|gesture| gesture.before.take());
        if let Some(before) = before {
            self.current = before;
        }
    }

    /// Whether a gesture is going on.
    pub fn is_in_gesture(&self) -> bool {
        self.gesture.is_some()
    }

    /// Whether the gesture going on has made a change, whose step is made as it ends.
    pub(crate) fn has_changed_in_gesture(&self) -> bool {
        self.gesture.as_ref().is_some_and(|gesture| gesture.before.is_some())
    }

    /// Whether there is a step to go back, the one of the gesture going on included.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.has_changed_in_gesture()
    }

    /// Whether there is a step to go forward again.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty() && !self.has_changed_in_gesture()
    }

    /// Go back a step; the thing as it then is, none where there is no step.
    pub fn undo(&mut self) -> Option<&T> {
        let before = self.undo.pop_back()?;
        self.redo.push(std::mem::replace(&mut self.current, before));
        Some(&self.current)
    }

    /// Go forward again a step undone; the thing as it then is, none where there is no such step.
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
