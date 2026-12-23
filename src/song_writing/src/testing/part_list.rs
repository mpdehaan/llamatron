// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part of a subgenre's declaration, by name, with the other things the subgenre could say there; and the list the
//! parts are gathered in.

use llamatron_core::editing::word::ClosedSet;

use super::constants::{BETWEEN_NAMES, ENTRY};
use crate::genres::SUBGENRES;
use crate::shares::{Weighted, WeightedChoices};
use crate::subgenre::Subgenre;

/// One other thing a subgenre could say: what it changes in a copy of the subgenre.
pub(super) type Change = Box<dyn Fn(&mut Subgenre) + Send + Sync>;

pub(super) fn change(change: impl Fn(&mut Subgenre) + Send + Sync + 'static) -> Change {
    Box::new(change)
}

/// A list a test made, for as long as the tests run, as a subgenre's own lists last.
pub(super) fn for_good<T>(made: Vec<T>) -> &'static [T] {
    Vec::leak(made)
}

/// A list without the entry at a place.
pub(super) fn without_place<T: Clone>(list: &[T], place: usize) -> &'static [T] {
    let rest = list.iter().enumerate().filter(|(other, _)| *other != place);
    for_good(rest.map(|(_, entry)| entry.clone()).collect())
}

/// A part of a subgenre's declaration: a field, or an entry, a strength or a state inside one.
pub struct StylePart {
    style: &'static Subgenre,
    path: Vec<String>,
    changes: Vec<Change>,
}

impl StylePart {
    /// The part's name, the field first: "contrast, sustained notes". The levels a player's states start at are one row
    /// of the declaration, and have one name.
    pub fn name(&self) -> String {
        match self.path.as_slice() {
            [player @ .., _, last] if last == ENTRY => {
                [player.join(BETWEEN_NAMES), last.clone()].join(BETWEEN_NAMES)
            }
            path => path.join(BETWEEN_NAMES),
        }
    }

    /// Whether the part stands inside another, as an entry stands inside its list.
    pub fn is_inside(&self, other: &StylePart) -> bool {
        self.path.len() > other.path.len() && self.path.starts_with(&other.path)
    }

    /// The same subgenre saying something else in this part, once for each other thing it could say.
    pub fn others(&self) -> impl Iterator<Item = &'static Subgenre> + '_ {
        self.changes.iter().map(|change| {
            let mut other = self.style.clone();
            change(&mut other);
            let other: &'static Subgenre = Box::leak(Box::new(other));
            other
        })
    }
}

/// A part's path from its names.
pub(super) fn path(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// A path with one name more.
pub(super) fn inside(path: &[String], name: impl Into<String>) -> Vec<String> {
    [path.to_vec(), vec![name.into()]].concat()
}

/// A closed set's value by its word.
pub(super) fn word_of<T: ClosedSet>(value: &T) -> String {
    value.word().to_string()
}

/// A list of a subgenre: its entries, the lists other subgenres have in its place, and what an entry is called.
pub(super) struct ListPart<T: 'static> {
    pub(super) entries: &'static [Weighted<T>],
    pub(super) elsewhere: Vec<&'static [Weighted<T>]>,
    pub(super) name: fn(&T) -> String,
}

impl<T: PartialEq> ListPart<T> {
    /// Whether another list holds the same values in the same order.
    fn is_alike(&self, other: &[Weighted<T>]) -> bool {
        let values = self.entries.iter().map(|entry| &entry.value);
        values.eq(other.iter().map(|entry| &entry.value))
    }
}

/// The parts found so far of a subgenre, each part after the one it stands inside.
pub(super) struct PartList {
    pub(super) style: &'static Subgenre,
    pub(super) parts: Vec<StylePart>,
}

impl PartList {
    /// Adds a part, unless there is nothing else the subgenre could say there.
    pub(super) fn add(&mut self, path: Vec<String>, changes: Vec<Change>) {
        if !changes.is_empty() {
            self.parts.push(StylePart { style: self.style, path, changes });
        }
    }

    /// Adds a part that is one of some values, held in a field.
    pub(super) fn add_choice<T: Copy + PartialEq + Send + Sync + 'static>(
        &mut self,
        path: Vec<String>,
        every: &[T],
        field: impl Fn(&mut Subgenre) -> &mut T + Copy + Send + Sync + 'static,
    ) {
        let current = *field(&mut self.style.clone());
        let others = every.iter().copied().filter(|other| *other != current);
        self.add(path, others.map(|other| change(move |style| *field(style) = other)).collect());
    }

    /// Adds a list as a whole and each of its entries: the list as other subgenres have it, and the list without the
    /// entry, where it has more than one.
    pub(super) fn add_list<T: Clone + PartialEq + Send + Sync + 'static>(
        &mut self,
        path: &[String],
        list: &ListPart<T>,
        set: impl Fn(&mut Subgenre, &'static [Weighted<T>]) + Copy + Send + Sync + 'static,
    ) {
        let with = |entries: &'static [Weighted<T>]| change(move |style| set(style, entries));
        let elsewhere = list.elsewhere.iter().filter(|other| !list.is_alike(other));
        self.add(path.to_vec(), elsewhere.map(|other| with(other)).collect());
        if list.entries.len() == 1 {
            return;
        }
        for (place, entry) in list.entries.iter().enumerate() {
            let rest = with(without_place(list.entries, place));
            self.add(inside(path, (list.name)(&entry.value)), vec![rest]);
        }
    }

    /// Adds a list that is a field of the subgenre, where the subgenre states it.
    pub(super) fn add_field_list<T: Clone + PartialEq + Send + Sync + 'static>(
        &mut self,
        field_name: &str,
        name: fn(&T) -> String,
        field: fn(&mut Subgenre) -> Option<&mut WeightedChoices<T>>,
    ) {
        let entries_of =
            |style: &Subgenre| field(&mut style.clone()).map(|stated| stated.entries());
        let Some(entries) = entries_of(self.style) else {
            return;
        };
        let elsewhere = SUBGENRES.iter().filter_map(|style| entries_of(style)).collect();
        let list = ListPart { entries, elsewhere, name };
        self.add_list(&path(&[field_name]), &list, move |style, entries| {
            restate(field(style), entries);
        });
    }
}

/// Puts other entries in a list a subgenre states; one it does not state stays unstated.
fn restate<T>(stated: Option<&mut WeightedChoices<T>>, entries: &'static [Weighted<T>]) {
    if let Some(stated) = stated {
        *stated = WeightedChoices::new(entries);
    }
}
