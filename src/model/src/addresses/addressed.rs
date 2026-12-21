// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object of the set found by its address, such as a track by its name: what stands around it, its rows' facts and
//! refusals, and a change to it, which the front end records as one undo step with the rest of the action.

use std::borrow::Cow;
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings as _, ObjectSetting, SettingsTab};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::value_error::ValueError;

use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::sound_resets::SoundReset;
use crate::fields::field_edits::{edited, Edited, FieldEdit};
use crate::kinds::checked::CheckedDataKind;

/// An object found by its address, whose object lists its settings in its layout, so that its settings are read,
/// written and described through the object's rows, written once below for every such address.
pub trait AddressedObject {
    type Object: for<'a> HasLayout<Self::Context<'a>>;
    /// Where the object stands, which its rows read.
    type Context<'a>;

    /// The address as one of every kind of rows' address.
    fn address(&self) -> RowsAddress;

    /// The object, and where it stands; None where the set holds no such object.
    fn object<'a>(
        &'a self,
        scope: ReadScope<'a>,
    ) -> Option<(Cow<'a, Self::Object>, Self::Context<'a>)>;

    /// Changes the object in the set being edited through its own setters, or says why it refused the change; nothing
    /// where the set holds no such object.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Self::Object) -> Result<(), ValueError>,
    ) -> Result<(), String>;

    fn exists(&self, scope: ReadScope<'_>) -> bool {
        self.object(scope).is_some()
    }

    /// The row's facts, the object's default worked out on an object of its settings alone; None where the object is not
    /// there or has no such row.
    fn row_facts(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow>
    where
        Self: Sized,
    {
        let (object, context) = self.object(scope)?;
        let row = layout_row::<Self>(setting)?;
        let settings_only =
            <Self::Object as HasLayout<Self::Context<'_>>>::of(object.settings().clone());
        Some(ResolvedRow::of(&row, &object, &context, &settings_only))
    }

    /// What the object holds of a setting itself; None where it leaves it out.
    fn stored_value(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<Data>
    where
        Self: Sized,
    {
        let (object, _) = self.object(scope)?;
        layout_row::<Self>(setting)?.value().own(&object).into_data()
    }

    /// Why the object's row refuses a value where the object stands; None where it takes it.
    fn refusal(
        &self,
        scope: ReadScope<'_>,
        setting: SettingId,
        value: Option<&Data>,
    ) -> Option<Refused>
    where
        Self: Sized,
    {
        let (object, around) = self.object(scope)?;
        layout_row::<Self>(setting)?.refusal(&object, &around, &PlainValue::of(value))
    }

    /// Stores a value through the object's row and checks; a refusal, and nothing changed, where the row or the object
    /// refuses it.
    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused>
    where
        Self: Sized,
    {
        let refusal =
            edited.read_scope().and_then(|scope| self.refusal(scope, setting, value.as_ref()));
        if let Some(refusal) = refusal {
            return Err(refusal);
        }
        self.change_in(edited, stored_through::<Self>(setting, value)).map_err(Refused::said)
    }
}

/// Whatever a page's tab shows the rows of, an object found by its address or a generator by where it is: each row's
/// facts, and a value stored through its row.
pub trait SettingRows: std::fmt::Debug {
    /// The row's facts; None where there is no such object or row.
    fn row(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow>;

    /// The facts of several rows, in order, each None where there is no such object or row; an address whose rows are
    /// all worked out together works them out once for them all.
    fn rows(&self, scope: ReadScope<'_>, settings: &[SettingId]) -> Vec<Option<ResolvedRow>> {
        settings.iter().map(|setting| self.row(scope, *setting)).collect()
    }

    /// Stores a value through the row and checks; a refusal, and nothing changed, where it is refused.
    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused>;

    /// The address held apart from whatever it was reached through, so that a page's field can change it later.
    fn shared(&self) -> SharedRows;

    /// Whose rows these are, comparable with any other rows' address.
    fn address(&self) -> RowsAddress;

    /// A row's labels: its full label and the shorter one its column shows where it has one, each filled with its item's
    /// number where the row is one item's of several, such as a track's CC 2.
    fn labels(&self, facts: &ResolvedRow) -> FieldLabels {
        FieldLabels {
            full: facts.label_with_number(facts.label),
            shown: facts.label_with_number(facts.short_label.unwrap_or(facts.label)),
        }
    }

    /// What the object holds of a setting kept as its data, which no row's plain value carries, such as a Timing part's
    /// steps; none where it holds none, or keeps no setting as its data.
    fn data(
        &self,
        _scope: ReadScope<'_>,
        _setting: &'static Setting<CheckedDataKind>,
    ) -> Option<Data> {
        None
    }

    /// Stores a setting kept as its data, held to its check, None taking it out; refused, nothing changed, where the
    /// check refuses it; nothing for an object that keeps no setting as its data.
    fn write_data(
        &self,
        _edited: &mut EditScope<'_>,
        _setting: &'static Setting<CheckedDataKind>,
        _value: Option<Data>,
    ) -> Result<(), Refused> {
        Ok(())
    }

    /// What Reset part puts back from a row's field: the part of a sound the row is of; none for a row of anything
    /// else.
    fn sound_reset(&self, _setting: SettingId) -> Option<SoundReset> {
        None
    }

    /// The setting that names an item of a section of the set, by the section's file word, showing where the object
    /// stands, which an item of the section dragged onto it sets; none where it has no such setting.
    fn setting_naming(&self, _scope: ReadScope<'_>, _section: &str) -> Option<SettingId> {
        None
    }

    /// A person's edit of a row's field, stored through the row: refused, nothing changed, where the edit or the row
    /// refuses it; nothing where the edit leaves the value as it is or there is no such row.
    fn edit(
        &self,
        edit_scope: &mut EditScope<'_>,
        setting: SettingId,
        edit: FieldEdit<'_>,
    ) -> Result<(), Refused> {
        let Some(scope) = edit_scope.read_scope() else {
            return Ok(());
        };
        let Some(row) = self.row(scope, setting) else {
            return Ok(());
        };
        match edited(&row, edit, scope.setlist()) {
            Edited::Stores(value) => self.write(edit_scope, setting, value),
            Edited::Keeps => Ok(()),
            Edited::Refused(line) => Err(Refused::said(line)),
        }
    }

    /// A tab as it stands for the object: each column of the settings that show, a column that shows none left out.
    fn shown(&self, scope: ReadScope<'_>, mut tab: SettingsTab) -> SettingsTab {
        let is_shown = |id: &SettingId| self.row(scope, *id).is_some_and(|row| row.is_visible);
        for (_, ids) in tab.columns_mut() {
            ids.retain(is_shown);
        }
        for group in &mut tab.column_groups {
            group.retain(|(_, ids)| !ids.is_empty());
        }
        tab
    }
}

impl<T: AddressedObject + Clone + std::fmt::Debug + Send + Sync + 'static> SettingRows for T {
    fn row(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        self.row_facts(scope, setting)
    }

    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        AddressedObject::write(self, edited, setting, value)
    }

    fn shared(&self) -> SharedRows {
        Arc::new(self.clone())
    }

    fn address(&self) -> RowsAddress {
        AddressedObject::address(self)
    }

    fn setting_naming(&self, scope: ReadScope<'_>, section: &str) -> Option<SettingId> {
        let settings = <T::Object as HasLayout<T::Context<'_>>>::layout().into_settings();
        let naming = settings.into_iter().find(|setting| setting.is_naming(section))?.id();
        self.row(scope, naming).filter(|row| row.is_visible).map(|_| naming)
    }
}

