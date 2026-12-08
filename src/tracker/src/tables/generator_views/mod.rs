// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a generator's page shows: the kinds of view a setting can have, and each generator's page in a file of its
//! own, listed by the generator's name. Constants kept by hand, in the layout a generator first wrote them in.

pub mod accompaniment;
pub mod arp;
pub mod chords;
pub mod drift;
pub mod hocket;
pub mod musician;
pub mod phrasing;
pub mod shapes;
pub mod timing;

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::timing::TimingPart;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::pairs::lookup;
use llamatron_names::{generator_names, spec};

use self::accompaniment::ACCOMPANIMENT;
use self::arp::ARP;
use self::chords::CHORDS;
use self::drift::DRIFT;
use self::hocket::HOCKET;
use self::musician::MUSICIAN;
use self::phrasing::PHRASING;
use self::shapes::SHAPES;
use self::timing::TIMING;

/// A choice of a setting's values: its setting and label, its choices, its default, and the names its choices show
/// by, where the view names them.
#[derive(Debug)]
pub struct ChoiceView {
    pub setting: GeneratorField,
    pub label: &'static str,
    pub choices: &'static [Plain],
    pub default: Plain,
    pub names: Option<&'static [(Plain, &'static str)]>,
}

/// A number within its setting's bounds: its setting and label, its default, how it is shown, and how nothing is.
#[derive(Debug)]
pub struct NumberView {
    pub setting: GeneratorField,
    pub label: &'static str,
    pub default: Option<Plain>,
    pub shown: Option<&'static str>,
    pub zero_shown: Option<&'static str>,
}

/// An on or off setting: its setting and label, its default, and its default by mode where the mode decides it.
#[derive(Debug)]
pub struct ToggleView {
    pub setting: GeneratorField,
    pub label: &'static str,
    pub default: bool,
    pub by_mode: Option<&'static [(Plain, bool)]>,
}

/// A choice whose first entry takes the value from above: its setting and label, its choices, and the entry that
/// takes from above, shown with what it takes.
#[derive(Debug)]
pub struct InheritedChoiceView {
    pub setting: GeneratorField,
    pub label: &'static str,
    pub choices: &'static [Plain],
    pub inherited_choice: &'static str,
    pub inherited_shown: &'static str,
    pub inherited_what: &'static str,
}

/// A number drawn as a gauge: its setting and label, its lowest and highest, and its default.
#[derive(Debug)]
pub struct GaugeView {
    pub setting: GeneratorField,
    pub label: &'static str,
    pub lowest: i64,
    pub highest: i64,
    pub default: i64,
}

/// An end of a range of octaves: its setting and label, and its default.
#[derive(Debug)]
pub struct OctaveView {
    pub setting: GeneratorField,
    pub label: &'static str,
    pub default: i64,
}

/// A track of the song chosen by name, or none: its setting and label.
#[derive(Debug)]
pub struct TrackView {
    pub setting: GeneratorField,
    pub label: &'static str,
}

/// A chord progression, edited in its own editor.
#[derive(Debug)]
pub struct ProgressionView {
    pub label: &'static str,
}

/// A bar of a guitar's strums, edited in its own editor.
#[derive(Debug)]
pub struct GuitarBarView {
    pub label: &'static str,
}

/// An Arp's row of offsets, edited in its own editor: its label.
#[derive(Debug)]
pub struct OffsetsView {
    pub label: &'static str,
}

/// A drift's table of values.
#[derive(Debug)]
pub struct DriftValuesView;

/// A view shown only when a condition holds.
#[derive(Debug)]
pub struct WhenView {
    pub view: &'static SettingView,
    pub when: &'static str,
}

/// A musician's table of the song's kinds of section: whether it plays in each, and how much.
#[derive(Debug)]
pub struct SectionsView {
    pub caption: &'static str,
    pub plays_label: &'static str,
    pub played_label: &'static str,
    pub played_choices: &'static [Plain],
    pub plays_default: bool,
    pub played_default: &'static str,
}

/// A length of time chosen from the plain lengths: its setting and label, and its first choice, which stands for
/// none of its own.
#[derive(Debug)]
pub struct TimeView {
    pub setting: GeneratorField,
    pub label: &'static str,
    pub first: Option<&'static str>,
}

/// A row of steps, edited in its own editor.
#[derive(Debug)]
pub struct StepsView {
    pub part: TimingPart,
    pub label: &'static str,
    pub row_name: &'static str,
    pub note: &'static str,
}

/// A shape's fields.
#[derive(Debug)]
pub struct ShapeView {
    pub shape: &'static str,
}

/// When the generator starts again.
#[derive(Debug)]
pub struct RestartView;

/// A section of settings under a heading.
#[derive(Debug)]
pub struct SectionView {
    pub heading: &'static str,
    pub settings: &'static [SettingView],
}

/// What one setting shows on a generator's page, each kind a type of its own.
#[derive(Debug)]
pub enum SettingView {
    Choice(ChoiceView),
    Number(NumberView),
    Toggle(ToggleView),
    Octave(OctaveView),
    Track(TrackView),
    Progression(ProgressionView),
    GuitarBar(GuitarBarView),
    Offsets(OffsetsView),
    DriftValues(DriftValuesView),
    When(WhenView),
    InheritedChoice(InheritedChoiceView),
    Gauge(GaugeView),
    Sections(SectionsView),
    Time(TimeView),
    Steps(StepsView),
    Shape(ShapeView),
    Restart(RestartView),
    Section(SectionView),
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

impl GeneratorView {
    /// Every setting the view shows, its mode's first, then each column's, a section's settings in its place.
    pub fn every_setting(&self) -> Vec<&'static SettingView> {
        let mut every: Vec<&'static SettingView> = self.mode.into_iter().collect();
        for column in self.columns {
            for setting in column.settings {
                every.extend(setting.with_inside());
            }
        }
        every
    }
}

impl SettingView {
    /// The view itself, or a section's settings where it is one.
    fn with_inside(&'static self) -> Vec<&'static SettingView> {
        match self {
            SettingView::Section(SectionView { settings, .. }) => settings.iter().collect(),
            _ => vec![self],
        }
    }
}

/// The view of a kind of generator, where one describes it.
pub fn view_of(kind: &str) -> Option<&'static GeneratorView> {
    lookup(VIEWS, &kind).copied()
}

/// Each generator kind's view, by the kind's name.
pub static VIEWS: &[(&str, &GeneratorView)] = &[
    (generator_names::ARP, &ARP),
    (generator_names::CHORDS, &CHORDS),
    (spec::DRIFT, &DRIFT),
    (generator_names::ACCOMPANIMENT, &ACCOMPANIMENT),
    (generator_names::HOCKET, &HOCKET),
    (generator_names::MUSICIAN, &MUSICIAN),
    (generator_names::PHRASING, &PHRASING),
    (generator_names::SHAPES, &SHAPES),
    (generator_names::TIMING, &TIMING),
];
