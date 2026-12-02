// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs a scene's page and a clip's page share: how loud it plays and its ramps, its shapes, the draws it resets and its other generators.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_model::schema::tables::limits::{
    MAX_RAMP_BARS, MAX_VELOCITY_PERCENT, MIN_RAMP_BARS, MIN_VELOCITY_PERCENT,
};
use llamatron_names::file_format::{
    DrawSetting, DRAW_NAMES, GENERATOR_ENABLED, PLACED_SHAPES, RAMP_WAYS, VELOCITY_RAMP_SETTINGS,
};
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::{labels, legends, marks, messages, named, shown};

use crate::document::settings::{named_in, sorted_names};
use crate::fields::field::{Field, NumberField};
use crate::fields::owner::GeneratorHolder;
use crate::fields::pickers::AS_WRITTEN;
use crate::fields::tab_box::{columns_of_sections, Tab, TabColumn};
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::generator_list_page::GeneratorListPage;
use crate::pages::generators::generators_page::label_of;
use crate::pages::list_page::ListPage;
use crate::widgets::controls::from_above::{Above, FromAbove};

/// The place of a ramp's length, Over, among its start, end and length.
const OVER_PLACE: usize = 2;

/// The bars a ramp takes as its field shows them.
pub fn bars_text(bars: i64) -> String {
    if bars == MIN_RAMP_BARS {
        marks::MSG_RAMP_ONE_BAR_SHOWN.to_string()
    } else {
        named(marks::MSG_RAMP_BARS_SHOWN, &[(fill::BARS, bars.into())])
    }
}

/// What a table keyed by a ramp's way and part holds for one, such as velocity_in_start.
pub fn labeled(
    table: &'static [(&'static [&'static str], &'static str)],
    way: &str,
    part: &str,
) -> &'static str {
    table
        .iter()
        .find(|(key, _)| key[0] == way && key[1] == part)
        .map_or("", |(_, label)| label)
}

fn velocity_ramp_setting(way: &str, part: &str) -> &'static str {
    labeled(VELOCITY_RAMP_SETTINGS, way, part)
}

/// The Velocity tab: the level across the top, then a column for each ramp; own reads the page's own setting and above the
/// scene's, for a clip that takes it from there.
pub fn velocity_tab(own: &dyn Fn(&str) -> Option<i64>, above: &dyn Fn(&str) -> Option<i64>) -> Tab {
    let level = own(file_format::TrackSetting::VELOCITY);
    let level_field = Field::number(NumberField {
        label: labels::MSG_VELOCITY_PERCENT_LABEL,
        number: level,
        lowest: Some(MIN_VELOCITY_PERCENT),
        highest: Some(MAX_VELOCITY_PERCENT),
        start: AS_WRITTEN,
        shown: Some(shown::percent(level.unwrap_or(AS_WRITTEN))),
        ..NumberField::default()
    })
    .with_clear(&shown::percent(AS_WRITTEN))
    .for_setting(file_format::TrackSetting::VELOCITY);
    let mut fields = Vec::new();
    let read = RampReading { own, above };
    for way in RAMP_WAYS {
        let names: Vec<&str> = [
            file_format::RampPart::START,
            file_format::RampPart::END,
            file_format::RampPart::OVER,
        ]
        .iter()
        .map(|part| velocity_ramp_setting(way, part))
        .collect();
        let is_set = names.iter().any(|name| own(name).is_some());
        let heading = named_in(labels::MSG_RAMP_HEADINGS, way);
        fields.push(Field::heading(&heading, is_set));
        for (part, name) in [file_format::RampPart::START, file_format::RampPart::END]
            .iter()
            .zip(&names)
        {
            fields.push(ramp_end_field((way, part), name, &read));
        }
        fields.push(ramp_over_field(way, names[OVER_PLACE], &read));
    }
    let mut tab = Tab::new(labels::MSG_VELOCITY_TAB, columns_of_sections(fields));
    tab.top = vec![level_field];
    tab
}

/// How a ramp's settings are read: the page's own value of a setting, and the one it takes from above where it has
/// none.
struct RampReading<'a> {
    own: &'a dyn Fn(&str) -> Option<i64>,
    above: &'a dyn Fn(&str) -> Option<i64>,
}

