// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What each kind of setting view does on a generator's page.

pub(crate) mod choice;
mod drift_values;
mod gauge;
mod guitar_bar;
mod inherited_choice;
mod number;
mod octave;
mod offsets;
mod progression;
mod restart;
mod section;
mod sections;
mod shape;
mod steps;
mod time;
mod toggle;
mod track;
mod when;

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

pub(crate) use self::progression::ROMAN_NUMERALS;
use crate::fields::field::{Edit, Field};
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::octave_edit::OctaveLimit;
use crate::tables::generator_views::SettingView;

/// A setting and its new value. None removes the setting from the file.
pub(crate) type SettingWrite = (GeneratorField, Option<Data>);

pub(crate) trait View {
    fn setting(&self) -> Option<GeneratorField> {
        None
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field>;

    /// False if the view has no field of its own, only other views' fields or a table.
    fn has_own_field(&self) -> bool {
        true
    }

    /// What an edit other than Clear writes. Most views remove the setting if the edit chooses its default.
    fn stored(&self, _edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        None
    }

    /// Clears what the view shows where clearing is more than taking out one field's setting; false where it is not.
    fn clear(&self, _app: &mut App, _generator_ref: &GeneratorRef) -> bool {
        false
    }

    fn written(&self, edit: &Edit, mode: Option<&str>) -> Option<SettingWrite> {
        if *edit == Edit::Clear {
            let setting = self.setting()?;
            return Some((setting, None));
        }
        self.stored(edit, mode)
    }

    fn editor(
        &self,
        _app: &mut App,
        _kind: &'static str,
        _generator_ref: GeneratorRef,
    ) -> Option<Box<dyn Page>> {
        None
    }

    fn octave_limit(&self, _kind: &'static str) -> Option<OctaveLimit> {
        None
    }
}

pub(crate) fn view_behavior(view: &'static SettingView) -> &'static dyn View {
    match view {
        SettingView::Choice(view) => view,
        SettingView::Number(view) => view,
        SettingView::Toggle(view) => view,
        SettingView::Octave(view) => view,
        SettingView::Track(view) => view,
        SettingView::Progression(view) => view,
        SettingView::GuitarBar(view) => view,
        SettingView::Offsets(view) => view,
        SettingView::DriftValues(view) => view,
        SettingView::When(view) => view,
        SettingView::InheritedChoice(view) => view,
        SettingView::Gauge(view) => view,
        SettingView::Sections(view) => view,
        SettingView::Time(view) => view,
        SettingView::Steps(view) => view,
        SettingView::Shape(view) => view,
        SettingView::Restart(view) => view,
        SettingView::Section(view) => view,
    }
}
