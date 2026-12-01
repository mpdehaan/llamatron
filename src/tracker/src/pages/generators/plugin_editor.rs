// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's page: its name,
//! whether it is enabled, its mode where it has one, then each column of its plugin's view as fields.

use std::rc::Rc;

use llamatron_engine::units::AUGMENTED_FIFTH;
use llamatron_engine::units::DIMINISHED_FIFTH;
use llamatron_engine::units::MAJOR_THIRD;
use llamatron_engine::units::MINOR_THIRD;
use llamatron_engine::units::PERFECT_FIFTH;
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{
    GENERATOR_ENABLED, GENERATOR_RESTART, RESTARTS, SHAPE_PARTS, SHAPE_THENS, TIME_CHOICES,
};
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_model::schema::tables::plugins::PLUGINS;
use llamatron_model::schema::tables::settings::{Described, Plain};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_names::{file_format, fill, spec, words};
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::dialogs::rename::ask_rename;
use crate::forms::handlers::with_edit_handlers;
use crate::forms::nodes::{ChoiceField, Edit, Field, NumberField};
use crate::keybindings::{KeyClass, PluginEditor as Keys};
use crate::pages::field_page::{map_fields, Form, Node};
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::generators_page::listed_kinds;
use crate::pages::generators::octave_edit::octave_end;
use crate::pages::generators::view_edit::{switch_enabled, with_view_handlers, ViewEdit};
use crate::settings::{named_in, shown_octave};
use crate::tables::generator_views::{
    view_of, ChoiceView, GaugeView, GeneratorView, InheritedChoiceView, NumberView, SettingView,
    ToggleView, VIEWS,
};
use crate::ui::app::App;
use crate::ui::page::Identity;
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::controls::horizontal_gauge::{Breadth, WordedGauge};
use crate::widgets::panels::table::{widths, TableColumn};

/// The shapes' least and most percent where a shape names none of its own, and the percent that leaves a note as it is;
/// and a scale's third and fifth, two and four steps above a degree.
const LEAST_SHAPE_PERCENT: i64 = 10;
const MOST_SHAPE_PERCENT: i64 = 200;
const THIRD_STEPS: i64 = 2;
const FIFTH_STEPS: i64 = 4;

/// The highest a shape's start or end may be, in percent, for Density and for Swell.
const MOST_DENSITY_PERCENT: i64 = 100;
const MOST_SWELL_PERCENT: i64 = 200;

const NAME: usize = 0;
/// How many steps an arpeggiator's offsets start with when its Offsets field first opens them.
const NEW_OFFSET_STEPS: usize = 8;

/// A musician's table of the song's kinds of section as its view describes it: its caption, the setting saying whether
/// it plays in a kind and its label, the setting saying how much and its label, and the choices of how much.
#[derive(Clone, Copy)]
struct SectionTable<'a> {
    caption: &'a str,
    plays: (&'a str, &'a str),
    played: (&'a str, &'a str),
    choices: &'a [Plain],
}

#[derive(Clone)]
pub struct PluginEditor {
    pub kind: &'static str,
    pub name: String,
}

/// A plugin's word for what its page edits.
pub fn caption_word(kind: &str) -> &'static str {
    use llamatron_strings::plugin_texts::{
        arp, chords, drift, guitarify, hocket, musician, phrasing, shapes, timing,
    };
    match kind {
        words::ARP => arp::MSG_CAPTION_WORD,
        words::CHORDS => chords::MSG_CAPTION_WORD,
        spec::DRIFT => drift::MSG_CAPTION_WORD,
        words::GUITARIFY => guitarify::MSG_CAPTION_WORD,
        words::HOCKET => hocket::MSG_CAPTION_WORD,
        words::MUSICIAN => musician::MSG_CAPTION_WORD,
        words::PHRASING => phrasing::MSG_CAPTION_WORD,
        words::SHAPES => shapes::MSG_CAPTION_WORD,
        _ => timing::MSG_CAPTION_WORD,
    }
}

fn plain_text(value: &Plain) -> String {
    match value {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Flag(flag) => flag.to_string(),
        _ => String::new(),
    }
}

fn plain_data(value: &Plain) -> Data {
    match value {
        Plain::Text(text) => Data::text(text),
        Plain::Whole(whole) => Data::whole(*whole),
        Plain::Float(number) => Data::Float(*number),
        Plain::Flag(flag) => Data::Bool(*flag),
        Plain::Null => Data::Null,
        Plain::List(items) => Data::List(items.iter().map(plain_data).collect()),
    }
}

/// The setting an edit of a view writes and the value it writes there, None leaving it out of the file where the value is
/// the one the generator takes unwritten; or None where the edit writes nothing of the view's own.
pub fn view_write(
    view: &SettingView,
    edit: &Edit,
    mode: Option<&str>,
) -> Option<(&'static str, Option<Data>)> {
    if let SettingView::When { view, .. } = view {
        return view_write(view, edit, mode);
    }
    if *edit == Edit::Clear {
        return setting_name(view).map(|setting| (setting, None));
    }
    let written = match (view, edit) {
        (
            SettingView::Choice(ChoiceView {
                setting,
                choices,
                default,
                ..
            }),
            Edit::Choice(chosen),
        ) => {
            let value = choices
                .iter()
                .find(|choice| plain_text(choice) == *chosen)
                .map_or_else(|| Data::text(chosen), plain_data);
            (*setting, (value != plain_data(default)).then_some(value))
        }
        (
            SettingView::InheritedChoice(InheritedChoiceView {
                setting,
                inherited_choice,
                ..
            }),
            Edit::Choice(chosen),
        ) => (
            *setting,
            (chosen != inherited_choice).then(|| Data::text(chosen)),
        ),
        (SettingView::Track { setting, .. }, Edit::Choice(chosen)) => (
            *setting,
            (chosen != marks::MSG_NONE_SHOWN).then(|| Data::text(chosen)),
        ),
        (
            SettingView::Number(NumberView {
                setting, default, ..
            }),
            Edit::Number(number),
        ) => {
            let unwritten = match default {
                Some(default) => plain_data(default) == Data::whole(*number),
                None => *number == 0,
            };
            (*setting, (!unwritten).then_some(Data::whole(*number)))
        }
        (
            SettingView::Gauge(GaugeView {
                setting, default, ..
            }),
            Edit::Number(number),
        ) => (
            *setting,
            (number != default).then_some(Data::whole(*number)),
        ),
        (
            SettingView::Octave {
                setting, default, ..
            },
            Edit::Number(number),
        ) => (
            *setting,
            (number != default).then_some(Data::whole(*number)),
        ),
        (
            SettingView::Toggle(ToggleView {
                setting,
                default,
                by_mode,
                ..
            }),
            Edit::Toggle(on),
        ) => {
            let in_mode = by_mode
                .and_then(|by_mode| {
                    by_mode
                        .iter()
                        .find(|(chosen, _)| Some(plain_text(chosen).as_str()) == mode)
                })
                .map_or(*default, |(_, on)| *on);
            (*setting, (*on != in_mode).then_some(Data::Bool(*on)))
        }
        (SettingView::Time { setting, first, .. }, Edit::Choice(chosen)) => (
            *setting,
            (Some(chosen.as_str()) != *first).then(|| Data::text(chosen)),
        ),
        (SettingView::Restart, Edit::Choice(chosen)) => (
            GENERATOR_RESTART,
            (chosen != RESTARTS[0]).then(|| Data::text(chosen)),
        ),
        _ => return None,
    };
    Some(written)
}

