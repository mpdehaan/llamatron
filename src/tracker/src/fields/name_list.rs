// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of names among a page's settings, such as a clip's patterns: a row a name, then a + row. ENTER opens a name,
//! Bksp takes it out of the list, and Move mode picks a row up, carries it with the arrows and puts it down, every
//! carry of one move making one undo step.

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_names::fill;
use llamatron_strings::{legends, marks, messages, named};

use crate::fields::built::At;
use crate::fields::controls::listed::ListedControl;
use crate::fields::declared_page::SettingsPage;
use crate::fields::field::Field;
use crate::fields::field_page::OwnKey;
use crate::fields::owner::Owner;
use crate::ui::app::App;
use crate::ui::stepping::Step;

/// A list of names an owner keeps in one setting: its label, what adding to it asks, what opening one of its names
/// does, by the name's place, and why its last name stays, where one must.
pub struct NameList<O> {
    pub setting: &'static str,
    pub label: &'static str,
    pub add: fn(&mut App, &O),
    pub open: fn(&mut App, &O, usize),
    pub last_stays: Option<&'static str>,
}

/// The names an owner lists in a setting, in the list's order.
pub fn listed_names<O: Owner>(app: &App, owner: &O, setting: &str) -> Vec<String> {
    let written = owner.written(&app.document, setting);
    let names = written.and_then(Data::as_list).unwrap_or(&[]);
    names.iter().map(Data::as_written).collect()
}

/// Store the names an owner lists in a setting.
pub fn write_names<O: Owner>(app: &mut App, owner: &O, setting: &str, names: &[String]) {
    let list = Data::List(names.iter().map(|name| Data::text(name)).collect());
    owner.write(app, setting, Some(list));
}

/// One row's name taken out of its owner's list.
#[derive(Clone)]
struct Removed<O> {
    owner: O,
    setting: &'static str,
    last_stays: Option<&'static str>,
    place: usize,
}

impl<O: Owner> Removed<O> {
    /// Take the name out of the list, which deletes nothing it names; the last name stays where the list says why.
    fn remove(&self, app: &mut App) {
        let mut names = listed_names(app, &self.owner, self.setting);
        match self.last_stays {
            Some(refusal) if names.len() <= 1 => app.refuse(refusal),
            _ => {
                names.remove(self.place);
                write_names(app, &self.owner, self.setting, &names);
            }
        }
    }
}

/// One name's row: ENTER opens it, Bksp takes it out of the list; the first row carries the list's label.
fn row<O: Owner>(list: &NameList<O>, owner: &O, place: usize, name: &str) -> Field {
    let label = if place == 0 { list.label } else { "" };
    let mut field = Field::custom(label, name).drawn_as(ListedControl::Name(place));
    field.enters = true;
    field.enter_what = legends::What::EDIT.to_string();
    field.clears = true;
    field.clear_what = legends::What::REMOVE.to_string();
    let open = list.open;
    let opened = owner.clone();
    field.handlers.open = Some(Rc::new(move |app| open(app, &opened, place)));
    let removed = Removed {
        owner: owner.clone(),
        setting: list.setting,
        last_stays: list.last_stays,
        place,
    };
    field.handlers.clear = Some(Rc::new(move |app| removed.remove(app)));
    field
}

/// The + row, where ENTER adds to the list.
fn add_row<O: Owner>(list: &NameList<O>, owner: &O) -> Field {
    let mut field = Field::custom("", marks::MSG_NEW_ROW).drawn_as(ListedControl::Add);
    field.enters = true;
    field.enter_what = legends::What::ADD.to_string();
    let add = list.add;
    let owner = owner.clone();
    field.handlers.open = Some(Rc::new(move |app| add(app, &owner)));
    field
}

