// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The columns of a kit: its voices' names, and the settings of the voice that is chosen.

use llamatron_backend::parts::{
    Column, Condition, Control, Layout, LayoutItem, OneOfList, Setting,
};
use llamatron_model::file::data::Data;
use llamatron_names::midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_names::{fill, spec};
use llamatron_strings::{messages, named, shown};

use super::controls::{bounded_text, ControlContext};
use super::values::part_list;
use super::wiring::{ItemEntry, Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::{Chosen, Field, NumberField};
use crate::fields::gauges::{bounded_gauge, BoundedNumber};
use crate::fields::tab_box::TabColumn;
use crate::music::keyswitches::note_text;
use crate::page_core::app::App;
use crate::playback::instrument_sound::{condition_holds, PartList, Sound};
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// A kit voice's gauges are narrow, so that its settings fit beside the list of voices at 80 columns.
const KIT_GAUGE_CELLS: usize = 8;

/// The voice of a kit whose settings are shown, by its number from 1.
struct ChosenVoice<'a> {
    app: &'a App,
    sound: &'a Sound,
    layout: OneOfList,
    list: PartList,
    number: usize,
}

/// The layout of a sound's oscillators if it shows one item of a list at a time.
fn one_of_list(sound: &Sound) -> Option<OneOfList> {
    let described = crate::tables::sounds::described(&sound.part_type(spec::OSCILLATORS))?;
    match described.layout {
        Layout::OneOfList(list) => Some(list),
        Layout::InOrder | Layout::Items(_) | Layout::Columns(_) | Layout::List(_) => None,
    }
}

pub(super) fn is_kit(sound: &Sound) -> bool {
    one_of_list(sound).is_some()
}

/// What a kit's voice is called, by its number from 1.
pub(super) fn voice_name(sound: &Sound, number: usize) -> String {
    let Some(layout) = one_of_list(sound) else {
        return String::new();
    };
    let list = part_list(sound, spec::OSCILLATORS);
    let given = list.and_then(|list| sound.list_item_name(&list, number, layout.name_key));
    let starting = layout.names.get(number - 1).copied();
    given.unwrap_or_else(|| starting.unwrap_or_default().to_string())
}