/// The lowest and highest number a generator's setting may hold, as its table of settings describes it.
fn setting_limits(kind: &str, setting: &str) -> (i64, i64) {
    let table = llamatron_model::objects::named::plugin_table(kind).unwrap_or(&[]);
    match table
        .iter()
        .find(|found| found.name == setting)
        .map(|found| found.described)
    {
        Some(Described::WholeNumber {
            lowest, highest, ..
        }) => (lowest.unwrap_or(i64::MIN), highest.unwrap_or(i64::MAX)),
        _ => (i64::MIN, i64::MAX),
    }
}

/// What a drift's scale or root may be, (none) aside: the set's scales by name, or the roots.
fn drift_choices(app: &App, setting: &str) -> Vec<String> {
    if setting.ends_with("_scale") {
        let names: Vec<String> = app
            .document
            .get_setlist()
            .items(file_format::Section::SCALES)
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        return crate::settings::sorted_names(&names);
    }
    llamatron_model::values::tables::note::ROOT_NAMES
        .iter()
        .map(|name| name.to_string())
        .collect()
}

/// The lowest and highest octave a generator's setting may hold, as its table of settings describes it.
pub(crate) fn octave_limits(kind: &str, setting: &str) -> (i64, i64) {
    let table = llamatron_model::objects::named::plugin_table(kind).unwrap_or(&[]);
    match table
        .iter()
        .find(|found| found.name == setting)
        .map(|found| found.described)
    {
        Some(Described::WholeNumber {
            lowest, highest, ..
        }) => (lowest.unwrap_or(MIN_OCTAVE), highest.unwrap_or(MAX_OCTAVE)),
        _ => (MIN_OCTAVE, MAX_OCTAVE),
    }
}

fn data_text(value: &Data) -> String {
    match value {
        Data::Text(text) => text.clone(),
        Data::Whole(whole) => whole.to_string(),
        Data::Bool(flag) => if *flag { "True" } else { "False" }.to_string(),
        _ => String::new(),
    }
}

/// What a page asks of a generator's settings while its fields are made: its data as written, its table of settings,
/// and whether it is built into a track or a clip, which is off until enabled.
pub struct Made<'a> {
    data: &'a Data,
    table: &'static [llamatron_model::schema::tables::settings::Setting],
    /// Where the generator lives, which answers its fields' events; none for the shapes a scene or a clip holds.
    home: Option<GeneratorHome>,
    /// The generator's kind, as its view is named.
    kind: &'static str,
    view: &'static GeneratorView,
    app: &'a App,
    next_id: usize,
    /// Each field's id with the view it shows, for an edit to find its setting by.
    views: Vec<(usize, &'static SettingView)>,
}

impl<'a> Made<'a> {
    fn id(&mut self) -> usize {
        self.next_id += 1;
        self.next_id
    }

