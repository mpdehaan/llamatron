// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What each kind of setting view on a generator's page does: the fields it shows, what an edit of its field writes,
//! and the editor ENTER opens on it. A kind is a type with a file of its own here; the table of views holds each
//! kind's values.

mod choice;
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

pub(crate) use self::progression::ROMAN_NUMERALS;
use crate::fields::field::{Edit, Field};
use crate::page_core::app::App;
use crate::page_core::page::Page;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::octave_edit::OctaveEnd;
use crate::tables::generator_views::SettingView;

/// A setting and the value an edit writes there, None leaving it out of the file.
pub(crate) type SettingWrite = (&'static str, Option<Data>);

/// What a kind of setting view does on a generator's page.
pub(crate) trait View {
    /// The setting the view shows, where it shows one.
    fn setting(&self) -> Option<&'static str> {
        None
    }

    /// The fields the view shows, read from the generator's settings, the first of them the view's own.
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field>;

    /// Whether the first field the view shows is its own and answers the view's events: a view that only lays out
    /// other views, or a table of cells, shows none.
    fn answers_its_field(&self) -> bool {
        true
    }

    /// What a value chosen, typed, stepped or switched on the view's field writes in a mode of the generator, the
    /// value left out of the file where it is the one the generator takes unwritten; None where the view stores
    /// nothing of the edit.
    fn stored(&self, _edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        None
    }

    /// What an edit of the view's field writes: Bksp takes the view's setting out of the file, and any other edit
    /// stores what the view makes of it.
    fn written(&self, edit: &Edit, mode: Option<&str>) -> Option<SettingWrite> {
        if *edit == Edit::Clear {
            let setting = self.setting()?;
            return Some((setting, None));
        }
        self.stored(edit, mode)
    }

    /// The editor ENTER opens on the view for a generator of a kind wherever it lives, where the view has one.
    fn editor(
        &self,
        _app: &mut App,
        _kind: &'static str,
        _generator_ref: GeneratorRef,
    ) -> Option<Box<dyn Page>> {
        None
    }

    /// The end of a range of octaves the view shows on a kind of generator's page, where it shows one.
    fn octave_end(&self, _kind: &'static str) -> Option<OctaveEnd> {
        None
    }
}

/// A view of the table as the kind that acts for it.
pub(crate) fn acting(view: &'static SettingView) -> &'static dyn View {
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
