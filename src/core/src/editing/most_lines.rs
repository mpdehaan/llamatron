// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The most lines any column of an object can take over every combination of its choices that stepping them reaches,
//! so that a column whose rows come and go with a choice keeps the room of the most it can show, whatever the object
//! stands at, and nothing on its tab moves as a choice changes (3513 A, 7311 A); each answer stored for the part's
//! data, so that building a page again does not search again.

use std::any::TypeId;
use std::cell::RefCell;
use std::collections::VecDeque;

use crate::data::Data;
use crate::editing::column::Column;
use crate::editing::described::ObjectSetting;
use crate::editing::edited::SavedObject;
use crate::editing::facts::row_choices;
use crate::editing::plain::PlainValue;

/// A combination of the object's choices waiting to be looked at: the object, and, where a change of one choice
/// reached it, the rows shown before the change and that choice's row.
type Waiting<O> = (O, Option<(Vec<usize>, usize)>);

/// A combination of the object's choices as far as it decides what the object shows: the rows shown, and the values of
/// the choices among them found to change which rows show.
type Shown = (Vec<usize>, Vec<PlainValue>);

/// An object's columns as its layout lists them, each row by its place among them all.
struct LaidOut<O> {
    columns: Vec<Column<O, ()>>,
}

/// An answer worked out: the object's type, the data and starts it was searched from, and the most lines found.
struct MostLinesAnswer {
    object: TypeId,
    data: Data,
    starts: Data,
    most: usize,
}

/// How many answers are stored, the oldest given up first: room for every part of a few sounds.
const STORED_ANSWERS: usize = 64;

thread_local! {
    /// The answers last worked out on this thread, so that a page built again over a part unchanged since does not
    /// search again; a part changed in any value is searched afresh, as its data then differs.
    static ANSWERS: RefCell<VecDeque<MostLinesAnswer>> = const { RefCell::new(VecDeque::new()) };
}

/// The most lines any column of the object some data holds over its starts takes, its heading counted, over every
/// combination of its choices reached by stepping the choices it shows: the answer stored for that type, data and
/// starts, else searched and stored.
pub(crate) fn most_lines<O: SavedObject>(data: &Data, starts: &Data) -> usize {
    let object = TypeId::of::<O>();
    let is_same = |answer: &&MostLinesAnswer| {
        answer.object == object && answer.data == *data && answer.starts == *starts
    };
    let stored =
        ANSWERS.with_borrow(|answers| answers.iter().find(is_same).map(|answer| answer.most));
    if let Some(most) = stored {
        return most;
    }
    let most = searched_most_lines::<O>(data, starts);
    ANSWERS.with_borrow_mut(|answers| {
        if answers.len() == STORED_ANSWERS {
            answers.pop_front();
        }
        answers.push_back(MostLinesAnswer {
            object,
            data: data.clone(),
            starts: starts.clone(),
            most,
        });
    });
    most
}

/// The most lines, searched: two combinations alike in the rows they show and in the choices found to change which
/// rows show are counted as one; the search starts again with every such choice it finds, until it finds no more.
fn searched_most_lines<O: SavedObject>(data: &Data, starts: &Data) -> usize {
    let object = O::from_data_over(data, starts);
    let laid_out = LaidOut::of(&object);
    let mut deciding = Vec::new();
    loop {
        let (most, found) = laid_out.most_lines_reached(&object, &deciding);
        if found.len() == deciding.len() {
            return most;
        }
        deciding = found;
    }
}

impl<O: SavedObject> LaidOut<O> {
    /// An object's columns, tab by tab and band by band.
    fn of(object: &O) -> LaidOut<O> {
        let columns = object
            .tabs()
            .into_iter()
            .flat_map(|tab| tab.column_groups)
            .flat_map(|band| band.columns)
            .collect();
        LaidOut { columns }
    }

    /// Every row, by its place.
    fn rows(&self) -> impl Iterator<Item = (usize, &ObjectSetting<O, ()>)> {
        self.columns.iter().flat_map(Column::settings).enumerate()
    }

    /// The most lines over the combinations stepping reaches from an object, those alike in the rows shown and the
    /// values of the deciding choices counted as one; with those choices and every other found to change which rows
    /// show.
    fn most_lines_reached(&self, object: &O, deciding: &[usize]) -> (usize, Vec<usize>) {
        let mut found = deciding.to_vec();
        let mut waiting: Vec<Waiting<O>> = vec![(object.clone(), None)];
        let mut reached: Vec<Shown> = Vec::new();
        let mut most = 0;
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
            most = most.max(self.lines(&object));
            let changed = self.with_each_choice_changed(&object, &shown);
            waiting.extend(
                changed.into_iter().map(|(object, row)| (object, Some((shown.clone(), row)))),
            );
            reached.push(combination);
        }
        (most, found)
    }

    /// The rows the object shows.
    fn shown(&self, object: &O) -> Vec<usize> {
        let shown = self.rows().filter(|(_, row)| row.is_visible(object, &()));
        shown.map(|(place, _)| place).collect()
    }

    /// The values of those of the shown rows a list names.
    fn values(&self, object: &O, shown: &[usize], named: &[usize]) -> Vec<PlainValue> {
        let rows = self.rows().filter(|(place, _)| shown.contains(place) && named.contains(place));
        rows.map(|(_, row)| row.value().effective(object)).collect()
    }

    /// The most lines a column takes as the object stands, its heading counted; a column showing no rows takes none.
    fn lines(&self, object: &O) -> usize {
        let lines = |column: &Column<O, ()>| {
            let shown = column.settings().filter(|row| row.is_visible(object, &())).count();
            (shown > 0).then(|| usize::from(column.heading.is_some()) + shown)
        };
        self.columns.iter().filter_map(lines).max().unwrap_or(0)
    }

    /// The object with each choice among the shown rows changed alone to each of its other values, with the choice's
    /// place; values the object refuses left out.
    fn with_each_choice_changed(&self, object: &O, shown: &[usize]) -> Vec<(O, usize)> {
        let rows = self.rows().filter(|(place, _)| shown.contains(place));
        let changed = rows.flat_map(|(place, row)| {
            let value = row.value();
            let current = value.effective(object);
            let choices = row_choices(row, object, &()).unwrap_or_default();
            let others = choices.into_iter().filter(move |choice| choice.value != current);
            others.filter_map(move |choice| {
                let mut changed = object.clone();
                value.store(&mut changed, &choice.value).ok().map(|()| (changed, place))
            })
        });
        changed.collect()
    }
}