    fn written(&self, setting: &str) -> Option<&'a Data> {
        self.data.get(setting).filter(|value| !value.is_null())
    }

    /// The fields made from a generator's data, its kind naming its view and its table of settings.
    pub fn of(
        app: &'a App,
        kind: &'static str,
        data: &'a Data,
        home: &GeneratorHome,
    ) -> Option<Made<'a>> {
        let view = view_of(kind)?;
        let table = llamatron_model::objects::named::plugin_table(kind).unwrap_or(&[]);
        Some(Made {
            data,
            table,
            home: Some(home.clone()),
            kind,
            view,
            app,
            next_id: NAME,
            views: Vec::new(),
        })
    }

    /// The fields made from a scene's or a clip's data, which no generator's view describes, for the shapes they hold.
    pub fn over(app: &'a App, data: &'a Data) -> Made<'a> {
        Made {
            data,
            table: &[],
            home: None,
            kind: VIEWS[0].0,
            view: VIEWS[0].1,
            app,
            next_id: NAME,
            views: Vec::new(),
        }
    }

    /// A shape's section, its heading taking the next id.
    pub fn shape_section(&mut self, shape: &str) -> Vec<Field> {
        let id = self.id();
        self.shape_fields(id, shape)
    }

    /// The generator's mode, as its view's mode setting chooses it, where its view has one.
    pub fn mode(&self) -> Option<String> {
        self.view.mode.map(|mode| self.chosen(mode))
    }

    /// Each field made so far by its id, with the view it shows.
    pub fn views(&self) -> &[(usize, &'static SettingView)] {
        &self.views
    }

    /// The same, its fields' ids counting on from an id, so that several generators' fields on one page stay apart.
    pub fn counting_from(mut self, id: usize) -> Made<'a> {
        self.next_id = id;
        self
    }

    pub fn is_enabled(&self) -> bool {
        match self.written(GENERATOR_ENABLED) {
            Some(value) => value.is_true(),
            None => !self.home.as_ref().is_some_and(GeneratorHome::is_built_in),
        }
    }

    /// The generator as a tab of a track's or a clip's page: whether it is on and its mode across the top, then its columns,
    /// each section of its view a column of its own.
    pub fn tab(&mut self, label: &str) -> crate::widgets::panels::tab_box::Tab {
        use crate::widgets::panels::tab_box::{Tab, TabColumn};
        let mut top = vec![self.enabled_field()];
        let view = self.view;
        let mode = view.mode.map(|mode| self.chosen(mode));
        if let Some(mode_view) = view.mode {
            top.extend(self.fields_of(mode_view));
        }
        let mut columns = Vec::new();
        for column in view.columns {
            if !column.modes.is_empty()
                && !column
                    .modes
                    .iter()
                    .any(|each| Some(plain_text(each)) == mode)
            {
                continue;
            }
            let mut own = Vec::new();
            let mut sections = Vec::new();
            for setting in column.settings {
                if let SettingView::Section { heading, settings } = setting {
                    let mut fields: Vec<Field> = settings
                        .iter()
                        .flat_map(|inside| self.fields_of(inside))
                        .collect();
                    fields.retain(|field| !field.is_heading());
                    sections.push(TabColumn::new(Some(heading), fields));
                } else {
                    let mut fields = self.fields_of(setting);
                    fields.retain(|field| !field.is_heading());
                    own.extend(fields);
                }
            }
            if !own.is_empty() {
                columns.push(TabColumn::new(column.heading, own));
            }
            columns.extend(sections);
        }
        let mut tab = Tab::new(label, columns);
        tab.top = top;
        tab.on = Some(self.is_enabled());
        tab
    }

    fn chosen(&self, setting: &SettingView) -> String {
        let SettingView::Choice(ChoiceView {
            setting, default, ..
        }) = setting
        else {
            return String::new();
        };
        self.written(setting)
            .map_or_else(|| plain_text(default), data_text)
    }

    fn limits_of(&self, setting: &str) -> (Option<i64>, Option<i64>) {
        match self
            .table
            .iter()
            .find(|found| found.name == setting)
            .map(|found| found.described)
        {
            Some(Described::WholeNumber {
                lowest, highest, ..
            }) => (lowest, highest),
            _ => (None, None),
        }
    }

    /// The musician's kind, which plays the instrument named: whether it plays pitches, and how it gives way and holds its notes.
    fn musician_kind(&self) -> (&'static str, bool, &'static str, &'static str) {
        use crate::tables::choices::MUSICIAN_KINDS;
        let instrument = self
            .written(file_format::TrackSetting::INSTRUMENT)
            .map_or("rhythm guitarist".to_string(), data_text);
        *MUSICIAN_KINDS
            .iter()
            .find(|(name, ..)| *name == instrument)
            .unwrap_or(&MUSICIAN_KINDS[0])
    }

    /// One of the musician's settings, or what the musician does with it left out.
    fn musician_own(&self, setting: &str) -> String {
        if let Some(written) = self.written(setting) {
            return data_text(written);
        }
        let (_, _, gives_way, notes) = self.musician_kind();
        match setting {
            words::GIVES_WAY => gives_way.to_string(),
            file_format::SetlistSetting::NOTES => notes.to_string(),
            _ => crate::tables::choices::MUSICIAN_DEFAULTS
                .iter()
                .find(|(name, _)| *name == setting)
                .map_or(String::new(), |(_, value)| plain_text(value)),
        }
    }

    /// Whether a condition a field shows only when holds: the musician plays pitches, or names a tune.
    fn holds(&self, condition: &str) -> bool {
        if condition == words::PLAYS_PITCHES {
            return self.musician_kind().1;
        }
        self.written(words::TUNE_FROM).is_some()
    }

    /// A drift's rows, a value each, with a cell for each of its two versions.
    fn drift_rows(&mut self) -> Vec<Field> {
        let order = [
            file_format::TrackSetting::VELOCITY,
            file_format::Row::PROBABILITY,
            file_format::Row::DEGREE,
            file_format::DriftValue::DEGREE_RANDOM,
            file_format::SongSetting::SCALE,
            file_format::DriftValue::SCALE_PROBABILITY,
            file_format::ScaleSetting::ROOT,
            file_format::DriftValue::ROOT_PROBABILITY,
        ];
        let mut rows = Vec::new();
        for value in order {
            let label = named_in(labels::MSG_DRIFT_VALUE_LABELS, value);
            let mut cells = Vec::new();
            for version in [file_format::DriftVersion::A, file_format::Accidental::FLAT] {
                let setting = format!("{version}_{value}");
                let cell_id = self.id();
                let cell = if value == file_format::SongSetting::SCALE
                    || value == file_format::ScaleSetting::ROOT
                {
                    let current = self
                        .written(&setting)
                        .map_or(marks::MSG_NONE_SHOWN.to_string(), data_text);
                    Field::custom(cell_id, &label, &current)
                        .with_adjust()
                        .with_enter(legends::What::CHOOSE)
                        .with_clear(legends::What::CLEAR)
                        .writing(&setting)
                } else {
                    let number = self.written(&setting).and_then(Data::as_whole).unwrap_or(0);
                    Field::custom(cell_id, &label, &number.to_string())
                        .with_adjust()
                        .with_enter(legends::What::EDIT)
                        .with_clear(legends::What::CLEAR)
                        .writing(&setting)
                };
                cells.push(cell);
            }
            let row_id = self.id();
            rows.push(Field::cells(row_id, &label, cells).stepped());
        }
        rows
    }

    /// A musician's table of the song's kinds of section: whether it plays in each, and how much of it.
    fn section_table(&mut self, table: SectionTable<'_>) -> Vec<Field> {
        use llamatron_model::schema::tables::file_format::{SceneSetting, SECTION_KINDS};
        let SectionTable {
            caption,
            plays,
            played,
            choices,
        } = table;
        let song = self.app.document.song();
        let used: Vec<String> = song
            .scenes()
            .iter()
            .filter_map(|scene| {
                scene
                    .get_written(SceneSetting::SECTION)
                    .and_then(Data::as_str)
                    .map(str::to_string)
            })
            .collect();
        let by_section = self.written(words::BY_SECTION);
        let own = |kind: &str, name: &str| {
            by_section
                .and_then(|sections| sections.get(kind))
                .and_then(|section| section.get(name))
                .filter(|value| !value.is_null())
                .cloned()
        };
        let kinds: Vec<&str> = SECTION_KINDS
            .iter()
            .filter(|kind| {
                used.iter().any(|each| each == *kind)
                    || own(kind, plays.0).is_some()
                    || own(kind, played.0).is_some()
            })
            .copied()
            .collect();
        let toggle_marks = [marks::MSG_TOGGLE_ON, marks::MSG_FIELD_TOGGLE_OFF];
        let (toggle_picks, played_picks) = (false, true);
        let toggle_values = toggle_marks.map(str::to_string).to_vec();
        let played_values: Vec<String> = choices.iter().map(plain_text).collect();
        let widths = widths(&[
            TableColumn::fitting(plays.1, &toggle_values, toggle_picks),
            TableColumn::fitting(played.1, &played_values, played_picks),
        ]);
        let mut rows = Vec::new();
        for (place, kind) in kinds.iter().enumerate() {
            let on = own(kind, plays.0).is_none_or(|value| value.is_true());
            let toggle_id = self.id();
            let mut cells = vec![Field::toggle(toggle_id, plays.1, on)];
            let played_id = self.id();
            if on {
                let current =
                    own(kind, played.0).map_or(words::WHOLE.to_string(), |value| data_text(&value));
                cells.push(
                    Field::custom(played_id, played.1, &current)
                        .with_adjust()
                        .with_enter(legends::What::CHOOSE),
                );
            } else {
                cells.push(Field::custom(
                    played_id,
                    played.1,
                    marks::MSG_SITS_OUT_SHOWN,
                ));
            }
            let row_id = self.id();
            let caption = (place == 0).then(|| {
                (
                    caption.to_string(),
                    vec![plays.1.to_string(), played.1.to_string()],
                )
            });
            rows.push(Field::cells(row_id, kind, cells).table_row(widths.clone(), caption));
        }
        rows
    }

    /// A Guitarify's bar as its field shows it: the ready-made bar it is, or custom, with its cells and their length.
    fn bar_shown(&self) -> String {
        use crate::tables::choices::{DEFAULT_READY_BAR, READY_BARS};
        let (_, default_cell, default_strokes, default_accents) = DEFAULT_READY_BAR;
        let texts = |value: Option<&Data>| {
            value
                .and_then(Data::as_list)
                .map(|items| items.iter().map(data_text).collect::<Vec<_>>())
        };
        let bar = texts(self.written(file_format::GuitarifySetting::BAR)).unwrap_or_else(|| {
            default_strokes
                .iter()
                .map(|stroke| stroke.to_string())
                .collect()
        });
        let accents: Vec<bool> = if self.written(file_format::GuitarifySetting::BAR).is_none()
            && self
                .written(file_format::GuitarifySetting::ACCENTS)
                .is_none()
        {
            default_accents.to_vec()
        } else {
            let written: Vec<bool> = self
                .written(file_format::GuitarifySetting::ACCENTS)
                .and_then(Data::as_list)
                .map_or(Vec::new(), |items| {
                    items.iter().map(|item| item.is_true()).collect()
                });
            (0..bar.len())
                .map(|place| written.get(place).copied().unwrap_or(false))
                .collect()
        };
        let cell = self
            .written(file_format::GuitarifySetting::CELL)
            .map_or(default_cell.to_string(), data_text);
        let ready = READY_BARS
            .iter()
            .find(|(_, ready_cell, strokes, ready_accents)| {
                *ready_cell == cell
                    && strokes
                        .iter()
                        .map(|stroke| stroke.to_string())
                        .collect::<Vec<_>>()
                        == bar
                    && ready_accents.to_vec() == accents
            });
        let name = ready.map_or(labels::MSG_OWN_BAR.to_string(), |(name, ..)| {
            named_in(labels::MSG_READY_BAR_NAMES, name)
        });
        named(
            marks::MSG_GUITAR_BAR_SHOWN,
            &[
                (fill::NAME, name.as_str().into()),
                (fill::COUNT, bar.len().into()),
                (fill::CELL, cell.as_str().into()),
            ],
        )
    }

    /// A shape's section: its heading, then its start and end, each a percentage, how long it takes, and what it does then.
    fn shape_fields(&mut self, id: usize, shape: &str) -> Vec<Field> {
        let (lowest, highest) = match shape {
            file_format::Shape::DENSITY => (0, MOST_DENSITY_PERCENT),
            file_format::Shape::SWELL => (0, MOST_SWELL_PERCENT),
            _ => (LEAST_SHAPE_PERCENT, MOST_SHAPE_PERCENT),
        };
        let name = named_in(labels::MSG_SHAPE_NAMES, shape);
        let setting = |part: &str| format!("{shape}_{part}");
        let label = |part: &str| {
            named(
                &named_in(labels::MSG_SHAPE_FIELD_LABELS, part),
                &[(fill::SHAPE, name.as_str().into())],
            )
        };
        let part_label = |part: &str| named_in(labels::MSG_SHAPE_PART_LABELS, part);
        let is_set = SHAPE_PARTS
            .iter()
            .any(|part| self.written(&setting(part)).is_some());
        let mut fields = vec![Field::heading(id, &name, is_set)];
        for part in [file_format::RampPart::START, file_format::RampPart::END] {
            let written = self.written(&setting(part)).and_then(Data::as_i64);
            let shown = written.map_or(marks::MSG_NONE_SHOWN.to_string(), |percent| {
                named(
                    marks::MSG_SHAPE_PERCENT_SHOWN,
                    &[(fill::PERCENT, percent.into())],
                )
            });
            let field_id = self.id();
            fields.push(
                Field::number(NumberField {
                    id: field_id,
                    label: &label(part),
                    number: written,
                    lowest: Some(lowest),
                    highest: Some(highest),
                    start: UNCHANGED_PERCENT,
                    shown: Some(shown),
                })
                .with_clear(legends::What::CLEAR)
                .with_shown_label(&part_label(part))
                .writing(&setting(part)),
            );
        }
        let over_id = self.id();
        let over = self.time_field(
            over_id,
            &label(file_format::RampPart::OVER),
            &setting(file_format::RampPart::OVER),
            labels::MSG_WHOLE_SPAN,
        );
        fields.push(
            over.with_shown_label(&part_label(file_format::RampPart::OVER))
                .writing(&setting(file_format::RampPart::OVER)),
        );
        let then = self
            .written(&setting(file_format::ShapePart::THEN))
            .map_or(SHAPE_THENS[0].to_string(), data_text);
        let then_id = self.id();
        fields.push(
            Field::choice(ChoiceField {
                id: then_id,
                label: &label(file_format::ShapePart::THEN),
                choices: SHAPE_THENS.iter().map(|each| each.to_string()).collect(),
                current: &then,
                ..ChoiceField::default()
            })
            .with_shown_label(&part_label(file_format::ShapePart::THEN))
            .writing(&setting(file_format::ShapePart::THEN)),
        );
        fields
    }

    /// A length of time chosen from the plain lengths, the first choice standing for none of its own.
    fn time_field(&mut self, id: usize, label: &str, setting: &str, first: &str) -> Field {
        let mut times: Vec<String> = TIME_CHOICES
            .iter()
            .filter(|time| **time != first)
            .map(|time| time.to_string())
            .collect();
        let current = self.written(setting).map_or(first.to_string(), data_text);
        if current != first && !times.contains(&current) {
            times.push(current.clone());
        }
        let mut choices = vec![first.to_string()];
        choices.extend(times);
        let name = |choice: &str| named_in(labels::MSG_TIME_NAMES, choice);
        let names: Vec<String> = choices.iter().map(|choice| name(choice)).collect();
        let mut field = Field::choice(ChoiceField {
            id,
            label,
            choices,
            current: &current,
            shown: Some(name(&current)),
        })
        .with_clear(&name(first));
        field = field.with_names(names);
        field
    }

    /// Whether the generator is on, switched where its home is known.
    fn enabled_field(&mut self) -> Field {
        let on = self.is_enabled();
        let id = self.id();
        let field = Field::toggle(id, labels::MSG_ENABLED_LABEL, on);
        let Some(home) = self.home.clone() else {
            return field;
        };
        field.on_press(move |app| switch_enabled(app, &home, on))
    }

    /// The fields a view shows, the one the view itself shows answering its events through the generator's home,
    /// where it is known.
    fn fields_of(&mut self, setting: &'static SettingView) -> Vec<Field> {
        let id = self.id();
        self.views.push((id, setting));
        let fields = self.view_fields(id, setting);
        let Some(home) = self.home.clone() else {
            return fields;
        };
        let mut handled = Vec::new();
        for field in fields {
            if field.id != id {
                handled.push(field);
                continue;
            }
            let view_edit = ViewEdit {
                home: home.clone(),
                kind: self.kind,
                view: setting,
            };
            handled.push(with_view_handlers(field, view_edit));
        }
        handled
    }

    /// The fields a view shows, the first of them taking an id.
    fn view_fields(&mut self, id: usize, setting: &'static SettingView) -> Vec<Field> {
        match setting {
            SettingView::Choice(view) => self.choice_field(id, view),
            SettingView::Number(view) => self.number_field(id, view),
            SettingView::Toggle(view) => self.toggle_field(id, view),
            SettingView::Octave { .. } => self.octave_field(id, setting),
            SettingView::Track { setting, label } => self.track_field(id, setting, label),
            SettingView::Offsets { setting, label } => self.offsets_field(id, setting, label),
            SettingView::Time {
                setting,
                label,
                first,
            } => vec![self.time_field(
                id,
                label,
                setting,
                first.unwrap_or(marks::MSG_PATTERN_STEP_SHOWN),
            )],
            SettingView::Steps { label, .. } => {
                vec![Field::custom(id, label, marks::MSG_CONFIGURE_STEPS)
                    .with_enter(legends::What::EDIT)]
            }
            SettingView::Restart => self.restart_field(id),
            SettingView::Gauge(view) => self.gauge_field(id, view),
            SettingView::When { view, when } => {
                if !self.holds(when) {
                    return Vec::new();
                }
                self.fields_of(view)
            }
            SettingView::Progression { label } => self.progression_field(id, label),
            SettingView::Shape { shape } => self.shape_fields(id, shape),
            SettingView::DriftValues => self.drift_rows(),
            SettingView::Sections {
                caption,
                plays,
                plays_label,
                played,
                played_label,
                played_choices,
                defaults: _,
            } => self.section_table(SectionTable {
                caption,
                plays: (plays, plays_label),
                played: (played, played_label),
                choices: played_choices,
            }),
            SettingView::InheritedChoice(view) => self.inherited_choice_field(id, view),
            SettingView::GuitarBar { label } => {
                vec![Field::custom(id, label, &self.bar_shown()).with_enter(legends::What::EDIT)]
            }
            SettingView::Section { heading, settings } => {
                self.section_fields(id, heading, settings)
            }
        }
    }

    /// A choice of a setting's values, each shown by its name where the view names it.
    fn choice_field(&mut self, id: usize, view: &ChoiceView) -> Vec<Field> {
        let ChoiceView {
            setting,
            label,
            choices,
            default,
            names,
        } = view;
        let current = self
            .written(setting)
            .map_or_else(|| plain_text(default), data_text);
        let choices: Vec<String> = choices.iter().map(plain_text).collect();
        let shown = names.map(|names| {
            names
                .iter()
                .find(|(choice, _)| plain_text(choice) == current)
                .map_or(current.clone(), |(_, name)| name.to_string())
        });
        let mut field = Field::choice(ChoiceField {
            id,
            label,
            choices: choices.clone(),
            current: &current,
            shown,
        });
        if let Some(names) = names {
            let shown_names = choices
                .iter()
                .map(|choice| {
                    names
                        .iter()
                        .find(|(found, _)| plain_text(found) == *choice)
                        .map_or(choice.clone(), |(_, name)| name.to_string())
                })
                .collect();
            field = field.with_names(shown_names);
        }
        vec![field]
    }

    /// A number within its setting's bounds, shown as the view words it, and cleared to its default.
    fn number_field(&mut self, id: usize, view: &NumberView) -> Vec<Field> {
        let NumberView {
            setting,
            label,
            default,
            shown,
            zero_shown,
        } = view;
        let number = self.written(setting).and_then(Data::as_i64);
        let (lowest, highest) = self.limits_of(setting);
        let default = default
            .as_ref()
            .map(plain_text)
            .and_then(|text| text.parse::<i64>().ok());
        let number_shown = |number: i64| {
            if number == 0 && zero_shown.is_some() {
                return zero_shown.map(str::to_string);
            }
            shown.map(|template| named(template, &[(fill::NUMBER, number.into())]))
        };
        let (value, start, text) = match (number, default) {
            (None, None) => (
                None,
                lowest.unwrap_or(0),
                Some(marks::MSG_NONE_SHOWN.to_string()),
            ),
            (None, Some(default)) => (Some(default), default, number_shown(default)),
            (Some(number), _) => (Some(number), lowest.unwrap_or(0), number_shown(number)),
        };
        let cleared = default.map_or(marks::MSG_NONE_SHOWN.to_string(), |default| {
            number_shown(default).unwrap_or_else(|| default.to_string())
        });
        vec![Field::number(NumberField {
            id,
            label,
            number: value,
            lowest,
            highest,
            start,
            shown: text,
        })
        .with_clear(&cleared)]
    }

    /// An on or off setting, its default the mode's where the view gives one by mode.
    fn toggle_field(&mut self, id: usize, view: &ToggleView) -> Vec<Field> {
        let ToggleView {
            setting,
            label,
            default,
            by_mode,
        } = view;
        let mode = self.view.mode.map(|mode| self.chosen(mode));
        let toggle_default = by_mode
            .and_then(|by_mode| {
                by_mode
                    .iter()
                    .find(|(found, _)| Some(plain_text(found)) == mode)
                    .map(|(_, on)| *on)
            })
            .unwrap_or(*default);
        let on = self
            .written(setting)
            .map_or(toggle_default, |value| value.is_true());
        vec![Field::toggle(id, label, on)]
    }

    /// An octave, as the set numbers octaves.
    /// An end of a range of octaves as a number in the set's octave labels, typed and stepped within the ends its
    /// description and the other end leave, Bksp giving back its default.
    fn octave_field(&mut self, id: usize, view: &'static SettingView) -> Vec<Field> {
        let Some(end) = octave_end(self.kind, view) else {
            return Vec::new();
        };
        let written = |setting: &str| self.written(setting).and_then(Data::as_i64);
        let octave = written(end.setting).unwrap_or(end.default);
        let (lowest, highest) = end.range(&written);
        let setlist = self.app.document.get_setlist();
        let shown = |octave| shown_octave(setlist, octave);
        let default = shown(end.default);
        let field = Field::number(NumberField {
            id,
            label: end.label,
            number: Some(shown(octave)),
            lowest: Some(shown(lowest)),
            highest: Some(shown(highest)),
            start: default,
            shown: None,
        });
        vec![field
            .with_enter(legends::What::EDIT)
            .with_clear(&default.to_string())]
    }

    /// A track of the song chosen by name, or none.
    fn track_field(&mut self, id: usize, setting: &str, label: &str) -> Vec<Field> {
        let named_track = self
            .written(setting)
            .map_or(marks::MSG_NONE_SHOWN.to_string(), data_text);
        let mut tracks: Vec<String> = self
            .app
            .document
            .song()
            .track_names()
            .into_iter()
            .map(str::to_string)
            .collect();
        if named_track != marks::MSG_NONE_SHOWN && !tracks.contains(&named_track) {
            tracks.push(named_track.clone());
        }
        let mut choices = vec![marks::MSG_NONE_SHOWN.to_string()];
        choices.extend(crate::settings::sorted_names(&tracks));
        vec![Field::choice(ChoiceField {
            id,
            label,
            choices,
            current: &named_track,
            ..ChoiceField::default()
        })
        .with_clear(marks::MSG_NONE_SHOWN)]
    }

    /// A row of offsets, each a number or a step left out, edited in their own editor.
    fn offsets_field(&mut self, id: usize, setting: &str, label: &str) -> Vec<Field> {
        let shown = self.written(setting).and_then(Data::as_list).map_or(
            marks::MSG_NONE_SHOWN.to_string(),
            |offsets| {
                offsets
                    .iter()
                    .map(|offset| {
                        offset
                            .as_whole()
                            .map_or(marks::MSG_NO_NUMBER_MARK.to_string(), |whole| {
                                whole.to_string()
                            })
                    })
                    .collect::<Vec<_>>()
                    .join(marks::MSG_NUMBER_ROW_GAP)
            },
        );
        vec![Field::custom(id, label, &shown)
            .with_enter(legends::What::EDIT)
            .with_clear(marks::MSG_NONE_SHOWN)]
    }

    /// When the generator starts again, each choice shown by its name.
    fn restart_field(&mut self, id: usize) -> Vec<Field> {
        let current = self
            .written(GENERATOR_RESTART)
            .map_or(RESTARTS[0].to_string(), data_text);
        let choices: Vec<String> = RESTARTS.iter().map(|choice| choice.to_string()).collect();
        let names: Vec<String> = RESTARTS
            .iter()
            .map(|choice| named_in(labels::MSG_RESTART_NAMES, choice))
            .collect();
        let mut field = Field::choice(ChoiceField {
            id,
            label: labels::MSG_RESTART_LABEL,
            choices,
            current: &current,
            shown: Some(named_in(labels::MSG_RESTART_NAMES, &current)),
        });
        field = field.with_names(names);
        vec![field]
    }

    /// A number drawn as a gauge from its lowest to its highest.
    fn gauge_field(&mut self, id: usize, view: &GaugeView) -> Vec<Field> {
        let GaugeView {
            setting,
            label,
            lowest,
            highest,
            default,
        } = view;
        let number = self
            .written(setting)
            .and_then(Data::as_whole)
            .map_or(*default, |whole| whole as i64);
        let steps = highest - lowest;
        let place = number.to_string();
        let gauge = WordedGauge {
            share: (number - lowest) as f64 / steps.max(1) as f64,
            cells: steps.max(0) as usize,
            value: &place,
            breadth: Breadth::Bare,
        };
        let shown = gauge.shown();
        vec![Field::number(NumberField {
            id,
            label,
            number: Some(number),
            lowest: Some(*lowest),
            highest: Some(*highest),
            start: *lowest,
            shown: Some(shown),
        })]
    }

    /// A chord progression, shown as roman numerals in the song's scale, edited in its own editor.
    fn progression_field(&mut self, id: usize, label: &str) -> Vec<Field> {
        let song = self.app.document.song();
        let shape = song
            .get_scale_name()
            .map(|scale| {
                crate::music::patterns::scale_half_steps(self.app.document.get_setlist(), &scale)
            })
            .filter(|shape| !shape.is_empty())
            .unwrap_or_else(|| MAJOR_SHAPE.to_vec());
        let chords: Vec<i64> =
            self.written(words::CHORDS)
                .and_then(Data::as_list)
                .map_or(vec![1], |chords| {
                    chords
                        .iter()
                        .filter_map(Data::as_whole)
                        .map(|whole| whole as i64)
                        .collect()
                });
        let accidentals: Vec<Option<String>> = self
            .written(words::ACCIDENTALS)
            .and_then(Data::as_list)
            .map_or(Vec::new(), |items| {
                items
                    .iter()
                    .map(|item| item.as_str().map(str::to_string))
                    .collect()
            });
        let numerals: Vec<String> = chords
            .iter()
            .enumerate()
            .map(|(place, degree)| {
                roman_numeral(
                    &shape,
                    *degree,
                    accidentals.get(place).cloned().flatten().as_deref(),
                )
            })
            .collect();
        vec![
            Field::custom(id, label, &numerals.join(marks::MSG_NUMERALS_SEPARATOR))
                .with_enter(legends::What::EDIT),
        ]
    }

    /// A choice whose first entry takes the value from above, shown with what it takes.
    fn inherited_choice_field(&mut self, id: usize, view: &InheritedChoiceView) -> Vec<Field> {
        let InheritedChoiceView {
            setting,
            label,
            choices,
            inherited_choice,
            inherited_shown,
            inherited_what,
        } = view;
        let value = self.musician_own(setting);
        let (current, shown) = if self.written(setting).is_none() {
            (
                inherited_choice.to_string(),
                named(inherited_shown, &[(fill::VALUE, value.as_str().into())]),
            )
        } else {
            (value.clone(), value)
        };
        let mut offered = vec![inherited_choice.to_string()];
        offered.extend(choices.iter().map(plain_text));
        vec![Field::choice(ChoiceField {
            id,
            label,
            choices: offered,
            current: &current,
            shown: Some(shown),
        })
        .with_clear(inherited_what)]
    }

    /// A section's heading, marked where a setting inside it is written, and its settings' fields.
    fn section_fields(
        &mut self,
        id: usize,
        heading: &str,
        settings: &'static [SettingView],
    ) -> Vec<Field> {
        let is_set = settings
            .iter()
            .any(|inside| setting_name(inside).is_some_and(|name| self.written(name).is_some()));
        let mut fields = vec![Field::heading(id, heading, is_set)];
        for inside in settings.iter() {
            fields.extend(self.fields_of(inside));
        }
        fields
    }
}

