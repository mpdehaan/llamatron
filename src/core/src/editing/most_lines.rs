// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The most lines that any column of an object can take, whatever is chosen in it, so that a page can reserve them and
//! nothing on it moves when a choice changes. Answers are cached, since a page is described again at every key.

use std::any::TypeId;
use std::cell::RefCell;
use std::collections::VecDeque;

use crate::data::Data;
use crate::editing::column::Column;
use crate::editing::edited::SavedObject;
use crate::editing::shown_rows::ShownRowsSearch;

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
    static ANSWERS: RefCell<VecDeque<MostLinesAnswer>> = const { RefCell::new(VecDeque::new()) };
}

/// The most lines of a column of the object that some data has over its starts, its heading counted.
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

fn searched_most_lines<O: SavedObject>(data: &Data, starts: &Data) -> usize {
    let object = O::from_data_over(data, starts);
    let groups = object.tabs().into_iter().flat_map(|tab| tab.column_groups);
    let columns: Vec<Column<O, ()>> = groups.flat_map(|group| group.columns).collect();
    let rows = columns.iter().flat_map(Column::settings).collect();
    let every_shown = ShownRowsSearch::new(rows, &()).every_shown(&object);
    every_shown.iter().map(|shown| tallest_column(&columns, shown)).max().unwrap_or(0)
}

/// The lines of the tallest column where some rows show, each by its index among the rows of all columns; a column that
/// shows no row takes none.
fn tallest_column<O>(columns: &[Column<O, ()>], shown: &[usize]) -> usize {
    let mut first = 0;
    let mut tallest = 0;
    for column in columns {
        let after = first + column.settings().count();
        let rows = shown.iter().filter(|row| (first..after).contains(row)).count();
        if rows > 0 {
            tallest = tallest.max(usize::from(column.heading.is_some()) + rows);
        }
        first = after;
    }
    tallest
}