/// A velocity ramp's start or end: a percent of its own, the scene's where a clip takes it from there, or as written.
fn ramp_end_field((way, part): (&str, &str), name: &str, read: &RampReading<'_>) -> Field {
    let RampReading { own, above } = *read;
    let taken = above(name);
    let shown = match (own(name), taken) {
        (Some(value), _) => shown::percent(value),
        (None, Some(value)) => FromAbove {
            value: &shown::percent(value),
            above: Above::Scene,
        }
        .shown(),
        (None, None) => shown::percent(AS_WRITTEN),
    };
    let cleared = if taken.is_some() {
        legends::MSG_FROM_SCENE_WHAT.to_string()
    } else {
        shown::percent(AS_WRITTEN)
    };
    Field::number(NumberField {
        label: labeled(labels::MSG_VELOCITY_RAMP_LABELS, way, part),
        number: own(name),
        lowest: Some(MIN_VELOCITY_PERCENT),
        highest: Some(MAX_VELOCITY_PERCENT),
        start: taken.unwrap_or(AS_WRITTEN),
        shown: Some(shown),
        ..NumberField::default()
    })
    .with_clear(&cleared)
    .with_label_override(&named_in(labels::MSG_RAMP_PART_LABELS, part))
    .for_setting(name)
}

/// How many bars a velocity ramp takes: its own, the scene's where a clip takes it from there, or none.
fn ramp_over_field(way: &str, over: &str, read: &RampReading<'_>) -> Field {
    let RampReading { own, above } = *read;
    let taken = above(over);
    let shown = match (own(over), taken) {
        (Some(bars), _) => bars_text(bars),
        (None, Some(bars)) => FromAbove {
            value: &bars_text(bars),
            above: Above::Scene,
        }
        .shown(),
        (None, None) => marks::MSG_NONE_SHOWN.to_string(),
    };
    let cleared = if taken.is_some() {
        legends::MSG_FROM_SCENE_WHAT
    } else {
        marks::MSG_NONE_SHOWN
    };
    Field::number(NumberField {
        label: labeled(
            labels::MSG_VELOCITY_RAMP_LABELS,
            way,
            file_format::RampPart::OVER,
        ),
        number: own(over),
        lowest: Some(MIN_RAMP_BARS),
        highest: Some(MAX_RAMP_BARS),
        start: taken.unwrap_or(MIN_RAMP_BARS),
        shown: Some(shown),
        ..NumberField::default()
    })
    .with_clear(cleared)
    .with_label_override(&named_in(
        labels::MSG_RAMP_PART_LABELS,
        file_format::RampPart::OVER,
    ))
    .for_setting(over)
}

/// The Shapes tab: a column for each shape a scene or a clip places on its notes.
pub fn shapes_tab(app: &App, data: &Data) -> Tab {
    let mut made = GeneratorFieldBuilder::over(app, data);
    let mut fields = Vec::new();
    for shape in PLACED_SHAPES {
        fields.extend(made.shape_section(shape));
    }
    Tab::new(labels::MSG_SHAPES_TAB, columns_of_sections(fields))
}

/// The draws of a song that hold a value in a slot, in order.
pub fn draws_with_values(song: &Song) -> Vec<&'static str> {
    DRAW_NAMES
        .iter()
        .copied()
        .filter(|name| {
            song.draws().iter().any(|(found, draw)| {
                found == name
                    && draw
                        .get_written(DrawSetting::SLOTS)
                        .and_then(Data::as_list)
                        .is_some_and(|slots| slots.iter().any(|slot| !slot.is_null()))
            })
        })
        .collect()
}

