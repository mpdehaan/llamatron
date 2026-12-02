// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of names among a page's settings, such as a clip's patterns: a row a name, then a + row. ENTER opens a name,
//! Bksp takes it out of the list, and Move mode picks a row up, carries it with the arrows and puts it down, every
//! carry of one move making one undo step.

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_strings::{legends, marks};

use crate::fields::controls::listed::ListedControl;
use crate::fields::declared_page::SettingsPage;
use crate::fields::field::Field;
use crate::fields::field_builder::TargetContext;
use crate::fields::field_page::FormKeyPress;
use crate::fields::settings_target::SettingsTarget;
use crate::keys::stepping::Step;
use crate::page_core::app::App;
use crate::page_core::move_mode::{say_carried, MoveMode};

/// A list of names a target keeps in one setting: its label, what adding to it asks, and what opening one of its
/// names and taking one out of the list do, by the name's place.
pub struct NameList<T> {
    pub setting: &'static str,
    pub label: &'static str,
    pub add: fn(&mut App, &T),
    pub open: fn(&mut App, &T, usize),
    pub remove: fn(&mut App, &T, usize),
}

/// The names a target lists in a setting, in the list's order.
pub fn listed_names<T: SettingsTarget>(app: &App, target: &T, setting: &str) -> Vec<String> {
    let written = target.stored_value(&app.document, setting);
    let names = written.and_then(Data::as_list).unwrap_or(&[]);
    names.iter().map(Data::as_written).collect()
}

/// Store the names a target lists in a setting.
pub fn write_names<T: SettingsTarget>(app: &mut App, target: &T, setting: &str, names: &[String]) {
    let list = Data::List(names.iter().map(|name| Data::text(name)).collect());
    target.write(app, setting, Some(list));
}

/// One name's row: ENTER opens it, Bksp takes it out of the list; the first row carries the list's label.
fn row<T: SettingsTarget>(list: &NameList<T>, target: &T, place: usize, name: &str) -> Field {
    let label = if place == 0 { list.label } else { "" };
    let mut field = Field::of_control(label, name, ListedControl::Name(place));
    field.clear = Some(legends::What::REMOVE.to_string());
    let open = list.open;
    let opened = target.clone();
    field.handlers.open = Some(Rc::new(move |app| open(app, &opened, place)));
    let remove = list.remove;
    let removed = target.clone();
    field.handlers.clear = Some(Rc::new(move |app| remove(app, &removed, place)));
    field
}

/// The + row, where ENTER adds to the list.
fn add_row<T: SettingsTarget>(list: &NameList<T>, target: &T) -> Field {
    let mut field = Field::of_control("", marks::MSG_NEW_ROW, ListedControl::Add);
    let add = list.add;
    let target = target.clone();
    field.handlers.open = Some(Rc::new(move |app| add(app, &target)));
    field
}

/// The list's rows: a row a name, then the + row.
pub(crate) fn rows<T: SettingsTarget>(list: &NameList<T>, at: &TargetContext<'_, T>) -> Vec<Field> {
    let names = listed_names(at.app, at.target, list.setting);
    let mut rows = Vec::new();
    for (place, name) in names.iter().enumerate() {
        rows.push(row(list, at.target, place, name));
    }
    rows.push(add_row(list, at.target));
    rows
}

/// The place in the list of the row under the cursor, where it is one of the list's names.
pub fn listed_place(row: Option<&Field>) -> Option<usize> {
    row?.list_index()
}

/// What a page with a list of names keeps of Move mode: the mode, the place in the list of the row carried, and the
/// step the cursor takes with it after a carry.
#[derive(Default)]
pub struct MoveModeState {
    mode: MoveMode,
    place: usize,
    follows: Option<Step>,
}

impl MoveModeState {
    pub(crate) fn is_carrying(&self) -> bool {
        self.mode.is_carrying()
    }

    /// The step the cursor takes with the row carried, once asked.
    pub(crate) fn take_follows(&mut self) -> Option<Step> {
        self.follows.take()
    }
}

/// Whether the page is carrying a row of its list, when only the keys that carry and put down work.
pub fn is_moving<P: SettingsPage>(page: &P, _app: &App, _row: Option<&Field>) -> bool {
    page.moving().is_some_and(MoveModeState::is_carrying)
}

pub fn not_moving<P: SettingsPage>(page: &P, app: &App, row: Option<&Field>) -> bool {
    !is_moving(page, app, row)
}

/// Whether the cursor is on one of the list's names, with no row carried.
pub fn on_a_listed_name<P: SettingsPage>(page: &P, app: &App, row: Option<&Field>) -> bool {
    not_moving(page, app, row) && listed_place(row).is_some()
}

/// Pick up the name under the cursor, to carry it with the arrows.
pub fn pick_up<P: SettingsPage>(page: &mut P, app: &mut App, pressed: &FormKeyPress<'_>) {
    let (Some(place), Some(row)) = (listed_place(pressed.row), pressed.row) else {
        return;
    };
    let Some(moving) = page.moving_mut() else {
        return;
    };
    moving.place = place;
    moving.mode.pick_up(app, row.value());
}

/// Carry the picked-up name one place up or down its list.
pub fn carry<P: SettingsPage>(page: &mut P, app: &mut App, pressed: &FormKeyPress<'_>) {
    let target = page.target();
    let Some(list) = page.layout(app).list else {
        return;
    };
    let Some(moving) = page.moving_mut().filter(|moving| moving.is_carrying()) else {
        return;
    };
    let mut names = listed_names(app, &target, list.setting);
    let step = pressed.item.step_of(pressed.key);
    let offset = step.offset() as isize;
    let from = moving.place;
    let moved_to = from.checked_add_signed(offset);
    let Some(to) = moved_to.filter(|to| *to < names.len()) else {
        return;
    };
    names.swap(from, to);
    moving.mode.carry(app, |app| {
        write_names(app, &target, list.setting, &names);
        true
    });
    moving.place = to;
    moving.follows = Some(step);
    say_carried(app, &names[to]);
}

/// Put the carried name down where it is.
pub fn put_down<P: SettingsPage>(page: &mut P, _app: &mut App, _pressed: &FormKeyPress<'_>) {
    if let Some(moving) = page.moving_mut() {
        moving.mode.put_down();
    }
}
