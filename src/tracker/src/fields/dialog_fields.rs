// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of an object a dialog holds itself, drawn from its rows as a page's are: the dialog keeps its own keys, so
//! only stepping and `Bksp` reach a field.

use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::setting_declaration::SettingId;

use crate::fields::field::{Clearing, Edit, Field};
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::handlers::EditOutcome;
use crate::fields::settings_target::{LocalObject, LocalObjectTarget, SettingsTarget};
use crate::keys::stepping::StepWay;
use crate::prelude::*;
use crate::screen::text::cell_width;
use crate::widgets::controls::setting::{Settable, SettingLine};

/// The cells between a dialog's longest label and its values.
const LABEL_PADDING: usize = 4;

pub(crate) struct DialogFields<O> {
    target: LocalObjectTarget<O>,
}

impl<O: LocalObject> DialogFields<O> {
    pub(crate) fn holding(object: O) -> DialogFields<O> {
        DialogFields { target: LocalObjectTarget::holding(object) }
    }

    /// The object as the dialog's fields have set it.
    pub(crate) fn object(&self) -> O {
        self.target.object()
    }

    /// The settings its layout places, in their order on its tabs.
    fn settings() -> Vec<SettingId> {
        let tabs = O::layout().placed();
        let placed = |tab: SettingsTab| {
            let columns = tab.columns.into_iter().flat_map(|(_, settings)| settings);
            tab.top.into_iter().chain(columns).collect::<Vec<_>>()
        };
        tabs.into_iter().flat_map(placed).collect()
    }

    /// The fields of the settings that show for the object as it is.
    pub(crate) fn fields(&self, app: &App) -> Vec<Field> {
        let context = TargetContext { app, target: &self.target };
        let is_shown = |setting: &SettingId| {
            let facts = self.target.row_facts(&app.document, *setting);
            facts.is_none_or(|facts| facts.is_shown)
        };
        let shown = Self::settings().into_iter().filter(is_shown);
        shown.map(|setting| setting_field(setting, &context)).collect()
    }

    /// A line a field, the labels in one column; a field that does not step shows its value dimmed.
    pub(crate) fn lines(&self, app: &App, cursor: Option<usize>) -> Vec<Text> {
        let fields = self.fields(app);
        let labels = fields.iter().map(|field| cell_width(&field.display_label()));
        let label_width = labels.max().unwrap_or(0) + LABEL_PADDING;
        let line = |(row, field): (usize, &Field)| {
            let settable = if field.control.is_steppable() { Settable::Yes } else { Settable::Not };
            let setting = SettingLine {
                label: field.display_label(),
                label_width,
                value: field.value().to_string(),
                has_cursor: cursor == Some(row),
                chooses: false,
                settable,
            };
            setting.line()
        };
        fields.iter().enumerate().map(line).collect()
    }

    pub(crate) fn can_step(&self, app: &App, row: usize) -> bool {
        self.fields(app).get(row).is_some_and(|field| field.control.is_steppable())
    }

    /// What `Bksp` does to a row's field; None where it does nothing.
    pub(crate) fn clearing(&self, app: &App, row: usize) -> Option<Clearing> {
        self.fields(app).get(row)?.clear
    }

    pub(crate) fn step(&self, app: &mut App, row: usize, step: StepWay) {
        self.edit(app, row, |field| field.step_edit(step.offset()));
    }

    pub(crate) fn clear(&self, app: &mut App, row: usize) {
        self.edit(app, row, Field::clear_edit);
    }

    fn edit(&self, app: &mut App, row: usize, edit: impl Fn(&Field) -> Edit) {
        let Some(field) = self.fields(app).into_iter().nth(row) else {
            return;
        };
        if let Some(EditOutcome::Refused(refusal)) = field.handle(app, edit(&field)) {
            app.refuse(refusal);
        }
    }
}
