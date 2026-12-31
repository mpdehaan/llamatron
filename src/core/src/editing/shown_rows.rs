// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds which rows of an object can show together, by trying every choice that a person can reach from the object as it
//! is, so that a page can reserve the room of the most it can show.

use crate::editing::described::ObjectSetting;
use crate::editing::facts::row_choices;
use crate::editing::plain::PlainValue;

/// An object waiting to be looked at, and, where a change of one choice reached it, the rows shown before the change and
/// that choice's row.
type Waiting<O> = (O, Option<(Vec<usize>, usize)>);

/// The rows an object shows, and the values of the choices among them found to change which rows show.
type Shown = (Vec<usize>, Vec<PlainValue>);

/// The rows of a kind of object, each named by its index here, and where the object is.
pub(crate) struct ShownRowsSearch<'a, O, C> {
    rows: Vec<&'a ObjectSetting<O, C>>,
    context: &'a C,
}

impl<'a, O: Clone + 'static, C> ShownRowsSearch<'a, O, C> {
    pub(crate) fn new(
        rows: Vec<&'a ObjectSetting<O, C>>,
        context: &'a C,
    ) -> ShownRowsSearch<'a, O, C> {
        ShownRowsSearch { rows, context }
    }

    /// Each set of rows that shows for the object as it is, or once some of its choices are changed.
    pub(crate) fn every_shown(&self, object: &O) -> Vec<Vec<usize>> {
        // Trying every combination of every choice would take too long. Only the choices that change which rows show
        // matter, and they are not known at first: the search starts again with each one that it finds.
        let mut deciding = Vec::new();
        loop {
            let (every_shown, found) = self.shown_with(object, &deciding);
            if found.len() == deciding.len() {
                return every_shown;
            }
            deciding = found;
        }
    }

    /// The sets of rows reached where objects alike in their rows and in the values of the deciding choices are looked
    /// at once, and the deciding choices with every other one found on the way.
    fn shown_with(&self, object: &O, deciding: &[usize]) -> (Vec<Vec<usize>>, Vec<usize>) {
        let mut found = deciding.to_vec();
        let mut waiting: Vec<Waiting<O>> = vec![(object.clone(), None)];
        let mut reached: Vec<Shown> = Vec::new();
        let mut every_shown: Vec<Vec<usize>> = Vec::new();
        while let Some((object, before)) = waiting.pop() {
            let shown = self.shown(&object);
            let deciding_change = before.filter(|(shown_before, changed)| {
                *shown_before != shown && !found.contains(changed)
            });
            found.extend(deciding_change.map(|(_, changed)| changed));
            let combination = (shown.clone(), self.values(&object, &shown, deciding));
            if reached.contains(&combination) {
                continue;
            }
            let changed = self.with_each_choice_changed(&object, &shown);
            waiting.extend(
                changed.into_iter().map(|(object, row)| (object, Some((shown.clone(), row)))),
            );
            reached.push(combination);
            if !every_shown.contains(&shown) {
                every_shown.push(shown);
            }
        }
        (every_shown, found)
    }

    fn shown(&self, object: &O) -> Vec<usize> {
        let shown = self.rows.iter().enumerate();
        shown.filter(|(_, row)| row.is_visible(object, self.context)).map(|(at, _)| at).collect()
    }

    fn values(&self, object: &O, shown: &[usize], named: &[usize]) -> Vec<PlainValue> {
        let rows = shown.iter().filter(|row| named.contains(row));
        rows.map(|row| self.rows[*row].value().effective(object)).collect()
    }

    /// The object with each choice among the shown rows changed alone to each of its other values, with the choice's
    /// row; values that the object refuses are left out.
    fn with_each_choice_changed(&self, object: &O, shown: &[usize]) -> Vec<(O, usize)> {
        let changed = shown.iter().flat_map(|index| {
            let row = self.rows[*index];
            let value = row.value();
            let current = value.effective(object);
            let choices = row_choices(row, object, self.context).unwrap_or_default();
            let others = choices.into_iter().filter(move |choice| choice.value != current);
            others.filter_map(move |choice| {
                let mut changed = object.clone();
                value.store(&mut changed, &choice.value).ok().map(|()| (changed, *index))
            })
        });
        changed.collect()
    }
}
