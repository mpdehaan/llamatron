// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object a page edits as data it is kept in, such as a part of an instrument's sound: the columns its rows show in,
//! each row's facts worked out from the data, and a value stored through a row's setter giving the data back. A front
//! end reaches every kind of such object through one Editor, whatever the object's type.

use crate::data::Data;
use crate::editing::column::{Column, ColumnHeading};
use crate::editing::described::{HasLayout, HasSettings, ObjectSetting};
use crate::editing::facts::ResolvedRow;
use crate::editing::most_lines::most_lines;
use crate::editing::plain::PlainValue;
use crate::editing::setting::SettingId;
use crate::editing::tab::Tab;
use crate::editing::tab_name::TabName;
use crate::editing::value_error::ValueError;

/// An object kept as data: read from it, written back to it, and described as tabs of rows standing in a context.
pub trait SavedObject<C = ()>: HasSettings {
    /// The object the data holds; a setting the data leaves out, or holds as something unreadable, plays its default.
    fn from_data(data: &Data) -> Self {
        Self::from_data_over(data, &Data::Null)
    }

    /// The object the data holds, standing on the values other data gives, such as a part's in its engine's part config: a
    /// setting the data leaves out plays the value given, else its default.
    fn from_data_over(data: &Data, starts: &Data) -> Self;

    /// The object as data, a setting held at what it plays when left out left out.
    fn to_data(&self) -> Data;

    fn tabs(&self) -> Vec<Tab<Self, C>>;
}

/// An object that lists its settings is edited through that one list.
impl<O: HasLayout<C>, C> SavedObject<C> for O {
    fn from_data_over(data: &Data, starts: &Data) -> O {
        let layout = O::settings_layout();
        O::of(layout.settings_of(data).over(layout.settings_of(starts)))
    }

    /// Its heading, then its settings in the file's order.
    fn to_data(&self) -> Data {
        let heading = O::heading().into_iter().map(|(word, value)| (Data::text(word), value));
        Data::Map(heading.chain(O::settings_layout().written(self.settings())).collect())
    }

    fn tabs(&self) -> Vec<Tab<O, C>> {
        O::layout().into_tabs()
    }
}

/// A row's place among its object's rows, tab by tab, band by band, column by column, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RowIndex(usize);

/// A column of rows the object shows as it is: which of its object's tabs it is on, from 0; its heading, none over the
/// rows its tab shows above its columns; each row shown, by its setting, with its facts; the rows of its settings that
/// the object does not show as it is, whose room a front end may leave; and whether it starts a new row of columns
/// under the row before.
pub struct VisibleColumn {
    pub tab: usize,
    pub heading: Option<ColumnHeading>,
    pub rows: Vec<ObjectRow>,
    pub hidden_rows: Vec<ObjectRow>,
    pub is_row_start: bool,
}

/// A row of a column: its place, its setting, and its facts, which say whether the object shows it.
pub struct ObjectRow {
    pub key: RowIndex,
    pub id: SettingId,
    pub facts: ResolvedRow,
}

/// How a front end edits an object kept as data, whatever the object's type, the object standing on the values other
/// data gives (nothing for none): the columns it shows, the most lines any of them can take over every combination of
/// its choices, a value stored through a row, giving the data back or why the object refused it, the words of its
/// settings in its file's order, and the names of its tabs.
#[derive(Clone, Copy)]
pub struct SavedObjectAccess {
    pub columns: fn(&Data, &Data) -> Vec<VisibleColumn>,
    pub most_lines: fn(&Data, &Data) -> usize,
    pub store: fn(&Data, &Data, RowIndex, &PlainValue) -> Result<Data, ValueError>,
    pub names: fn() -> Vec<&'static str>,
    pub tabs: fn() -> Vec<TabName>,
}

impl SavedObjectAccess {
    /// The editor of the objects of a type.
    pub const fn of<O: HasLayout>() -> SavedObjectAccess {
        SavedObjectAccess {
            columns: visible_columns::<O>,
            most_lines: most_lines::<O>,
            store: stored::<O>,
            names: O::names,
            tabs: tab_names::<O>,
        }
    }

    /// The settings of the object some data holds over its starts as it plays, in its file's order: each its own value,
    /// else the one it stands on, those both leave out left for the object to play at their defaults.
    pub fn effective(&self, data: &Data, starts: &Data) -> Vec<(&'static str, Data)> {
        let value =
            |name: &'static str| Some((name, data.get(name).or_else(|| starts.get(name))?.clone()));
        let valued = (self.names)().into_iter().filter_map(value);
        valued.filter(|(_, value)| !value.is_null()).collect()
    }
}

/// The names of the tabs that a type of object's layout places its settings on, in order.
fn tab_names<O: HasLayout>() -> Vec<TabName> {
    O::settings_layout().tab_placements().into_iter().map(|tab| tab.name).collect()
}

/// The columns of the object some data has over its starts, tab by tab, each with the rows it shows for the object as it
/// is.
fn visible_columns<O: SavedObject>(data: &Data, starts: &Data) -> Vec<VisibleColumn> {
    let object = O::from_data_over(data, starts);
    let mut first = 0;
    let mut columns = Vec::new();
    let every_group: Vec<_> = object
        .tabs()
        .into_iter()
        .enumerate()
        .flat_map(|(tab, placed)| placed.column_groups.into_iter().map(move |own| (tab, own)))
        .collect();
    for (tab, group) in every_group {
        for (at, column) in group.columns.into_iter().enumerate() {
            let every_row = rows_of(&column, &object, first);
            first += every_row.len();
            let (rows, hidden_rows) = every_row.into_iter().partition(|row| row.facts.is_visible);
            let is_row_start = group.is_row_start && at == 0;
            let heading = column.heading;
            columns.push(VisibleColumn { tab, heading, rows, hidden_rows, is_row_start });
        }
    }
    columns
}

/// The rows of a column, shown or not, with their facts for the object as it is, keyed by their places, the column's
/// first at a place.
fn rows_of<O: SavedObject>(column: &Column<O, ()>, object: &O, first: usize) -> Vec<ObjectRow> {
    let row = |(offset, row): (usize, &ObjectSetting<O, ()>)| ObjectRow {
        key: RowIndex(first + offset),
        id: row.id(),
        facts: ResolvedRow::of(row, object, &(), object),
    };
    column.settings().enumerate().map(row).collect()
}

/// The data of an object some data holds over its starts, with a value stored through the row of a setting; refused where
/// the object refuses it or holds no such row.
fn stored<O: SavedObject>(
    data: &Data,
    starts: &Data,
    key: RowIndex,
    plain: &PlainValue,
) -> Result<Data, ValueError> {
    let mut object = O::from_data_over(data, starts);
    let tabs = object.tabs();
    let row = tabs.iter().flat_map(Tab::settings).nth(key.0).ok_or_else(ValueError::wrong_kind)?;
    row.value().store(&mut object, plain)?;
    Ok(object.to_data())
}
