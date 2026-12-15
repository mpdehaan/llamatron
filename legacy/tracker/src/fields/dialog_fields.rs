// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of an object a dialog holds itself, drawn from its rows as a page's are: the dialog keeps its own keys, so
//! only stepping, Space on a switch and `Bksp` reach a field.

use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_session::drawing::text::cell_width;
use llamatron_session::drawing::LABEL_GAP;

use crate::fields::field::{Clearing, Edit, Field};
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::handlers::EditOutcome;
use crate::fields::settings_target::{
    LayoutObjectTarget, LocalObject, LocalObjectTarget, SettingsTarget,
};
use crate::keys::stepping::StepWay;
use crate::prelude::*;
use crate::widgets::controls::setting::{Settable, SettingLine};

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
        let tabs = O::layout().tab_placements();
        let placed = |tab: SettingsTab| {
            let columns = tab.columns.into_iter().flat_map(|(_, settings)| settings);
            tab.top.into_iter().chain(columns).collect::<Vec<_>>()
        };
        tabs.into_iter().flat_map(placed).collect()
    }

    /// The settings that show for the object as it is, a row each.
    fn shown_settings(&self, app: &App) -> Vec<SettingId> {
        let is_shown = |setting: &SettingId| {
            let facts = self.target.row_facts(&app.session.document, *setting);
            facts.is_none_or(|facts| facts.is_visible)
        };
        Self::settings().into_iter().filter(is_shown).collect()
    }

    /// The setting a row shows; None for a row past the fields.
    pub(crate) fn setting_at(&self, app: &App, row: usize) -> Option<SettingId> {
        self.shown_settings(app).get(row).copied()
    }

    /// The fields of the settings that show for the object as it is.
    pub(crate) fn fields(&self, app: &App) -> Vec<Field> {
        let context = TargetContext { app, target: &self.target };
        let field = |setting: SettingId| setting_field(setting, &context);
        self.shown_settings(app).into_iter().map(field).collect()
    }

    /// A line a field, the labels in one column; a field nothing changes shows its value dimmed.
    pub(crate) fn lines(&self, app: &App, cursor: Option<usize>) -> Vec<Text> {
        let fields = self.fields(app);
        let labels = fields.iter().map(|field| cell_width(&field.display_label()));
        let label_width = labels.max().unwrap_or(0) + LABEL_GAP;
        let line = |(row, field): (usize, &Field)| {
            let is_fixed = !field.control.is_steppable() && field.control.enter().is_none();
            let settable = if is_fixed { Settable::Not } else { Settable::Yes };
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

    /// Whether a row's field is a switch Space turns over.
    pub(crate) fn can_toggle(&self, app: &App, row: usize) -> bool {
        self.fields(app).get(row).is_some_and(|field| field.control.press_edit().is_some())
    }

    /// What `Bksp` does to a row's field; None where it does nothing.
    pub(crate) fn clearing(&self, app: &App, row: usize) -> Option<Clearing> {
        self.fields(app).get(row)?.clear
    }

    pub(crate) fn step(&self, app: &mut App, row: usize, step: StepWay) {
        self.edit(app, row, |field| Some(field.step_edit(step.offset())));
    }

    pub(crate) fn clear(&self, app: &mut App, row: usize) {
        self.edit(app, row, |field| Some(field.clear_edit()));
    }

    pub(crate) fn toggle(&self, app: &mut App, row: usize) {
        self.edit(app, row, |field| field.control.press_edit());
    }

    /// Changes the object as the dialog asks, such as to a name typed in its prompt; a refusal is said.
    pub(crate) fn change(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut O) -> Result<(), ValueError>,
    ) {
        self.target.change(app, change);
    }

    fn edit(&self, app: &mut App, row: usize, edit: impl Fn(&Field) -> Option<Edit>) {
        let Some(field) = self.fields(app).into_iter().nth(row) else {
            return;
        };
        let Some(edit) = edit(&field) else {
            return;
        };
        if let Some(EditOutcome::Refused(refusal)) = field.handle(app, edit) {
            app.refuse(refusal);
        }
    }
}
