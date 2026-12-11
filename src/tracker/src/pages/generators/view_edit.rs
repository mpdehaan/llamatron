// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes what a field on a generator's page changes, or opens the field's editor.

use std::rc::Rc;

use crate::fields::field::{Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::fields::settings_target::SettingsTarget;
use crate::pages::generators::generator_editor::view_behavior;
use crate::pages::generators::generator_ref::{GeneratorRef, TabledGeneratorRef};
use crate::pages::generators::octave_edit::edit_octave;
use crate::prelude::*;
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
            TabledGeneratorRef(self.generator_ref.clone()).write(app, setting, value);
        }
    }
}

pub(crate) fn with_view_handlers(field: Field, view_edit: ViewEdit) -> Field {
    with_edit_handlers(field, Rc::new(move |app: &mut App, edit: &Edit| view_edit.edit(app, edit)))
}

/// Switches a generator off where it is on and on where it is off, written only where it differs from what its kind of
/// holder plays: a built-in generator off, a generator of the set on.
pub(crate) fn switch_enabled(app: &mut App, generator_ref: &GeneratorRef, on: bool) {
    let plays_left_out = !generator_ref.is_built_in();
    let written = (on == plays_left_out).then_some(!on);
    generator_ref.change(app, |settings| settings.set_switched_on(written));
}
