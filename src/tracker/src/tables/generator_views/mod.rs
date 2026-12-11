// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a generator's page shows: the kinds of view a setting can have, and each generator's page in a file of its
//! own, listed by the generator's name. Constants kept by hand, in the layout a generator first wrote them in.

pub mod accompaniment;

use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_strings::utils::pairs::lookup;

use self::accompaniment::ACCOMPANIMENT;

/// A generator field's label on its page, as the field gives it.
pub fn label_of(field: GeneratorField) -> &'static str {
    field.label().unwrap_or_default()
}

/// A choice of a setting's values: its setting and label, its choices, its default, and the names its choices show
/// by, where the view names them.
#[derive(Debug)]
pub struct ChoiceView {
    pub setting: GeneratorField,
    pub default: Plain,
}

/// A number within its setting's bounds: its setting and label, its default, how it is shown, and how nothing is.
#[derive(Debug)]
pub struct NumberView {
    pub setting: GeneratorField,
    pub default: Option<Plain>,
    pub shown: Option<&'static str>,
    pub zero_shown: Option<&'static str>,
}

/// An on or off setting: its setting and label, and its default.
#[derive(Debug)]
pub struct ToggleView {
    pub setting: GeneratorField,
    pub default: bool,
}

/// A track of the song chosen by name, or none: its setting and label.
#[derive(Debug)]
pub struct TrackView {
    pub setting: GeneratorField,
}

/// A bar of a guitar's strums, edited in its own editor.
#[derive(Debug)]
pub struct GuitarBarView {
    pub label: &'static str,
}

/// When the generator starts again.
#[derive(Debug)]
pub struct RestartView;

/// What one setting shows on a generator's page, each kind a type of its own.
#[derive(Debug)]
pub enum SettingView {
    Choice(ChoiceView),
    Number(NumberView),
    Toggle(ToggleView),
    Track(TrackView),
    GuitarBar(GuitarBarView),
    Restart(RestartView),
}

/// A column of a generator's page: its heading, its settings, the modes it shows in, and whether it starts a band of
/// its own. An empty list of modes shows the column in every mode.
#[derive(Debug)]
pub struct ColumnView {
    pub heading: Option<&'static str>,
    pub settings: &'static [SettingView],
    pub modes: &'static [Plain],
    pub under: bool,
}

/// How the Generators page lays out a generator's columns: one under another as rows of settings, or side by side in
/// a tab box, as a clip's and a track's tabs show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageLayout {
    Rows,
    Columns,
}

/// A generator's page: its columns, the setting that chooses its mode, where it has one, and how the Generators page
/// lays out its columns.
#[derive(Debug)]
pub struct GeneratorView {
    pub columns: &'static [ColumnView],
    pub mode: Option<&'static SettingView>,
    pub page_layout: PageLayout,
}

/// The view of a kind of generator, where one describes it.
pub fn view_of(kind: &str) -> Option<&'static GeneratorView> {
    lookup(VIEWS, &kind).copied()
}

/// Each generator kind's view, by the kind's name.
pub static VIEWS: &[(&str, &GeneratorView)] = &[(generators::ACCOMPANIMENT, &ACCOMPANIMENT)];
