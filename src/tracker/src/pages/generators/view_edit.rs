// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes what a field on a generator's page changes, or opens the field's editor.

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::fields::field::{Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::fields::settings_target::SettingsTarget;
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::view_behavior;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::octave_edit::edit_octave;
use crate::tables::generator_views::SettingView;

pub(crate) struct ViewEdit {
    pub(crate) generator_ref: GeneratorRef,
    pub(crate) kind: &'static str,
    pub(crate) view: &'static SettingView,
}

impl ViewEdit {
    fn open_editor(&self, app: &mut App) -> bool {
        let view = view_behavior(self.view);
        let Some(page) = view.editor(app, self.kind, self.generator_ref.clone()) else {
            return false;
        };
        app.show_page(page);
        true
    }

    fn edit(&self, app: &mut App, edit: &Edit) {
        let view = view_behavior(self.view);
        if let Some(end) = view.octave_limit(self.kind) {
            if edit_octave(app, &self.generator_ref, &end, edit) {
                return;
            }
        }
        if *edit == Edit::Enter && self.open_editor(app) {
            return;
        }
        if *edit == Edit::Clear && view.clear(app, &self.generator_ref) {
            return;
        }
        let mode = self.generator_ref.mode(app, self.kind);
        if let Some((setting, value)) = view.written(edit, mode.as_deref()) {
            self.generator_ref.write(app, setting, value);
        }
    }
}

pub(crate) fn with_view_handlers(field: Field, view_edit: ViewEdit) -> Field {
    with_edit_handlers(
        field,
        Rc::new(move |app: &mut App, edit: &Edit| view_edit.edit(app, edit)),
    )
}

pub(crate) fn switch_enabled(app: &mut App, generator_ref: &GeneratorRef, on: bool) {
    let value = if generator_ref.is_built_in() {
        (!on).then_some(Data::Bool(true))
    } else {
        on.then_some(Data::Bool(false))
    };
    generator_ref.write(app, GeneratorField::SwitchedOn, value);
}
