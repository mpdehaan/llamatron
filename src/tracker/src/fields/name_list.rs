// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of names on a settings page, such as a clip's patterns, with keys to add, remove and move
//! them.

use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::listing::move_in_list;

use crate::fields::controls::listed::NameRowControl;
use crate::fields::declared_page::SettingsPage;
use crate::fields::field::{Clearing, Field};
use crate::fields::field_builder::TargetContext;
use crate::fields::field_page::FormKeyPress;
use crate::fields::settings_target::SettingsTarget;
use crate::keys::stepping::StepWay;
use crate::page_core::move_mode::{say_carried, MoveMode};
use crate::prelude::*;

pub(crate) struct NameList<T: SettingsTarget> {
    pub(crate) setting: T::SettingId,
    pub(crate) label: &'static str,
    pub(crate) add: fn(&mut App, &T),
    pub(crate) open: fn(&mut App, &T, usize),
    pub(crate) remove: fn(&mut App, &T, usize),
}

pub(crate) fn listed_names<T: SettingsTarget>(
    app: &App,
    target: &T,
    setting: T::SettingId,
) -> Vec<String> {
    let value = target.stored_value(&app.session.document, setting);
    let names = value.as_ref().and_then(Data::as_list).unwrap_or(&[]);
    names.iter().map(Data::as_written).collect()
}

pub(crate) fn write_names<T: SettingsTarget>(
    app: &mut App,
    target: &T,
    setting: T::SettingId,
    names: &[String],
) {
    let list = Data::List(names.iter().map(|name| Data::text(name)).collect());
    target.write(app, setting, Some(list));
}

fn row<T: SettingsTarget>(list: &NameList<T>, target: &T, index: usize, name: &str) -> Field {
    let label = if index == 0 { list.label } else { "" };
    let mut field = Field::of_control(label, name, NameRowControl::Name(index));
    field.clear = Some(Clearing::Remove);
    let open = list.open;
    let open_target = target.clone();
    field.handlers.open = Some(Rc::new(move |app| open(app, &open_target, index)));
    let remove = list.remove;
    let remove_target = target.clone();
    field.handlers.clear = Some(Rc::new(move |app| remove(app, &remove_target, index)));
    field
}

fn add_row<T: SettingsTarget>(list: &NameList<T>, target: &T) -> Field {
    let mut field = Field::of_control("", marks::MSG_NEW_ROW, NameRowControl::Add);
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

pub(crate) fn list_index(row: Option<&Field>) -> Option<usize> {
    row?.list_index()
}

#[derive(Default)]
pub(crate) struct MoveModeState {
    mode: MoveMode,
    index: usize,
    cursor_step: Option<StepWay>,
}

impl MoveModeState {
    pub(crate) fn is_carrying(&self) -> bool {
        self.mode.is_carrying()
    }

    pub(crate) fn take_cursor_step(&mut self) -> Option<StepWay> {
        self.cursor_step.take()
    }
}

pub(crate) fn is_moving<P: SettingsPage>(page: &P, _app: &App, _row: Option<&Field>) -> bool {
    page.moving().is_some_and(MoveModeState::is_carrying)
}

pub(crate) fn not_moving<P: SettingsPage>(page: &P, app: &App, row: Option<&Field>) -> bool {
    !is_moving(page, app, row)
}

pub(crate) fn on_listed_name<P: SettingsPage>(page: &P, app: &App, row: Option<&Field>) -> bool {
    not_moving(page, app, row) && list_index(row).is_some()
}

pub(crate) fn pick_up<P: SettingsPage>(page: &mut P, app: &mut App, press: &FormKeyPress<'_>) {
    let (Some(index), Some(row)) = (list_index(press.row), press.row) else {
        return;
    };
    let Some(moving) = page.moving_mut() else {
        return;
    };
    moving.index = index;
    moving.mode.pick_up(app, row.value());
}

pub(crate) fn carry<P: SettingsPage>(page: &mut P, app: &mut App, press: &FormKeyPress<'_>) {
    let target = page.target();
    let Some(list) = page.layout(app).list else {
        return;
    };
    let Some(moving) = page.moving_mut().filter(|moving| moving.is_carrying()) else {
        return;
    };
    let mut names = listed_names(app, &target, list.setting);
    let step = press.item.step_of(press.key);
    if !move_in_list(&mut names, moving.index, step.offset()) {
        return;
    }
    let to = moving.index.saturating_add_signed(step.offset() as isize);
    moving.mode.carry(app, |app| {
        write_names(app, &target, list.setting, &names);
        true
    });
    moving.index = to;
    moving.cursor_step = Some(step);
    say_carried(app, &names[to]);
}

pub(crate) fn put_down<P: SettingsPage>(page: &mut P, _app: &mut App, _pressed: &FormKeyPress<'_>) {
    if let Some(moving) = page.moving_mut() {
        moving.mode.put_down();
    }
}