/// The major scale's half steps, which a song with no scale places degrees by.
const MAJOR_SHAPE: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
pub const ROMAN_NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];

/// A chord's Roman numeral in a scale: upper case major, lower case minor, a mark for diminished or augmented, a sharp or a
/// flat in front, the quality the triad the scale builds on the degree has, or the first degree's where it has an accidental.
fn roman_numeral(shape: &[i64], degree: i64, accidental: Option<&str>) -> String {
    let length = shape.len() as i64;
    let place = if accidental.is_some_and(|accidental| !accidental.is_empty()) {
        0
    } else {
        (degree - 1).rem_euclid(length)
    };
    let root = shape[place as usize];
    let third =
        (shape[((place + THIRD_STEPS) % length) as usize] - root).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let fifth =
        (shape[((place + FIFTH_STEPS) % length) as usize] - root).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let quality = match (third, fifth) {
        (MINOR_THIRD, PERFECT_FIFTH) => file_format::Quality::MINOR,
        (MINOR_THIRD, DIMINISHED_FIFTH) => file_format::Quality::DIMINISHED,
        (MAJOR_THIRD, AUGMENTED_FIFTH) => file_format::Quality::AUGMENTED,
        _ => file_format::Quality::MAJOR,
    };
    let mut numeral =
        ROMAN_NUMERALS[(degree - 1).rem_euclid(ROMAN_NUMERALS.len() as i64) as usize].to_string();
    if quality == file_format::Quality::MINOR || quality == file_format::Quality::DIMINISHED {
        numeral = numeral.to_lowercase();
    }
    let sign = accidental
        .map_or(String::new(), |accidental| {
            named_in(marks::MSG_ACCIDENTAL_MARKS, accidental)
        })
        .replace(accidental.unwrap_or("\u{0}"), "");
    let sign = if accidental.is_some_and(|accidental| {
        marks::MSG_ACCIDENTAL_MARKS
            .iter()
            .any(|(found, _)| *found == accidental)
    }) {
        sign
    } else {
        String::new()
    };
    format!(
        "{sign}{numeral}{}",
        named_in(marks::MSG_QUALITY_MARKS, quality)
    )
}

