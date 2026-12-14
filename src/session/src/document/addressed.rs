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
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;

use crate::document::field_edits::{edited, Edited, FieldEdit};
use crate::document::sound_resets::SoundReset;
use crate::document::Document;

/// The set as a change edits it, and the song it is on.
pub struct EditScope<'a> {
    pub setlist: &'a mut Setlist,
    pub song: &'a str,
}

impl EditScope<'_> {
    pub fn song(&mut self) -> Option<&mut Song> {
        self.setlist.song_mut(self.song)
    }
}

/// An object found by its address, whose object lists its settings in its layout, so that its settings are read,
/// written and described through the object's rows, written once below for every such address.
pub trait AddressedObject {
    type Object: for<'a> HasLayout<Self::Context<'a>>;
    /// Where the object stands, which its rows read.
    type Context<'a>;

    /// The object, and where it stands; None where the document holds no such object.
    fn object<'a>(
        &'a self,
        document: &'a Document,
    ) -> Option<(Cow<'a, Self::Object>, Self::Context<'a>)>;

    /// Changes the object in the set being edited through its own setters, or says why it refused the change; nothing
    /// where the set holds no such object.
    fn change_in(
        &self,
        edited: &mut EditScope<'_>,
        change: impl FnOnce(&mut Self::Object) -> Result<(), ValueError>,
    ) -> Result<(), String>;

    fn exists(&self, document: &Document) -> bool {
        self.object(document).is_some()
    }

    /// The row's facts, the object's default worked out on an object of its settings alone; None where the object is not
    /// there or has no such row.
    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow>
    where
        Self: Sized,
    {
        let (object, context) = self.object(document)?;
        let row = layout_row::<Self>(setting)?;
        let settings_only =
            <Self::Object as HasLayout<Self::Context<'_>>>::of(object.settings().clone());
        Some(ResolvedRow::of(&row, &object, &context, &settings_only))
    }

    /// What the object holds of a setting itself; None where it leaves it out.
    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data>
    where
        Self: Sized,
    {
        let (object, _) = self.object(document)?;
        layout_row::<Self>(setting)?.value().own(&object).into_data()
    }

    /// Why the object's row refuses a value where the object stands; None where it takes it.
    fn refusal(
        &self,
        document: &Document,
        setting: SettingId,
        value: Option<&Data>,
    ) -> Option<Refused>
    where
        Self: Sized,
    {
        let (object, around) = self.object(document)?;
        layout_row::<Self>(setting)?.refusal(&object, &around, &PlainValue::of(value))
    }

    /// Stores a value through the object's row and checks; a refusal, and nothing changed, where the row or the object
    /// refuses it.
    fn write(
        &self,
        document: &mut Document,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused>
    where
        Self: Sized,
    {
        if let Some(refusal) = self.refusal(document, setting, value.as_ref()) {
            return Err(refusal);
        }
        let change = stored_through::<Self>(setting, value);
        document.change_set_in(|edited| self.change_in(edited, change)).map_err(Refused::said)
    }
}

/// Whatever a page's tab shows the rows of, an object found by its address or a generator by where it is: each row's
/// facts, and a value stored through its row.
pub trait SettingRows: std::fmt::Debug {
    /// The row's facts; None where there is no such object or row.
    fn row(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow>;

    /// Stores a value through the row and checks; a refusal, and nothing changed, where it is refused.
    fn write(
        &self,
        document: &mut Document,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused>;

    /// The address held apart from whatever it was reached through, so that a page's field can change it later.
    fn shared(&self) -> SharedRows;

    /// What Reset part puts back from a row's field: the part of a sound the row is of; none for a row of anything
    /// else.
    fn sound_reset(&self, _setting: SettingId) -> Option<SoundReset> {
        None
    }

    /// The setting that names an item of a section of the set, by the section's file word, showing where the object
    /// stands, which an item of the section dragged onto it sets; none where it has no such setting.
    fn setting_naming(&self, _document: &Document, _section: &str) -> Option<SettingId> {
        None
    }

    /// A person's edit of a row's field, stored through the row: refused, nothing changed, where the edit or the row
    /// refuses it; nothing where the edit leaves the value as it is or there is no such row.
    fn edit(
        &self,
        document: &mut Document,
        setting: SettingId,
        edit: FieldEdit<'_>,
    ) -> Result<(), Refused> {
        let Some(row) = self.row(document, setting) else {
            return Ok(());
        };
        match edited(&row, edit, document.setlist()) {
            Edited::Stores(value) => self.write(document, setting, value),
            Edited::Keeps => Ok(()),
            Edited::Refused(line) => Err(Refused::said(line)),
        }
    }

    /// A tab as it stands for the object: each column of the settings that show, a column that shows none left out.
    fn shown(&self, document: &Document, mut tab: SettingsTab) -> SettingsTab {
        let is_shown = |id: &SettingId| self.row(document, *id).is_some_and(|row| row.is_visible);
        for (_, ids) in &mut tab.columns {
            ids.retain(is_shown);
        }
        tab.columns.retain(|(_, ids)| !ids.is_empty());
        tab
    }
}

impl<T: AddressedObject + Clone + std::fmt::Debug + Send + Sync + 'static> SettingRows for T {
    fn row(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow> {
        self.row_facts(document, setting)
    }

    fn write(
        &self,
        document: &mut Document,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        AddressedObject::write(self, document, setting, value)
    }

    fn shared(&self) -> SharedRows {
        Arc::new(self.clone())
    }

    fn setting_naming(&self, document: &Document, section: &str) -> Option<SettingId> {
        let settings = <T::Object as HasLayout<T::Context<'_>>>::layout().into_settings();
        let naming = settings.into_iter().find(|setting| setting.is_naming(section))?.id();
        self.row(document, naming).filter(|row| row.is_visible).map(|_| naming)
    }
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

impl Document {
    /// Changes the set, on the current song; nothing changes where the change is refused, and the refusal is given
    /// back.
    pub fn change_set_in(
        &mut self,
        change: impl FnOnce(&mut EditScope<'_>) -> Result<(), String>,
    ) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let mut refused = None;
        self.change_set_where(|setlist| {
            let mut edited = EditScope { setlist, song: &song };
            refused = change(&mut edited).err();
            refused.is_none()
        });
        refused.map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_model::objects::track::MUTE;

    use super::AddressedObject as _;
    use crate::document::addresses::TrackRef;
    use crate::testing::fixtures::empty_set;
    use crate::testing::test_names;

    #[test]
    fn a_write_through_an_address_is_stored_refused_when_bad_and_taken_back_by_undo() {
        let mut document = empty_set();
        let first = document.song().track_names()[0].to_string();
        let track = TrackRef::named(&first);
        assert!(track.write(&mut document, MUTE.id(), Some(Data::Bool(true))).is_ok());
        // A front end records each action a person takes as one step.
        assert!(document.record_edit());
        assert_eq!(track.stored_value(&document, MUTE.id()), Some(Data::Bool(true)));
        assert!(track.write(&mut document, MUTE.id(), Some(Data::text(test_names::FOO))).is_err());
        assert_eq!(track.stored_value(&document, MUTE.id()), Some(Data::Bool(true)));
        assert!(document.undo().is_some());
        assert_eq!(track.stored_value(&document, MUTE.id()), None);
    }
}