/// The Reset Draws tab: a toggle for each draw that holds a value, on where the scene or clip resets it as it starts,
/// pressing it switching that draw's reset.
pub fn reset_draws_tab(song: &Song, holder: &GeneratorHolder) -> Tab {
    let setting = holder.reset_setting();
    let reset = setting.and_then(|setting| holder.written(song, setting).cloned());
    let resets: Vec<&str> = reset
        .as_ref()
        .and_then(Data::as_list)
        .map_or(Vec::new(), |names| {
            names.iter().filter_map(Data::as_str).collect()
        });
    let names = draws_with_values(song);
    let mut toggles = Vec::new();
    for name in &names {
        let on = resets.contains(name);
        let toggle = ResetToggle {
            holder: holder.clone(),
            setting,
            reset: reset.clone(),
            draw: name,
            on,
        };
        let label = named(labels::MSG_RESET_LABEL, &[(fill::NAME, (*name).into())]);
        toggles.push(Field::toggle(&label, on).on_press(move |app| toggle.press(app)));
    }
    let mut tab = Tab::new(
        labels::MSG_RESET_DRAWS_TAB,
        vec![TabColumn::new(None, toggles)],
    );
    if names.is_empty() {
        tab.remarks = vec![labels::MSG_NO_DRAWS_CONFIGURED.to_string()];
    }
    tab
}

/// One draw's toggle on the Reset Draws tab: what holds the resets, the setting they are written in, the draws reset
/// now, the draw, and whether it is reset.
struct ResetToggle {
    holder: GeneratorHolder,
    setting: Option<&'static str>,
    reset: Option<Data>,
    draw: &'static str,
    on: bool,
}

impl ResetToggle {
    /// The draw's reset switched.
    fn press(&self, app: &mut App) {
        if let Some(setting) = self.setting {
            let value = resets_after(self.reset.as_ref(), self.draw, !self.on);
            self.holder.write(app, setting, value);
        }
    }
}

/// The tab of other generators: one field listing each, its kind before its name, ENTER opening the list of them.
pub fn generators_tab(app: &App, holder: &GeneratorHolder, opener_crumbs: Vec<String>) -> Tab {
    let setlist = app.document.get_setlist();
    let chains = holder.written(app.document.song(), holder.chains_setting());
    let listed: Vec<String> = chain_names(chains)
        .iter()
        .map(|name| listed_generator(setlist, name))
        .collect();
    let shown = if listed.is_empty() {
        marks::MSG_NONE_SHOWN.to_string()
    } else {
        listed.join(messages::MSG_LIST_JOIN)
    };
    let opened = holder.clone();
    let cleared = holder.clone();
    let field = Field::custom(labels::MSG_GENERATORS_FIELD_LABEL, &shown)
        .with_enter(legends::What::EDIT)
        .with_clear(marks::MSG_NONE_SHOWN)
        .on_open(move |app| open_generators(app, &opened, &opener_crumbs))
        .on_clear(move |app| cleared.write(app, cleared.chains_setting(), None));
    Tab::new(
        labels::MSG_USER_TAB,
        vec![TabColumn::new(None, vec![field])],
    )
}

/// The list of what a holder's generators are, opened from its page.
fn open_generators(app: &mut App, holder: &GeneratorHolder, opener_crumbs: &[String]) {
    let page = GeneratorListPage {
        holder: holder.clone(),
        opener_crumbs: opener_crumbs.to_vec(),
    };
    app.show_page(Box::new(ListPage::new(page)));
}

/// A generator of a list as a page shows it, its kind before its name, as Chain (fills).
pub fn listed_generator(setlist: &Setlist, name: &str) -> String {
    let kind = GENERATOR_REGISTRY
        .iter()
        .find(|entry| setlist.get_item(entry.section, name).is_some())
        .map_or(labels::MSG_CHAIN_LABEL, |entry| label_of(entry.name));
    named(
        labels::MSG_LISTED_GENERATOR,
        &[(fill::KIND, kind.into()), (fill::NAME, name.into())],
    )
}

/// The names a list of generators holds, as written.
pub fn chain_names(chains: Option<&Data>) -> Vec<String> {
    chains.and_then(Data::as_list).map_or(Vec::new(), |names| {
        names
            .iter()
            .filter_map(|name| name.as_str().map(str::to_string))
            .collect()
    })
}

/// Whether a built-in generator's data says it is switched on, which it is not until enabled.
pub fn built_in_on(data: Option<&Data>) -> bool {
    data.and_then(|settings| settings.get(GENERATOR_ENABLED))
        .is_some_and(|value| value.is_true())
}