/// The setting a view shows, where it shows one.
fn setting_name(view: &SettingView) -> Option<&'static str> {
    match view {
        SettingView::Choice(ChoiceView { setting, .. })
        | SettingView::Number(NumberView { setting, .. })
        | SettingView::Toggle(ToggleView { setting, .. })
        | SettingView::Octave { setting, .. }
        | SettingView::Track { setting, .. }
        | SettingView::Offsets { setting, .. }
        | SettingView::InheritedChoice(InheritedChoiceView { setting, .. })
        | SettingView::Gauge(GaugeView { setting, .. })
        | SettingView::Time { setting, .. }
        | SettingView::Steps { setting, .. } => Some(setting),
        _ => None,
    }
}

/// A cell of a generator's table, which no view shows: its field's id and the setting it writes.
struct Cell {
    id: usize,
    setting: String,
}

impl PluginEditor {
    /// A cell of a table, which no view shows, with handlers writing the setting it names; any other field as it is.
    fn cell_handled(&self, field: Field) -> Field {
        if field.handlers.change.is_some() {
            return field;
        }
        let Some(setting) = field.writes.clone() else {
            return field;
        };
        let editor = self.clone();
        let asker = self.clone();
        let label = field.label.clone();
        let asked = setting.clone();
        let cell = Cell {
            id: field.id,
            setting,
        };
        with_edit_handlers(
            field,
            Rc::new(move |app: &mut App, edit: &Edit| editor.edit_cell(app, &cell, edit.clone())),
        )
        .asks(move |app| asker.cell_asked(app, &label, &asked))
    }