/// The labels of a setting's field: its full label, which titles a table's cell, and the label its column shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldLabels {
    pub full: String,
    pub shown: String,
}

/// Rows held apart from whatever they were reached through, such as by a page's field, on any thread.
pub type SharedRows = Arc<dyn SettingRows + Send + Sync>;

/// The object's row of a setting, its context standing wherever the caller's does.
pub fn layout_row<'a, T: AddressedObject>(
    setting: SettingId,
) -> Option<ObjectSetting<T::Object, T::Context<'a>>> {
    <T::Object as HasLayout<T::Context<'a>>>::layout().into_setting(setting)
}

/// A change to an object storing a value through its row of a setting.
pub fn stored_through<T: AddressedObject>(
    setting: SettingId,
    value: Option<Data>,
) -> impl FnOnce(&mut T::Object) -> Result<(), ValueError> {
    move |object| match layout_row::<T>(setting) {
        Some(row) => row.value().store(object, &PlainValue::of(value.as_ref())),
        None => Ok(()),
    }
}

/// A change in place to an object the set holds, its refusal as text.
pub fn changed<O>(
    object: Option<&mut O>,
    change: impl FnOnce(&mut O) -> Result<(), ValueError>,
) -> Result<(), String> {
    object.map_or(Ok(()), |object| change(object).map_err(ValueError::into_message))
}