/// A tab of a generator built into a track or a clip, made from its kind's view, its fields
/// answering their own events through where the generator lives; None for a kind no view describes.
pub fn built_in_tab(app: &App, home: &GeneratorHome, kind: &'static str) -> Option<Tab> {
    let data = home.data(app);
    let mut made = GeneratorFieldBuilder::of(app, kind, &data, home)?;
    Some(made.tab(&tab_label_of(kind)))
}

/// A track's or a clip's built-in generators with one setting of one kind written, or taken out with None; None where none
/// is left.
pub fn with_built_in(
    built_ins: Option<&Data>,
    kind: &str,
    setting: &str,
    value: Option<Data>,
) -> Option<Data> {
    let mut kinds: Vec<(Data, Data)> = built_ins
        .and_then(Data::as_map)
        .map(<[(Data, Data)]>::to_vec)
        .unwrap_or_default();
    let mut settings: Vec<(Data, Data)> = kinds
        .iter()
        .find(|(found, _)| found.as_str() == Some(kind))
        .and_then(|(_, settings)| settings.as_map().map(<[(Data, Data)]>::to_vec))
        .unwrap_or_default();
    settings.retain(|(found, _)| found.as_str() != Some(setting));
    if let Some(value) = value {
        settings.push((Data::text(setting), value));
    }
    match kinds
        .iter_mut()
        .find(|(found, _)| found.as_str() == Some(kind))
    {
        Some((_, held)) => *held = Data::Map(settings.clone()),
        None => kinds.push((Data::text(kind), Data::Map(settings.clone()))),
    }
    kinds.retain(|(_, held)| held.as_map().is_some_and(|pairs| !pairs.is_empty()));
    (!kinds.is_empty()).then_some(Data::Map(kinds))
}

/// A built-in generator's tab's label.
pub fn tab_label_of(kind: &str) -> String {
    use llamatron_strings::generator_texts::{arp, chords, guitarify, phrasing, timing};
    match kind {
        generator_names::CHORDS => chords::MSG_TAB_LABEL,
        generator_names::ARP => arp::MSG_TAB_LABEL,
        generator_names::GUITARIFY => guitarify::MSG_TAB_LABEL,
        generator_names::TIMING => timing::MSG_TAB_LABEL,
        _ => phrasing::MSG_TAB_LABEL,
    }
    .to_string()
}

/// The kinds built into a track or a clip, in the order their tabs stand.
pub fn built_in_kinds() -> Vec<&'static str> {
    let mut kinds: Vec<(i64, &'static str)> = GENERATOR_REGISTRY
        .iter()
        .filter_map(|entry| entry.built_in_place.map(|place| (place, entry.name)))
        .collect();
    kinds.sort();
    kinds.into_iter().map(|(_, name)| name).collect()
}

/// Change the current song, as one edit of the set.
pub fn write_in_song(app: &mut App, change: impl FnOnce(&mut Song)) {
    let name = app.document.get_current_song_name().to_string();
    app.document.change_set(|setlist| {
        if let Some(song) = setlist.get_song_mut(&name) {
            change(song);
        }
    });
}

/// The draws a scene or a clip resets with one switched on or off, in the draws' order, or None where it resets none.
pub fn resets_after(reset: Option<&Data>, draw: &str, on: bool) -> Option<Data> {
    let mut names: Vec<String> = reset.and_then(Data::as_list).map_or(Vec::new(), |names| {
        names
            .iter()
            .filter_map(Data::as_str)
            .map(str::to_string)
            .collect()
    });
    names.retain(|name| name != draw);
    if on {
        names.push(draw.to_string());
    }
    let ordered: Vec<Data> = DRAW_NAMES
        .iter()
        .filter(|name| names.iter().any(|each| each == *name))
        .map(|name| Data::text(name))
        .collect();
    (!ordered.is_empty()).then_some(Data::List(ordered))
}

/// The set's scales by name, sorted.
pub fn scale_names(app: &App) -> Vec<String> {
    let names: Vec<String> = app
        .document
        .get_setlist()
        .items(file_format::Section::SCALES)
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    sorted_names(&names)
}