/// The list's rows: a row a name, then the + row.
pub(crate) fn rows<O: Owner>(list: &NameList<O>, at: &At<'_, O>) -> Vec<Field> {
    let names = listed_names(at.app, at.owner, list.setting);
    let mut rows = Vec::new();
    for (place, name) in names.iter().enumerate() {
        rows.push(row(list, at.owner, place, name));
    }
    rows.push(add_row(list, at.owner));
    rows
}

/// The place in the list of the row under the cursor, where it is one of the list's names.
pub fn listed_place(row: Option<&Field>) -> Option<usize> {
    row?.list_place()
}

/// The row Move mode carries, by its place in the list, and whether it has moved, so that every carry of one move is
/// one undo step.
#[derive(Clone, Copy)]
struct Carried {
    place: usize,
    moved: bool,
}

/// What a page with a list of names keeps of Move mode: the row carried, and the step the cursor takes with it after a carry.
#[derive(Default)]
pub struct Moving {
    carried: Option<Carried>,
    follows: Option<Step>,
}

impl Moving {
    pub(crate) fn is_carrying(&self) -> bool {
        self.carried.is_some()
    }

    /// The step the cursor takes with the row carried, once asked.
    pub(crate) fn take_follows(&mut self) -> Option<Step> {
        self.follows.take()
    }
}

/// Say which name Move mode carries.
fn say_carried(app: &mut App, name: &str) {
    let row = named(messages::MSG_MOVING_ROW, &[(fill::NAME, name.into())]);
    let said = named(messages::MSG_MOVING, &[(fill::WHAT, row.as_str().into())]);
    app.say(&said);
}

/// Whether the page is carrying a row of its list, when only the keys that carry and put down work.
pub fn is_moving<P: SettingsPage>(page: &P, _app: &App, _row: Option<&Field>) -> bool {
    page.moving().is_some_and(Moving::is_carrying)
}

pub fn not_moving<P: SettingsPage>(page: &P, app: &App, row: Option<&Field>) -> bool {
    !is_moving(page, app, row)
}

/// Whether the cursor is on one of the list's names, with no row carried.
pub fn on_a_listed_name<P: SettingsPage>(page: &P, app: &App, row: Option<&Field>) -> bool {
    not_moving(page, app, row) && listed_place(row).is_some()
}

/// Pick up the name under the cursor, to carry it with the arrows.
pub fn pick_up<P: SettingsPage>(page: &mut P, app: &mut App, pressed: &OwnKey<'_>) {
    let Some(place) = listed_place(pressed.row) else {
        return;
    };
    let Some(moving) = page.moving_mut() else {
        return;
    };
    let not_moved = false;
    moving.carried = Some(Carried {
        place,
        moved: not_moved,
    });
    if let Some(row) = pressed.row {
        say_carried(app, row.value());
    }
}

/// Carry the picked-up name one place up or down its list.
pub fn carry<P: SettingsPage>(page: &mut P, app: &mut App, pressed: &OwnKey<'_>) {
    let owner = page.owner();
    let Some(list) = page.layout(app).list else {
        return;
    };
    let Some(moving) = page.moving_mut() else {
        return;
    };
    let Some(carried) = moving.carried else {
        return;
    };
    let mut names = listed_names(app, &owner, list.setting);
    let step = pressed.item.step_of(pressed.key);
    let offset = step.offset() as isize;
    let moved_to = carried.place.checked_add_signed(offset);
    let Some(to) = moved_to.filter(|to| *to < names.len()) else {
        return;
    };
    if carried.moved {
        app.document.continue_edit();
    }
    names.swap(carried.place, to);
    write_names(app, &owner, list.setting, &names);
    let moved = true;
    moving.carried = Some(Carried { place: to, moved });
    moving.follows = Some(step);
    say_carried(app, &names[to]);
}

/// Put the carried name down where it is.
pub fn put_down<P: SettingsPage>(page: &mut P, _app: &mut App, _pressed: &OwnKey<'_>) {
    if let Some(moving) = page.moving_mut() {
        moving.carried = None;
    }
}
