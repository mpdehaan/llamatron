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
    DrawSetting, DRAW_NAMES, GENERATOR_ENABLED, PLACED_SHAPES, RAMP_PARTS, RAMP_WAYS,
    VELOCITY_RAMP_SETTINGS,
};
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::{labels, legends, marks, messages, named, shown};

use crate::document::settings::{named_in, sorted_names};
use crate::document::Document;
use crate::fields::field::{Field, NumberField};
use crate::fields::pickers::AS_WRITTEN;
use crate::fields::settings_target::{GeneratorHolder, SceneRef, SettingsTarget};
use crate::fields::tab_box::{columns_of_sections, Tab, TabColumn};
use crate::page_core::app::App;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_list_page::GeneratorListPage;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::generators::generators_page::label_of;
use crate::pages::list_page::ListPage;
use crate::widgets::controls::from_above::{Above, FromAbove};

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

/// A Velocity tab being built: the set it reads, the scene or clip it shows, and the scene a clip takes its ramps from,
/// where it shows a clip.
pub struct VelocityTab<'a, T> {
    pub document: &'a Document,
    pub target: &'a T,
    pub above: Option<SceneRef>,
}

impl<T: SettingsTarget> VelocityTab<'_, T> {
    /// A setting of the scene or clip itself.
    fn own(&self, setting: &str) -> Option<i64> {
        let stored = self.target.stored_value(self.document, setting)?;
        stored.as_i64()
    }

    /// A setting of the scene a clip takes it from.
    fn inherited(&self, setting: &str) -> Option<i64> {
        let stored = self.above?.stored_value(self.document, setting)?;
        stored.as_i64()
    }

    /// The tab: the level across the top, then a column for each ramp.
    pub fn build(&self) -> Tab {
        let mut fields = Vec::new();
        for way in RAMP_WAYS {
            fields.extend(self.ramp_fields(way));
        }
        let mut tab = Tab::new(labels::MSG_VELOCITY_TAB, columns_of_sections(fields));
        tab.top = vec![self.level_field()];
        tab
    }

    /// How loud the scene or clip plays.
    fn level_field(&self) -> Field {
        let setting = file_format::TrackSetting::VELOCITY;
        let level = self.own(setting);
        Field::number(NumberField {
            label: labels::MSG_VELOCITY_PERCENT_LABEL,
            number: level,
            lowest: Some(MIN_VELOCITY_PERCENT),
            highest: Some(MAX_VELOCITY_PERCENT),
            start: AS_WRITTEN,
            shown: Some(shown::percent(level.unwrap_or(AS_WRITTEN))),
            ..NumberField::default()
        })
        .with_clear(&shown::percent(AS_WRITTEN))
        .store_in_setting(self.target, setting)
    }

    /// A ramp's section: its heading, marked where the ramp is set, its start and end, and how long it takes.
    fn ramp_fields(&self, way: &str) -> Vec<Field> {
        let is_set = RAMP_PARTS
            .iter()
            .any(|part| self.own(velocity_ramp_setting(way, part)).is_some());
        let heading = named_in(labels::MSG_RAMP_HEADINGS, way);
        vec![
            Field::heading(&heading, is_set),
            self.ramp_end_field(way, file_format::RampPart::START),
            self.ramp_end_field(way, file_format::RampPart::END),
            self.ramp_over_field(way),
        ]
    }

    /// A ramp's start or end: a percent of its own, the scene's where a clip takes it from there, or as written.
    fn ramp_end_field(&self, way: &str, part: &str) -> Field {
        let setting = velocity_ramp_setting(way, part);
        let own = self.own(setting);
        let taken = self.inherited(setting);
        let shown = match (own, taken) {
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
            number: own,
            lowest: Some(MIN_VELOCITY_PERCENT),
            highest: Some(MAX_VELOCITY_PERCENT),
            start: taken.unwrap_or(AS_WRITTEN),
            shown: Some(shown),
            ..NumberField::default()
        })
        .with_clear(&cleared)
        .with_label_override(&named_in(labels::MSG_RAMP_PART_LABELS, part))
        .store_in_setting(self.target, setting)
    }

    /// How many bars a ramp takes: its own, the scene's where a clip takes it from there, or none.
    fn ramp_over_field(&self, way: &str) -> Field {
        let part = file_format::RampPart::OVER;
        let setting = velocity_ramp_setting(way, part);
        let own = self.own(setting);
        let taken = self.inherited(setting);
        let shown = match (own, taken) {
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
            label: labeled(labels::MSG_VELOCITY_RAMP_LABELS, way, part),
            number: own,
            lowest: Some(MIN_RAMP_BARS),
            highest: Some(MAX_RAMP_BARS),
            start: taken.unwrap_or(MIN_RAMP_BARS),
            shown: Some(shown),
            ..NumberField::default()
        })
        .with_clear(cleared)
        .with_label_override(&named_in(labels::MSG_RAMP_PART_LABELS, part))
        .store_in_setting(self.target, setting)
    }
}

/// The Shapes tab: a column for each shape a scene or a clip, whose data is given, places on its notes.
pub fn shapes_tab<T: SettingsTarget>(app: &App, data: &Data, target: &T) -> Tab {
    let mut made = GeneratorFieldBuilder::over(app, data);
    let mut fields = Vec::new();
    for shape in PLACED_SHAPES {
        fields.extend(made.shape_fields(shape, target));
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
                        .stored_value(DrawSetting::SLOTS)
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
    let setlist = app.document.setlist();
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
    let field = Field::opener(labels::MSG_GENERATORS_FIELD_LABEL, &shown)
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
        .find(|entry| setlist.item(entry.section, name).is_some())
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
pub fn built_in_tab(app: &App, generator_ref: &GeneratorRef, kind: &'static str) -> Option<Tab> {
    let data = generator_ref.data(app);
    let mut made = GeneratorFieldBuilder::of(app, kind, &data, generator_ref)?;
    Some(made.tab(&tab_label_of(kind)))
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
    let name = app.document.current_song_name().to_string();
    app.document.change_set(|setlist| {
        if let Some(song) = setlist.song_mut(&name) {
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
        .setlist()
        .items(file_format::Section::SCALES)
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    sorted_names(&names)
}