    /// Write one of the generator's settings, or take it out of the file with None.
    fn write(&self, app: &mut App, setting: &str, value: Option<Data>) {
        let (section, name) = (self.section(), self.name.clone());
        app.document.change_set(|setlist| {
            if let Some(settings) = setlist.get_generator_mut(section, &name) {
                settings.set_written(setting, value);
            }
        });
    }

    /// Where the generator lives: the set's section of its kind, by its name.
    fn home(&self) -> GeneratorHome {
        GeneratorHome::Named {
            section: self.section(),
            name: self.name.clone(),
        }
    }

    fn section(&self) -> &'static str {
        PLUGINS
            .iter()
            .find(|plugin| plugin.name == self.kind)
            .map_or("", |plugin| plugin.section)
    }
}

impl Identity for PluginEditor {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = self.section();
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, self.section(), &self.name)
    }

    fn name(&self) -> &'static str {
        "PluginEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::GENERATORS.to_string(),
            named(
                labels::MSG_ITEM_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (
                    fill::WHAT,
                    caption_word(self.kind).to_uppercase().as_str().into(),
                ),
                (fill::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::GENERATORS)
    }
}

impl Form for PluginEditor {
    /// ENTER on the Name field and F2 ask for a new name for the generator, refusing an empty one or one already taken.
    fn rename(&self, app: &mut App) -> Option<()> {
        let label = listed_kinds()
            .into_iter()
            .find(|(kind, ..)| *kind == self.kind)
            .map_or("", |(_, _, label)| label);
        let prompt = named(
            messages::MSG_RENAME_GENERATOR_PROMPT,
            &[(fill::LABEL, label.into())],
        );
        ask_rename(app, self.section(), &self.name, &prompt);
        Some(())
    }