impl ChosenVoice<'_> {
    fn name(&self, number: usize) -> String {
        voice_name(self.sound, number)
    }

    fn setting_named(&self, key: &str) -> Option<&'static Setting> {
        let items = self.layout.columns.iter().flat_map(|column| column.items);
        let settings = items.filter_map(setting_of);
        settings.into_iter().find(|setting| setting.key == key)
    }

    fn value(&self, setting: &Setting) -> Data {
        self.sound.list_item(&self.list, self.number, setting)
    }

    fn holds(&self, condition: &Condition) -> bool {
        condition_holds(condition, &|key| {
            let setting = self.setting_named(key);
            setting.map_or(Data::Null, |setting| self.value(setting))
        })
    }

    fn names_column(&self, wiring: &mut Wiring) -> TabColumn {
        let mut names = Vec::new();
        for number in 1..=self.layout.names.len() {
            names.push(self.name_field(number, wiring));
        }
        TabColumn::new(Some(self.layout.heading), names)
    }

    fn name_field(&self, number: usize, wiring: &mut Wiring) -> Field {
        let name = self.name(number);
        let words = [(fill::NAME, name.as_str().into())];
        let title = named(messages::MSG_RENAME_VOICE_PROMPT, &words);
        let chosen = if number == self.number {
            Chosen::Yes
        } else {
            Chosen::No
        };
        let starting = self.layout.names.get(number - 1).copied();
        let field = Field::list_item(&name, &title, chosen)
            .with_clear(starting.unwrap_or_default())
            .on_focus(move |app| app.session.kit_voice = number - 1);
        let write = Write::ListItem(spec::OSCILLATORS, number, self.layout.name_key);
        wiring.connected(write, field)
    }

    fn settings_column(&self, column: &Column, wiring: &mut Wiring) -> TabColumn {
        let mut fields = Vec::new();
        for item in column.items {
            if let LayoutItem::When(condition, _) = item {
                if !self.holds(condition) {
                    continue;
                }
            }
            if let Some(setting) = setting_of(item) {
                fields.extend(self.setting_fields(setting, wiring));
            }
        }
        let name = self.name(self.number).to_uppercase();
        TabColumn::new(Some(column.heading.unwrap_or(&name)), fields)
    }

    fn setting_fields(&self, setting: &'static Setting, wiring: &mut Wiring) -> Vec<Field> {
        match setting.control {
            Control::Gauges { highest, labels } => {
                let mut fields = Vec::new();
                for (index, label) in labels.iter().enumerate() {
                    let entry = ItemEntry {
                        part: spec::OSCILLATORS,
                        number: self.number,
                        setting,
                        index,
                    };
                    let knob = self.knob_field(label, entry, highest);
                    fields.push(wiring.connected(Write::ListItemEntry(entry), knob));
                }
                fields
            }
            Control::Note => vec![self.note_field(setting, wiring)],
            _ => vec![self.setting_field(setting, wiring)],
        }
    }

    fn knob_field(&self, label: &str, entry: ItemEntry, highest: i64) -> Field {
        let numbers = self.value(entry.setting);
        let number = numbers
            .as_list()
            .and_then(|numbers| numbers.get(entry.index))
            .and_then(Data::as_i64)
            .unwrap_or(0);
        let knob = BoundedNumber {
            number,
            lowest: 0,
            highest,
            value: &number.to_string(),
            layout: GaugeLayout::InARow(KIT_GAUGE_CELLS),
        };
        bounded_gauge(label, &knob)
    }

    fn note_field(&self, setting: &'static Setting, wiring: &mut Wiring) -> Field {
        let note = self.value(setting).as_i64().unwrap_or(0);
        let field = Field::number(NumberField {
            label: setting.label,
            number: Some(note),
            lowest: Some(MIN_MIDI_NUMBER),
            highest: Some(MAX_MIDI_NUMBER),
            shown: Some(note_text(self.app, note)),
            ..NumberField::default()
        });
        wiring.connected(self.write(setting), field)
    }

    fn setting_field(&self, setting: &'static Setting, wiring: &mut Wiring) -> Field {
        let value = self.value(setting);
        let number = value.as_i64().unwrap_or(0);
        let (lowest, highest, shown) = match setting.control {
            Control::Bounded {
                lowest,
                highest,
                unit,
                zero,
            } => (lowest, highest, bounded_text(number, unit, zero)),
            Control::Gauge {
                lowest, highest, ..
            } => (lowest, highest, shown::percent(number)),
            _ => {
                let place = ControlContext {
                    setting,
                    label: setting.label,
                    value: &value,
                    write: self.write(setting),
                };
                return InstrumentEditor::control_field(&place, wiring);
            }
        };
        let bounded = BoundedNumber {
            number,
            lowest,
            highest,
            value: &shown,
            layout: GaugeLayout::InARow(KIT_GAUGE_CELLS),
        };
        let field = bounded_gauge(setting.label, &bounded);
        wiring.connected(self.write(setting), field)
    }

    fn write(&self, setting: &'static Setting) -> Write {
        Write::ListItem(spec::OSCILLATORS, self.number, setting.key)
    }
}

/// The setting an item of a layout shows, whatever its condition.
fn setting_of(item: &LayoutItem) -> Option<&'static Setting> {
    match item {
        LayoutItem::Setting(setting) | LayoutItem::When(_, setting) => Some(setting),
        LayoutItem::Row(_) => None,
    }
}

impl InstrumentEditor {
    /// The columns of a sound whose oscillators are a kit, or none for any other.
    pub(super) fn kit_columns(app: &App, sound: &Sound, wiring: &mut Wiring) -> Vec<TabColumn> {
        let Some(layout) = one_of_list(sound) else {
            return Vec::new();
        };
        let Some(list) = part_list(sound, spec::OSCILLATORS) else {
            return Vec::new();
        };
        let last = layout.names.len();
        let voice = ChosenVoice {
            app,
            sound,
            layout,
            list,
            number: (app.session.kit_voice + 1).min(last),
        };
        let mut columns = vec![voice.names_column(wiring)];
        for column in layout.columns {
            columns.push(voice.settings_column(column, wiring));
        }
        columns
    }
}
