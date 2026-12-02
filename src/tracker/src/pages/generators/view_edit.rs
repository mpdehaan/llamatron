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
use crate::fields::handlers::with_edit_handlers;
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::acting;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::octave_edit::edit_octave;
use crate::tables::generator_views::SettingView;

/// A field a generator's view shows: where the generator lives, its kind, and the view.
pub(crate) struct ViewEdit {
    pub(crate) generator_ref: GeneratorRef,
    pub(crate) kind: &'static str,
    pub(crate) view: &'static SettingView,
}

impl ViewEdit {
    /// Open the editor ENTER opens on the view, saying whether the view has one.
    fn opens_editor(&self, app: &mut App) -> bool {
        let view = acting(self.view);
        let Some(page) = view.editor(app, self.kind, self.generator_ref.clone()) else {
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
            if edit_octave(app, &self.generator_ref, &end, edit) {
                return;
            }
        }
        if *edit == Edit::Enter && self.opens_editor(app) {
            return;
        }
        let mode = self.generator_ref.mode(app, self.kind);
        if let Some((setting, value)) = view.written(edit, mode.as_deref()) {
            self.generator_ref.write(app, setting, value);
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
pub(crate) fn switch_enabled(app: &mut App, generator_ref: &GeneratorRef, on: bool) {
    let value = if generator_ref.is_built_in() {
        (!on).then_some(Data::Bool(true))
    } else {
        on.then_some(Data::Bool(false))
    };
    generator_ref.write(app, GENERATOR_ENABLED, value);
}