    fn edited_kind(&self) -> String {
        self.kind.to_string()
    }

    fn slot_keys(
        &self,
    ) -> Option<(
        &'static crate::keybindings::Binding,
        &'static crate::keybindings::Binding,
    )> {
        Some((&Keys::SLOT_LESS, &Keys::SLOT_MORE))
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let nodes = self
            .made(app)
            .0
            .into_iter()
            .map(|field| Node::Field(Box::new(field)))
            .collect();
        map_fields(nodes, &|field| self.cell_handled(field))
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }
}

/// Open the editor a view's ENTER opens on a generator of a kind wherever it lives, saying whether it had one: its
/// offsets, a row of its steps or its guitar bar, and a named generator's progression. A generator with no offsets yet
/// is given a row of them first.
pub fn open_row_editor(
    app: &mut App,
    view: &SettingView,
    kind: &'static str,
    home: GeneratorHome,
) -> bool {
    use crate::pages::generators::{
        chords_editor::ChordsEditor, guitar_bar_editor::GuitarBarEditor,
        offsets_editor::OffsetsEditor, step_row_editor::StepRowEditor,
    };
    use crate::pages::one_row_editor::OneRowEditor;
    let page: Box<dyn crate::ui::page::Page> = match *view {
        SettingView::Offsets { setting, .. } => {
            give_offsets(app, &home, setting);
            Box::new(OneRowEditor::new(OffsetsEditor { home }))
        }
        SettingView::Steps {
            setting,
            row_name,
            note,
            ..
        } => Box::new(OneRowEditor::new(StepRowEditor {
            kind,
            home,
            setting,
            row_name,
            note,
        })),
        SettingView::GuitarBar { .. } => Box::new(OneRowEditor::new(GuitarBarEditor { home })),
        // A progression is a named generator's alone: no track or clip builds one in.
        SettingView::Progression { .. } => {
            let GeneratorHome::Named { section, name } = home else {
                return false;
            };
            Box::new(OneRowEditor::new(ChordsEditor {
                section,
                name,
                edited_row: 0,
            }))
        }
        _ => return false,
    };
    app.show_page(page);
    true
}

