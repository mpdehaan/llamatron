// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of names on a settings page, such as a clip's patterns, with keys to add, remove and move
//! them.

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

pub struct NameList<T: SettingsTarget> {
    pub setting: T::Key,
    pub label: &'static str,
    pub add: fn(&mut App, &T),
    pub open: fn(&mut App, &T, usize),
    pub remove: fn(&mut App, &T, usize),
}

pub fn listed_names<T: SettingsTarget>(app: &App, target: &T, setting: T::Key) -> Vec<String> {
    let value = target.stored_value(&app.document, setting);
    let names = value.as_ref().and_then(Data::as_list).unwrap_or(&[]);
    names.iter().map(Data::as_written).collect()
}

pub fn write_names<T: SettingsTarget>(
    app: &mut App,
    target: &T,
    setting: T::Key,
    names: &[String],
) {
    let list = Data::List(names.iter().map(|name| Data::text(name)).collect());
    target.write(app, setting, Some(list));
}

fn row<T: SettingsTarget>(list: &NameList<T>, target: &T, index: usize, name: &str) -> Field {
    let label = if index == 0 { list.label } else { "" };
    let mut field = Field::of_control(label, name, ListedControl::Name(index));
    field.clear = Some(legends::What::REMOVE.to_string());
    let open = list.open;
    let open_target = target.clone();
    field.handlers.open = Some(Rc::new(move |app| open(app, &open_target, index)));
    let remove = list.remove;
    let remove_target = target.clone();
    field.handlers.clear = Some(Rc::new(move |app| remove(app, &remove_target, index)));
    field
}

fn add_row<T: SettingsTarget>(list: &NameList<T>, target: &T) -> Field {
    let mut field = Field::of_control("", marks::MSG_NEW_ROW, ListedControl::Add);
    let add = list.add;
    let target = target.clone();
    field.handlers.open = Some(Rc::new(move |app| add(app, &target)));
    field
}

pub(crate) fn rows<T: SettingsTarget>(
    list: &NameList<T>,
    context: &TargetContext<'_, T>,
) -> Vec<Field> {
    let names = listed_names(context.app, context.target, list.setting);
    let mut rows = Vec::new();
    for (index, name) in names.iter().enumerate() {
        rows.push(row(list, context.target, index, name));
    }
    rows.push(add_row(list, context.target));
    rows
}

pub fn list_index(row: Option<&Field>) -> Option<usize> {
    row?.list_index()
}

#[derive(Default)]
pub struct MoveModeState {
    mode: MoveMode,
    index: usize,
    cursor_step: Option<Step>,
}

impl MoveModeState {
    pub(crate) fn is_carrying(&self) -> bool {
        self.mode.is_carrying()
    }

    pub(crate) fn take_cursor_step(&mut self) -> Option<Step> {
        self.cursor_step.take()
    }
}

pub fn is_moving<P: SettingsPage>(page: &P, _app: &App, _row: Option<&Field>) -> bool {
    page.moving().is_some_and(MoveModeState::is_carrying)
}

pub fn not_moving<P: SettingsPage>(page: &P, app: &App, row: Option<&Field>) -> bool {
    !is_moving(page, app, row)
}

pub fn on_listed_name<P: SettingsPage>(page: &P, app: &App, row: Option<&Field>) -> bool {
    not_moving(page, app, row) && list_index(row).is_some()
}

pub fn pick_up<P: SettingsPage>(page: &mut P, app: &mut App, press: &FormKeyPress<'_>) {
    let (Some(index), Some(row)) = (list_index(press.row), press.row) else {
        return;
    };
    let Some(moving) = page.moving_mut() else {
        return;
    };
    moving.index = index;
    moving.mode.pick_up(app, row.value());
}

pub fn carry<P: SettingsPage>(page: &mut P, app: &mut App, press: &FormKeyPress<'_>) {
    let target = page.target();
    let Some(list) = page.layout(app).list else {
        return;
    };
    let Some(moving) = page.moving_mut().filter(|moving| moving.is_carrying()) else {
        return;
    };
    let mut names = listed_names(app, &target, list.setting);
    let step = press.item.step_of(press.key);
    let offset = step.offset() as isize;
    let from = moving.index;
    let new_index = from.checked_add_signed(offset);
    let Some(to) = new_index.filter(|to| *to < names.len()) else {
        return;
    };
    names.swap(from, to);
    moving.mode.carry(app, |app| {
        write_names(app, &target, list.setting, &names);
        true
    });
    moving.index = to;
    moving.cursor_step = Some(step);
    say_carried(app, &names[to]);
}

pub fn put_down<P: SettingsPage>(page: &mut P, _app: &mut App, _pressed: &FormKeyPress<'_>) {
    if let Some(moving) = page.moving_mut() {
        moving.mode.put_down();
    }
}
