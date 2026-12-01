// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the events of a field a generator's view shows do, wherever the generator lives, a generator of the set or one
//! built into a track or a clip: an end of a range of octaves moves within the range, ENTER opens the editor the view
//! opens where it opens one, and anything else writes what the view makes of the edit.

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::GENERATOR_ENABLED;

use crate::forms::handlers::Change;
use crate::forms::nodes::{Edit, Field, Kind};
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::octave_edit::{edit_octave, octave_end};
use crate::pages::generators::plugin_editor::{open_row_editor, view_write};
use crate::tables::generator_views::SettingView;
use crate::ui::app::App;

/// A field a generator's view shows: where the generator lives, its kind, and the view.
pub(crate) struct ViewEdit {
    pub(crate) home: GeneratorHome,
    pub(crate) kind: &'static str,
    pub(crate) view: &'static SettingView,
}

impl ViewEdit {
    /// Do what an edit of the field does.
    fn edit(&self, app: &mut App, edit: &Edit) {
        if let Some(end) = octave_end(self.kind, self.view) {
            if edit_octave(app, &self.home, &end, edit) {
                return;
            }
        }
        if *edit == Edit::Enter && open_row_editor(app, self.view, self.kind, self.home.clone()) {
            return;
        }
        let mode = self.home.mode(app, self.kind);
        if let Some((setting, value)) = view_write(self.view, edit, mode.as_deref()) {
            self.home.set_setting(app, setting, value);
        }
    }
}

/// A field with handlers doing what its view says of each of its events: a value stepped, typed or chosen, Bksp, ENTER,
/// and a toggle switched or a button pressed.
pub(crate) fn with_view_handlers(field: Field, view_edit: ViewEdit) -> Field {
    let pressed = match &field.kind {
        Kind::Toggle(toggle) => Some(Edit::Toggle(!toggle.on)),
        Kind::Button => Some(Edit::Enter),
        _ => None,
    };
    let view_edit = Rc::new(view_edit);
    let changed = Rc::clone(&view_edit);
    let cleared = Rc::clone(&view_edit);
    let opened = Rc::clone(&view_edit);
    let field = field
        .on_change(move |app, change| changed.edit(app, &edit_of(change)))
        .on_clear(move |app| cleared.edit(app, &Edit::Clear))
        .on_open(move |app| opened.edit(app, &Edit::Enter));
    let Some(pressed) = pressed else {
        return field;
    };
    field.on_press(move |app| view_edit.edit(app, &pressed))
}

/// The edit a change stands for, as a view writes an edit.
fn edit_of(change: &Change) -> Edit {
    match change {
        Change::Stepped(offset) => Edit::Adjust(*offset),
        Change::Number(number) => Edit::Number(*number),
        Change::Typed(text) => Edit::Text(text.clone()),
        Change::Chosen(chosen) => Edit::Choice(chosen.clone()),
    }
}

/// A generator's Enabled toggle switched: a built-in generator writes it only while on, a generator of the set only
/// while off, each its default otherwise.
pub(crate) fn switch_enabled(app: &mut App, home: &GeneratorHome, on: bool) {
    let value = if home.is_built_in() {
        (!on).then_some(Data::Bool(true))
    } else {
        on.then_some(Data::Bool(false))
    };
    home.set_setting(app, GENERATOR_ENABLED, value);
}