/// Give a generator a row of offsets, each moving nothing, where it has none.
fn give_offsets(app: &mut App, home: &GeneratorHome, setting: &str) {
    let written = home.setting(app, setting);
    if written.is_some_and(|value| !value.is_null()) {
        return;
    }
    let row = Data::List(vec![Data::Whole(0); NEW_OFFSET_STEPS]);
    home.set_setting(app, setting, Some(row));
}

impl PluginEditor {
    /// A setting of the generator as written.
    fn cell_written(&self, app: &App, setting: &str) -> Option<Data> {
        let setlist = app.document.get_setlist();
        let settings = setlist.get_generator(self.section(), &self.name)?;
        settings.get_written(setting).cloned()
    }

    /// What ENTER on a cell of the table asks for, titled by its label: a picker of its scales or roots, or none, or a
    /// prompt for its number within its setting's bounds.
    fn cell_asked(&self, app: &App, label: &str, setting: &str) -> Edit {
        let written = self.cell_written(app, setting);
        if Self::chooses_a_name(setting) {
            let current = written.as_ref().and_then(Data::as_str).unwrap_or("");
            return name_asked(app, label, setting, current);
        }
        let number = written.as_ref().and_then(Data::as_i64).unwrap_or(0);
        let (lowest, highest) = setting_limits(self.kind, setting);
        let words = [
            (fill::ROW, label.into()),
            (fill::LOW, lowest.into()),
            (fill::HIGH, highest.into()),
        ];
        Edit::AskNumber {
            title: named(messages::MSG_NUMBER_PROMPT, &words),
            value: number,
            lowest: Some(lowest),
            highest: Some(highest),
        }
    }

    /// Whether a cell of the table chooses a scale or a root, rather than holding a number.
    fn chooses_a_name(setting: &str) -> bool {
        setting.ends_with("_scale") || setting.ends_with("_root")
    }

    /// An edit of a cell of the table: a scale or a root chosen or stepped, or a number typed or stepped within its
    /// setting's bounds, nothing written for none or 0.
    fn edit_cell(&self, app: &mut App, cell: &Cell, edit: Edit) {
        let setting = cell.setting.as_str();
        let written = self.cell_written(app, setting);
        let name = written.as_ref().and_then(Data::as_str).map(str::to_string);
        let number = written.as_ref().and_then(Data::as_i64).unwrap_or(0);
        let (lowest, highest) = setting_limits(self.kind, setting);
        let as_number = |number: i64| (number != 0).then_some(Data::whole(number));
        match edit {
            Edit::Clear => self.write(app, setting, None),
            Edit::Choice(chosen) => {
                self.write(
                    app,
                    setting,
                    (!chosen.is_empty()).then_some(Data::Text(chosen)),
                );
            }
            Edit::Number(number) => self.write(app, setting, as_number(number)),
            Edit::Adjust(offset) if Self::chooses_a_name(setting) => {
                let mut choices = vec![None];
                choices.extend(drift_choices(app, setting).into_iter().map(Some));
                let place = choices
                    .iter()
                    .position(|choice| *choice == name)
                    .unwrap_or(0) as i64;
                let chosen =
                    choices[(place + offset).clamp(0, choices.len() as i64 - 1) as usize].clone();
                self.write(app, setting, chosen.map(Data::Text));
            }
            Edit::Adjust(offset) => {
                self.write(
                    app,
                    setting,
                    as_number((number + offset).clamp(lowest, highest)),
                );
            }
            edit => {
                let field = self
                    .made(app)
                    .0
                    .iter()
                    .find_map(|field| field.find(cell.id).cloned());
                if let Some(value) = field.and_then(|field| field.written(&edit)) {
                    self.write(app, setting, value);
                }
            }
        }
    }

    /// The page's fields, each with the view it shows by its id.
    fn made(&self, app: &App) -> (Vec<Field>, Vec<(usize, &'static SettingView)>) {
        let Some(settings) = app
            .document
            .get_setlist()
            .get_generator(self.section(), &self.name)
        else {
            return (Vec::new(), Vec::new());
        };
        let data = settings.written_data();
        let Some(mut made) = Made::of(app, self.kind, data, &self.home()) else {
            return (Vec::new(), Vec::new());
        };
        let view = made.view;
        let mut fields = vec![Field::name(NAME, &self.name), made.enabled_field()];
        let mode = view.mode.map(|mode| made.chosen(mode));
        if let Some(mode_view) = view.mode {
            fields.extend(made.fields_of(mode_view));
        }
        for column in view.columns {
            if !column.modes.is_empty()
                && !column
                    .modes
                    .iter()
                    .any(|each| Some(plain_text(each)) == mode)
            {
                continue;
            }
            for setting in column.settings {
                fields.extend(made.fields_of(setting));
            }
        }
        (fields, made.views)
    }
}

/// The picker of the scale or root a cell of the table takes, or none, titled by the cell's label and opening on the
/// current one.
fn name_asked(app: &App, label: &str, setting: &str, current: &str) -> Edit {
    let choices = drift_choices(app, setting);
    let mut options = vec![marks::MSG_NONE_SHOWN.to_string()];
    options.extend(choices.iter().cloned());
    let mut answers = vec![String::new()];
    answers.extend(choices);
    Edit::choice_on(label, options, answers, current)
}
