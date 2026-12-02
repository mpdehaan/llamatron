// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the events of a field a generator's view shows do, wherever the generator lives, a generator of the set or one
//! built into a track or a clip: an end of a range of octaves moves within the range, ENTER opens the editor the view
//! opens where it opens one, and anything else writes what the view makes of the edit.

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_names::file_format::GENERATOR_ENABLED;

use crate::fields::field::{Edit, Field};
use crate::fields::handlers::{with_edit_handlers, OnEdit};
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::acting;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::octave_edit::edit_octave;
use crate::tables::generator_views::SettingView;

/// A field a generator's view shows: where the generator lives, its kind, and the view.
pub(crate) struct ViewEdit {
    pub(crate) home: GeneratorHome,
    pub(crate) kind: &'static str,
    pub(crate) view: &'static SettingView,
}

impl ViewEdit {
    /// Open the editor ENTER opens on the view, saying whether the view has one.
    fn opens_editor(&self, app: &mut App) -> bool {
        let view = acting(self.view);
        let Some(page) = view.editor(app, self.kind, self.home.clone()) else {
            return false;
        };
        app.show_page(page);
        true
    }

    /// Do what an edit of the field does: an octave typed or stepped, an editor opened with ENTER, or what the view
    /// writes of the edit.
    fn edit(&self, app: &mut App, edit: &Edit) {
        let view = acting(self.view);
        if let Some(end) = view.octave_end(self.kind) {
            if edit_octave(app, &self.home, &end, edit) {
                return;
            }
        }
        if *edit == Edit::Enter && self.opens_editor(app) {
            return;
        }
        let mode = self.home.mode(app, self.kind);
        if let Some((setting, value)) = view.written(edit, mode.as_deref()) {
            self.home.set_setting(app, setting, value);
        }
    }
}

/// A field with handlers doing what its view says of each of its events.
pub(crate) fn with_view_handlers(field: Field, view_edit: ViewEdit) -> Field {
    with_edit_handlers(
        field,
        Rc::new(move |app: &mut App, edit: &Edit| view_edit.edit(app, edit)),
    )
}

/// A generator's Enabled toggle switched: a built-in generator writes it only while on, a generator of the set only
/// while off, each its default otherwise.
/// A field storing in the generator's home the setting it names, as its control says what each edit writes; a field
/// that names none, as it is.
pub(crate) fn stored_in_home(field: Field, home: &GeneratorHome) -> Field {
    let Some(setting) = field.writes.clone() else {
        return field;
    };
    let control = field.control.cloned();
    let home = home.clone();
    let store: OnEdit = Rc::new(move |app, edit| {
        if let Some(value) = control.value_to_store(edit) {
            home.set_setting(app, &setting, value);
        }
    });
    with_edit_handlers(field, store)
}

pub(crate) fn switch_enabled(app: &mut App, home: &GeneratorHome, on: bool) {
    let value = if home.is_built_in() {
        (!on).then_some(Data::Bool(true))
    } else {
        on.then_some(Data::Bool(false))
    };
    home.set_setting(app, GENERATOR_ENABLED, value);
}
