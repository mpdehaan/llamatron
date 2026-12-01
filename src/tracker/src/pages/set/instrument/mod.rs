// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's page: its name, how loud it plays, its role, kind and engine, then its MIDI tab and its
//! built-in sound's tabs, and its buttons.

mod amp;
mod controls;
mod effects;
mod engine;
mod envelopes;
mod fields;
mod filter;
mod lfos;
mod matrix;
mod oscillators;
mod slots;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use llamatron_backend::parts::effects::EFFECT_BLOCKS;
use llamatron_backend::parts::synth::oscillators as oscillator_types;
use llamatron_backend::parts::synth::speeds as lfo_speed;
use llamatron_backend::parts::{Layout, LayoutItem};
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Instrument;
use llamatron_model::schema::tables::defaults::DEFAULT_PAN;
use llamatron_model::schema::tables::defaults::DEFAULT_VELOCITY;
use llamatron_model::schema::tables::file_format::{
    InstrumentSetting, Section, BIPOLAR_SOURCES, FILTER_SHARINGS, FLUIDSYNTH_DEVICE,
    MATRIX_DESTINATIONS, MATRIX_POLARITIES, MATRIX_SOURCES,
};
use llamatron_model::schema::tables::limits::{
    LFO_COUNT, MATRIX_SLOTS, MAX_GLIDE_MS, MAX_GM_SOUND, MAX_INSTRUMENT_LATENCY,
    MAX_KEYSWITCH_LEAD, MAX_PAN, MAX_SID_RATE, MAX_VELOCITY_PERCENT, MAX_VOICES,
    MAX_VOLUME_PERCENT, MIN_GM_SOUND, MIN_INSTRUMENT_LATENCY, MIN_KEYSWITCH_LEAD, MIN_PAN,
    MIN_VELOCITY_PERCENT,
};
use llamatron_names::file_format::InstrumentKind;
use llamatron_names::file_format::InstrumentRole;
use llamatron_names::file_format::TrackSetting;
use llamatron_names::midi::MAX_CC_NUMBER;
use llamatron_names::midi::{MAX_CHANNEL, MAX_VELOCITY, MIN_CHANNEL, MIN_VELOCITY};
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_names::{fill, spec, words};
use llamatron_strings::{labels, legends, marks, messages, named, synths};

use self::fields::condition_holds;
use self::slots::Slot;
use crate::dialogs::keyswitch_map::KeyswitchMapDialog;
use crate::dialogs::rename::ask_rename;
use crate::dialogs::Answer;
use crate::dialogs::{ConfirmDialog, OpensOn};
use crate::forms::gauges::{bounded_gauge, gauge, hertz_shown, Bounded};
use crate::forms::handlers::with_edit_handlers;
#[cfg(test)]
use crate::forms::nodes::Kind as FieldKind;
use crate::forms::nodes::{ChoiceField, Edit, Field, NumberField};
use crate::keybindings::{InstrumentEditor as Keys, KeyClass};
use crate::pages::arrange::arrange_tabs::ask_name_or_above;
use crate::pages::arrange::arrange_tabs::chosen_name;
use crate::pages::field_page::{map_fields, on_any_row, Form, Node, OwnOffer};
use crate::pages::listening::listen_to_instrument;
use crate::pages::listening::stop_listening_to_pattern;
use crate::pages::listening::ListenKey;
use crate::pages::pattern::open_preview_pattern;
use crate::playback::instrument_sound::PartList;
use crate::playback::instrument_sound::PresetData;
use crate::playback::instrument_sound::{Sound, ENVELOPE_PARTS};
use crate::settings::named_in;
use crate::tables::sounds::{ENGINES_OF_ROLE, SID_ATTACK_MS};
use crate::ui::app::App;
use crate::ui::page::Identity;
use crate::ui::themes::{self, Color};
use crate::widgets::controls::horizontal_gauge::{
    Breadth, Growth, HorizontalGauge, WordedGauge, GAUGE_CELLS,
};
use crate::widgets::controls::number_field::{Strides, STEPS_OF_ONE};
use crate::widgets::panels::dialog::Asks;
use crate::widgets::panels::tab_box::{Tab, TabBox, TabColumn};

const NAME: usize = 0;
const BLOCK_CELLS: usize = 8;
/// A Mod Matrix route's Polarity that moves its destination from nothing to its amount.
const MAX_PERCENT: i64 = 100;
const DEFAULT_ACCENT: i64 = 0;
const TENTHS: i64 = 10;
/// The engines the Engine tab offers, in order: off, an outside MIDI device, FluidSynth, the built-in synths.
const ENGINES: &[&str] = &[
    spec::OFF,
    InstrumentKind::MIDI,
    words::FLUIDSYNTH,
    words::LLAMASYNTH,
];
/// A Mod Matrix source that is a MIDI CC is `cc` and its number; the picker's entry that asks for one; the CC it asks
/// with first, the filter's cutoff by custom, and the highest CC.
const CONTROL_PREFIX: &str = spec::CC;
const DEFAULT_CC: i64 = 74;

/// The CC number a Mod Matrix source names, such as 74 for `cc74`, or None for any other source.
fn control_number(source: &str) -> Option<i64> {
    source
        .strip_prefix(CONTROL_PREFIX)?
        .parse::<i64>()
        .ok()
        .filter(|number| (0..=MAX_CC_NUMBER).contains(number))
}
/// The sources a route may read but never scale another by.
const SOURCES_ONLY: [&str; 1] = [spec::RANDOM];

#[derive(Clone)]
pub struct InstrumentEditor {
    pub name: String,
}

/// The most an instrument's accent adds to a note's velocity; and a Snail's lanes, Slow, Slower and Slowest, by place.
const MOST_INSTRUMENT_ACCENT: i64 = 127;
/// Where an effect block's settings start when one of them takes a value, as its effect's description says: every
/// setting set with it, or nothing where the effect starts nowhere new on it.
fn starting_point(
    sound: &Sound,
    number: usize,
    name: &str,
    value: Option<&Data>,
) -> Option<Vec<(&'static str, Data)>> {
    let effect = text(&sound.effect_setting(number, spec::EFFECT));
    let given = value.and_then(Data::as_str)?;
    let part = llamatron_backend::parts::effects::effect(&effect)?;
    let change = part
        .changes
        .iter()
        .find(|change| change.key == name && change.value == given)?;
    Some(
        change
            .sets
            .iter()
            .map(|(key, preset)| (*key, preset.to_data()))
            .collect(),
    )
}

fn flag_or_on(value: &Data) -> bool {
    !matches!(value, Data::Bool(false))
}

/// Whether the instrument slides into glided steps: on unless set off.
fn glides_on(sound: &Sound) -> bool {
    !matches!(sound.value(spec::GLIDES), Data::Bool(false))
}

/// Change the instrument of a name as one step to undo; nothing where the set holds no instrument of the name.
fn change_instrument(app: &mut App, name: &str, change: impl FnOnce(&mut Instrument)) {
    app.document.change_set(|setlist| {
        if let Some(instrument) = setlist.get_instrument_mut(name) {
            change(instrument);
        }
    });
}

fn text(value: &Data) -> String {
    value.as_str().unwrap_or("").to_string()
}

fn flag(value: &Data) -> bool {
    value.is_true()
}

/// A choice among values, each shown by its name.
/// The part whose types are filters, and how a choice that is no name, such as (none), begins.
const NOT_A_NAME: char = '(';

/// A part's types, each with its name, in the order its picker lists them: the filter's and the envelopes' by name, as a
/// picker's choices are, an entry that is no name, such as (none), first; another part's in its own order.
fn listed_types(part: &str) -> Vec<(&'static str, String)> {
    let mut types: Vec<(&'static str, String)> = crate::tables::sounds::offered_types(part)
        .into_iter()
        .map(|(kind, name)| (kind, name.to_string()))
        .collect();
    if part == spec::FILTER || ENVELOPE_PARTS.contains(&part) {
        types.sort_by_key(|(_, name)| (!name.starts_with(NOT_A_NAME), name.to_lowercase()));
    }
    types
}

fn chosen(id: usize, label: &str, choices: &[&str], names: &[String], current: &str) -> Field {
    let place = choices
        .iter()
        .position(|choice| *choice == current)
        .unwrap_or(0);
    let shown = names.get(place).cloned().unwrap_or_default();
    Field::choice(ChoiceField {
        id,
        label,
        choices: choices.iter().map(|choice| choice.to_string()).collect(),
        current,
        shown: Some(shown),
    })
    .with_names(names.to_vec())
}

fn names_in(table: &[(&str, &str)], choices: &[&str]) -> Vec<String> {
    choices
        .iter()
        .map(|choice| named_in(table, choice))
        .collect()
}

/// What a field of the page writes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Write {
    /// One of the instrument's own settings, the engine that plays it, whether it is percussion, its General MIDI sound.
    Setting(&'static str),
    EngineOf,
    Percussion,
    GmSound,
    /// One of its sound's own settings, a part's type or setting, an item or entry of a part's list, or a setting of an
    /// item of one of its sound's lists by its number from 1.
    Sound(&'static str),
    /// One of the voice's connections, such as To Amp's, shown on where the sound holds it unhooked as false.
    Connection(&'static str),
    PartType(&'static str),
    Part(&'static str, &'static str),
    /// A setting of an item of a part's list, by the item's number from 1, such as one of Basic's oscillators' Waves.
    ListItem(&'static str, usize, &'static str),
    /// An entry of a part's list of numbers, by its key and its place from 0, such as one of a drum's knobs.
    ListEntry(&'static str, &'static str, usize),
    Item(&'static str, usize, &'static str),
}

/// How far [ and ] step a gauge of times in milliseconds, coarser as they grow.
const TIME_STRIDES: Strides = (&[(20, 1), (100, 5), (500, 10), (2000, 50)], 100);
/// How far a frequency in hertz steps, coarser as it rises, so that a cutoff crosses its range in a few presses.
const HERTZ_STRIDES: Strides = (
    &[
        (100, 5),
        (500, 10),
        (1000, 25),
        (2000, 50),
        (5000, 100),
        (10000, 250),
    ],
    500,
);

/// Ids for the fields, counting on, with what each that writes writes.
#[derive(Default)]
struct Ids {
    last: usize,
    writes: Vec<(usize, Write)>,
}

impl Ids {
    fn next(&mut self) -> usize {
        self.last += 1;
        self.last
    }

    fn at(&mut self, write: Write) -> usize {
        let id = self.next();
        self.writes.push((id, write));
        id
    }

    /// What the field of an id writes, where it writes something.
    fn write_of(&self, id: usize) -> Option<Write> {
        let (_, write) = self.writes.iter().find(|(found, _)| *found == id)?;
        Some(*write)
    }
}

/// The instrument the page shows, and its sound.
pub(super) struct Shown<'a> {
    pub instrument: &'a Instrument,
    pub sound: &'a Sound,
}

/// What a field writes, and the value it writes, or None to leave the setting out.
struct FieldWrite {
    write: Write,
    value: Option<Data>,
}

/// An edit of one part's setting, by the part's name.
struct PartEdit {
    part: &'static str,
    edit: Edit,
}

impl InstrumentEditor {
    /// A field the page's table says what it writes, with handlers writing it.
    fn handled(&self, field: Field, ids: &Ids) -> Field {
        let Some(write) = ids.write_of(field.id) else {
            return field;
        };
        let editor = self.clone();
        with_edit_handlers(
            field,
            Rc::new(move |app: &mut App, edit: &Edit| editor.edit_write(app, write, edit)),
        )
    }

    /// One of the editor's methods as a handler of an event that gives no value, holding the editor.
    fn event(&self, act: fn(&InstrumentEditor, &mut App)) -> impl Fn(&mut App) + 'static {
        let editor = self.clone();
        move |app| act(&editor, app)
    }

    /// Do what an edit of a field does to what the field writes: the General MIDI sound or the device picked, a
    /// part's arpeggio, a Mod Matrix lane given to a CC, or the value the field makes of the edit.
    fn edit_write(&self, app: &mut App, write: Write, edit: &Edit) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let sound = Sound::of(instrument);
        if write == Write::GmSound && matches!(edit, Edit::Enter | Edit::Choice(_)) {
            self.choose_gm_sound(app, edit.clone());
            return;
        }
        if write == Write::Setting(InstrumentSetting::DEVICE) {
            self.choose_device(app, edit.clone());
            return;
        }
        if let Write::Part(part, spec::ARPEGGIO) = write {
            let part_edit = PartEdit {
                part,
                edit: edit.clone(),
            };
            self.edit_arpeggio(app, &sound, part_edit);
            return;
        }
        if let Some(read) = controlled_by_cc(write, edit, &sound) {
            let control = read.control.clamp(0, MAX_CC_NUMBER);
            let value = Data::text(&format!("{CONTROL_PREFIX}{control}"));
            let changed = sound.with_item(spec::MATRIX, read.number, read.name, value);
            self.write_setting(app, InstrumentSetting::SOUND, Some(changed));
            return;
        }
        let gm_sound = instrument
            .get_written(InstrumentSetting::GM_SOUND)
            .and_then(Data::as_i64)
            .unwrap_or(0);
        let Some(value) = value_of(edit.clone(), write, gm_sound) else {
            return;
        };
        self.write_value(app, &sound, FieldWrite { write, value });
    }

    /// Write one of the instrument's settings, or take it out of the file with None.
    fn write_setting(&self, app: &mut App, setting: &str, value: Option<Data>) {
        change_instrument(app, &self.name, |instrument| {
            instrument.set_written(setting, value);
        });
    }

    /// Write a value where a field writes it: one of the instrument's own settings, a Keyswitch lead of 0 left out, the
    /// engine and whether it is percussion asked of their own methods, or a setting of its sound.
    fn write_value(&self, app: &mut App, sound: &Sound, written: FieldWrite) {
        let FieldWrite { write, value } = written;
        match write {
            Write::Setting(setting) if setting == InstrumentSetting::KEYSWITCH_LEAD => {
                let value = value.filter(|value| value.as_whole() != Some(0));
                self.write_setting(app, setting, value);
            }
            Write::Setting(setting) => self.write_setting(app, setting, value),
            Write::GmSound => self.write_setting(app, InstrumentSetting::GM_SOUND, value),
            Write::EngineOf => {
                let engine = value
                    .as_ref()
                    .and_then(Data::as_str)
                    .unwrap_or(InstrumentKind::MIDI)
                    .to_string();
                let device = self
                    .instrument(app)
                    .and_then(|instrument| instrument.get_written(InstrumentSetting::DEVICE))
                    .and_then(Data::as_str)
                    .map(str::to_string);
                self.choose_engine(app, device, &engine);
            }
            Write::Percussion => {
                let on = value.as_ref().is_some_and(|value| value.is_true());
                self.change_percussion(app, sound, on);
            }
            _ => {
                if let Some(changed) = sound_written(sound, write, value) {
                    self.write_setting(app, InstrumentSetting::SOUND, Some(changed));
                }
            }
        }
    }

    /// The GM sound field's ENTER, which picks a sound from General MIDI's families, or none, and its answer.
    fn choose_gm_sound(&self, app: &mut App, edit: Edit) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let current = instrument
            .get_written(InstrumentSetting::GM_SOUND)
            .and_then(Data::as_whole)
            .map_or(0, |whole| whole as usize);
        let sound = match edit {
            Edit::Enter => {
                let top = vec![(marks::MSG_NONE_SHOWN.to_string(), 0)];
                app.asking = Some(Edit::AskSound {
                    title: messages::MSG_GM_SOUND_TITLE.to_string(),
                    top,
                    groups: sound_families(),
                    current,
                });
                return;
            }
            Edit::Choice(chosen) => chosen
                .parse::<i128>()
                .ok()
                .filter(|sound| *sound > 0)
                .map(Data::Whole),
            _ => return,
        };
        change_instrument(app, &self.name, |instrument| {
            instrument.set_written(InstrumentSetting::GM_SOUND, sound);
        });
    }

    /// The SID's Arpeggio: ENTER types its semitones apart by spaces, refused on the status line unless whole numbers in
    /// range and few enough, and Bksp clears it back to none.
    fn edit_arpeggio(&self, app: &mut App, sound: &Sound, part_edit: PartEdit) {
        use llamatron_model::schema::tables::limits::{MAX_ARPEGGIO_STEPS, MAX_INTERVAL};
        let PartEdit { part, edit } = part_edit;
        let steps: Vec<i64> = match edit {
            Edit::Enter => {
                let typed: Vec<String> =
                    sound
                        .part_value(part, spec::ARPEGGIO)
                        .as_list()
                        .map_or(Vec::new(), |steps| {
                            steps
                                .iter()
                                .map(|step| step.as_i64().unwrap_or(0).to_string())
                                .collect()
                        });
                app.asking = Some(Edit::AskText {
                    title: named(
                        messages::MSG_ARPEGGIO_PROMPT,
                        &[(fill::MOST, MAX_ARPEGGIO_STEPS.into())],
                    ),
                    value: typed.join(synths::MSG_ARPEGGIO_SEPARATOR),
                });
                return;
            }
            Edit::Clear => Vec::new(),
            Edit::Text(text) => {
                let parsed: Option<Vec<i64>> = text
                    .split_whitespace()
                    .map(|word| word.parse::<i64>().ok())
                    .collect();
                let valid = parsed.filter(|steps| {
                    steps.len() as i64 <= MAX_ARPEGGIO_STEPS
                        && steps.iter().all(|step| step.abs() <= MAX_INTERVAL)
                });
                let Some(steps) = valid else {
                    let words = [
                        (spec::MOST, MAX_ARPEGGIO_STEPS.into()),
                        (spec::HIGHEST, MAX_INTERVAL.into()),
                        (spec::VALUE, text.as_str().into()),
                    ];
                    app.refuse(&named(llamatron_strings::errors::ERR_BAD_ARPEGGIO, &words));
                    return;
                };
                steps
            }
            _ => return,
        };
        let value = Data::List(steps.into_iter().map(Data::whole).collect());
        let changed = sound.with_part_value(part, spec::ARPEGGIO, value);
        change_instrument(app, &self.name, |instrument| {
            instrument.set_written(InstrumentSetting::SOUND, Some(changed));
        });
    }

    /// Play the instrument by another engine: its Kind, and its Device where the engine is FluidSynth or an outside MIDI
    /// device, as one step to undo; what the other engines' fields hold is kept.
    fn choose_engine(&self, app: &mut App, device: Option<String>, engine: &str) {
        let kind = match engine {
            spec::OFF => Some(Data::text(spec::OFF)),
            words::LLAMASYNTH => Some(Data::text(TrackSetting::BUILT_IN)),
            _ => None,
        };
        let device = match engine {
            words::FLUIDSYNTH => Some(Data::text(FLUIDSYNTH_DEVICE)),
            InstrumentKind::MIDI if device.as_deref() == Some(FLUIDSYNTH_DEVICE) => None,
            _ => device.map(|device| Data::text(&device)),
        };
        change_instrument(app, &self.name, |instrument| {
            instrument.set_written(InstrumentSetting::KIND, kind);
            instrument.set_written(InstrumentSetting::DEVICE, device);
        });
    }

    /// Make the instrument percussion or not: refused while any track plays it, since the track's drums or notes depend
    /// on it; otherwise asked first, starting on NO, since its built-in synth settings give way to the new role's first
    /// engine.
    fn change_percussion(&self, app: &mut App, sound: &Sound, on: bool) {
        let uses = crate::uses::tracks_naming(
            app.document.get_setlist(),
            Section::INSTRUMENTS,
            &self.name,
        );
        if let Some((song, track)) = uses.first() {
            let words = [
                (spec::NAME, self.name.as_str().into()),
                (spec::TRACK, track.as_str().into()),
                (spec::SONG, song.as_str().into()),
            ];
            app.refuse(&named(
                llamatron_strings::errors::ERR_PERCUSSION_IN_USE,
                &words,
            ));
            return;
        }
        let role = if on {
            spec::PERCUSSION
        } else {
            InstrumentRole::NORMAL
        };
        let first_engine = ENGINES_OF_ROLE
            .iter()
            .find(|(found, _)| *found == role)
            .and_then(|(_, engines)| engines.first())
            .copied()
            .unwrap_or("");
        let replaced = sound.with_engine(first_engine);
        let name = self.name.clone();
        let title = named(
            messages::MSG_CHANGE_PERCUSSION_TITLE,
            &[(fill::NAME, self.name.as_str().into())],
        );
        let lines = vec![messages::MSG_PERCUSSION_REPLACES_SYNTH.to_string()];
        let dialog = ConfirmDialog::new(&title, lines, OpensOn::No, Asks::ToDelete).then(Box::new(
            move |app: &mut App, _: &Answer| {
                change_instrument(app, &name, |instrument| {
                    instrument.set_written(InstrumentSetting::ROLE, Some(Data::text(role)));
                    instrument.set_written(InstrumentSetting::SOUND, Some(replaced.clone()));
                });
            },
        ));
        app.show_dialog(Box::new(dialog));
    }

    /// The Device field's ENTER, which picks a port of this computer, or no device, and its answer.
    fn choose_device(&self, app: &mut App, edit: Edit) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        let device = instrument
            .get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str)
            .map(str::to_string);
        let value = match edit {
            Edit::Enter => {
                // The ports this computer has now, and the instrument's own device among them even when it has gone, so
                // that it can be seen and kept.
                let mut ports = crate::playback::realtime::backend::device_port_names();
                if let Some(device) = device
                    .as_ref()
                    .filter(|device| *device != FLUIDSYNTH_DEVICE && !ports.contains(device))
                {
                    ports.push(device.clone());
                }
                // FluidSynth is an engine of its own on the Engine tab, so it is no device to choose here.
                ports.retain(|port| port != FLUIDSYNTH_DEVICE);
                let devices = crate::settings::sorted_names(&ports);
                ask_name_or_above(
                    app,
                    messages::MSG_DEVICE_TITLE,
                    marks::MSG_NONE_SHOWN,
                    devices,
                    device.as_deref(),
                );
                return;
            }
            Edit::Choice(chosen) => chosen_name(&chosen),
            Edit::Clear => None,
            _ => return,
        };
        change_instrument(app, &self.name, |instrument| {
            instrument.set_written(InstrumentSetting::DEVICE, value);
        });
    }

    /// The page's fields, and what each that writes writes.
    /// Open the Keyswitch Map, whose ten slots go into the instrument together on OK, as one undo step; a slot with nothing
    /// in it is written as none, and a map with nothing in any slot leaves the setting out of the file.
    fn open_keyswitch_map(&self, app: &mut App) {
        let keyswitches = crate::music::keyswitches::keyswitches_of(app, Some(&self.name));
        let title = named(
            messages::MSG_KEYSWITCH_MAP_TITLE,
            &[(spec::INSTRUMENT, self.name.as_str().into())],
        );
        let name = self.name.clone();
        let then = Box::new(
            move |app: &mut App, slots: Vec<crate::music::keyswitches::Keyswitch>| {
                let written: Vec<Data> = slots
                    .iter()
                    .map(|slot| {
                        let mut pairs = Vec::new();
                        if let Some(named) = &slot.name {
                            pairs.push((Data::text(spec::NAME), Data::text(named)));
                        }
                        if let Some(note) = slot.note {
                            pairs.push((Data::text(spec::NOTE), Data::whole(note)));
                        }
                        if pairs.is_empty() {
                            Data::Null
                        } else {
                            Data::Map(pairs)
                        }
                    })
                    .collect();
                let value = written
                    .iter()
                    .any(|slot| !slot.is_null())
                    .then_some(Data::List(written));
                change_instrument(app, &name, |held| {
                    held.set_written(spec::KEYSWITCHES, value);
                });
            },
        );
        app.show_dialog(Box::new(KeyswitchMapDialog::new(&title, keyswitches, then)));
    }

    fn built(&self, app: &App) -> (Vec<Node>, Ids) {
        let Some(instrument) = self.instrument(app) else {
            return (Vec::new(), Ids::default());
        };
        let sound = Sound::of(instrument);
        let mut ids = Ids::default();
        let velocity = instrument.get_default_velocity();
        let accent = instrument.get_accent();
        let percent = instrument
            .get_written(InstrumentSetting::VELOCITY)
            .and_then(Data::as_i64);
        let percent_shown =
            |percent: i64| named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())]);
        let accent_shown =
            |accent: i64| named(marks::MSG_ACCENT_SHOWN, &[(fill::ACCENT, accent.into())]);
        let in_effect = velocity.unwrap_or(DEFAULT_VELOCITY);
        // The instrument's own settings, its Name among them, are the first tab, so that the tabs have the page's height.
        let settings = vec![
            Field::name(NAME, &self.name),
            Field::number(NumberField {
                id: ids.at(Write::Setting(InstrumentSetting::DEFAULT_VELOCITY)),
                label: labels::MSG_DEFAULT_VELOCITY_LABEL,
                number: Some(in_effect),
                lowest: Some(MIN_VELOCITY),
                highest: Some(MAX_VELOCITY),
                start: DEFAULT_VELOCITY,
                ..NumberField::default()
            })
            .with_clear(&DEFAULT_VELOCITY.to_string()),
            Field::number(NumberField {
                id: ids.at(Write::Setting(InstrumentSetting::ACCENT)),
                label: labels::MSG_ACCENT_LABEL,
                number: Some(accent),
                lowest: Some(0),
                highest: Some(MOST_INSTRUMENT_ACCENT),
                start: DEFAULT_ACCENT,
                shown: Some(accent_shown(accent)),
            })
            .with_clear(&accent_shown(DEFAULT_ACCENT)),
            Field::number(NumberField {
                id: ids.at(Write::Setting(InstrumentSetting::VELOCITY)),
                label: labels::MSG_VELOCITY_PERCENT_LABEL,
                number: percent,
                lowest: Some(MIN_VELOCITY_PERCENT),
                highest: Some(MAX_VELOCITY_PERCENT),
                start: UNCHANGED_PERCENT,
                shown: Some(percent_shown(percent.unwrap_or(UNCHANGED_PERCENT))),
            })
            .with_clear(&percent_shown(UNCHANGED_PERCENT)),
        ];
        let mut nodes = Vec::new();
        let settings_tab = Tab::new(
            synths::MSG_SETTINGS_TAB,
            vec![TabColumn::new(None, settings)],
        );
        // The synth's own tabs follow the Engine tab only where LlamaSynth plays the instrument.
        let mut tabs = vec![
            settings_tab,
            self.engine_tab(
                app,
                &Shown {
                    instrument,
                    sound: &sound,
                },
                &mut ids,
            ),
        ];
        if Self::engine_of(instrument) == words::LLAMASYNTH {
            tabs.extend([
                Self::oscillators_tab(&sound, &mut ids),
                Self::envelopes_tab(&sound, &mut ids),
                Self::lfos_tab(&sound, &mut ids),
                Self::filter_tab(&sound, &mut ids),
                Self::amp_tab(&sound, &mut ids),
                Self::effects_tab(&sound, &mut ids),
                Self::matrix_tab(&sound, &mut ids),
            ]);
        }
        nodes.push(Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs,
        }));
        nodes.extend(
            self.buttons(app, &mut ids)
                .into_iter()
                .map(|field| Node::Field(Box::new(field))),
        );
        (nodes, ids)
    }

    /// The page's buttons, each pressing what it says: the preview pattern, the keyswitch map, and listening.
    fn buttons(&self, app: &App, ids: &mut Ids) -> Vec<Field> {
        vec![
            Field::button(
                ids.next(),
                synths::MSG_PREVIEW_PATTERN_LABEL,
                "",
                legends::What::EDIT,
            )
            .on_press(self.event(InstrumentEditor::open_preview)),
            Field::button(
                ids.next(),
                synths::MSG_KEYSWITCH_MAP_LABEL,
                Keys::KEYSWITCH_MAP.name,
                Keys::KEYSWITCH_MAP.what,
            )
            .on_press(self.event(InstrumentEditor::open_keyswitch_map)),
            self.listen_button(app, ids.next())
                .on_press(self.event(InstrumentEditor::listen_or_stop)),
        ]
    }

    /// The Listen button, which listens to the instrument, or stops it while it plays.
    fn listen_button(&self, app: &App, id: usize) -> Field {
        let key = if self.is_listening(app) {
            ListenKey::Stop
        } else {
            ListenKey::Listen
        };
        crate::pages::listening::listen_button(id, key)
    }

    /// Whether the instrument's preview pattern is being listened to.
    fn is_listening(&self, app: &App) -> bool {
        app.preview.playing_instrument() == Some(self.name.as_str())
    }

    /// L and the Listen button: listen to the instrument's preview pattern through it, or stop while it plays.
    fn listen_or_stop(&self, app: &mut App) {
        if self.is_listening(app) {
            stop_listening_to_pattern(app);
            return;
        }
        listen_to_instrument(app, &self.name);
    }

    /// The Preview pattern button: open the pattern editor on the instrument's preview pattern, made first if it has none,
    /// with this page's crumbs before it, so that ESC comes back here.
    fn open_preview(&self, app: &mut App) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        if instrument.get_preview().is_none() {
            let sound = Sound::of(instrument);
            let drum = self.role(app, instrument, &sound) == spec::PERCUSSION;
            change_instrument(app, &self.name, |instrument| {
                instrument.make_preview(drum);
            });
        }
        let key = llamatron_model::objects::instrument_previews::preview_key(&self.name);
        let crumbs = Identity::crumbs(self, app);
        app.show_page(open_preview_pattern(&key, crumbs));
    }

    fn instrument<'a>(&self, app: &'a App) -> Option<&'a Instrument> {
        match app.document.get_setlist().get_instrument(&self.name) {
            Some(instrument) => Some(instrument),
            _ => None,
        }
    }

    fn kind(instrument: &Instrument) -> String {
        instrument
            .get_written(InstrumentSetting::KIND)
            .and_then(Data::as_str)
            .unwrap_or(InstrumentKind::MIDI)
            .to_string()
    }

    /// Whether the instrument is normal or percussion: as written, or as its tracks play it, or by its drum machine.
    fn role(&self, app: &App, instrument: &Instrument, sound: &Sound) -> String {
        if let Some(role) = instrument
            .get_written(InstrumentSetting::ROLE)
            .and_then(Data::as_str)
        {
            return role.to_string();
        }
        let song = app.document.song();
        let tracks: Vec<bool> = song
            .tracks()
            .iter()
            .filter(|(_, track)| track.get_instrument_name().as_deref() == Some(self.name.as_str()))
            .map(|(_, track)| track.is_drum())
            .collect();
        if let Some(drum) = tracks.first() {
            return if *drum {
                spec::PERCUSSION
            } else {
                InstrumentRole::NORMAL
            }
            .to_string();
        }
        let plays = oscillator_types::plays(&sound.part_type(spec::OSCILLATORS));
        if Self::kind(instrument) == TrackSetting::BUILT_IN
            && plays == oscillator_types::Plays::Hits
        {
            return spec::PERCUSSION.to_string();
        }
        InstrumentRole::NORMAL.to_string()
    }

    /// The engine that plays an instrument, from its Kind and Device: off, an outside MIDI device, FluidSynth, or the
    /// built-in synths.
    fn engine_of(instrument: &Instrument) -> &'static str {
        let device = instrument
            .get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str);
        match Self::kind(instrument).as_str() {
            spec::OFF => spec::OFF,
            TrackSetting::BUILT_IN => words::LLAMASYNTH,
            _ if device == Some(FLUIDSYNTH_DEVICE) => words::FLUIDSYNTH,
            _ => InstrumentKind::MIDI,
        }
    }
}

fn part_label(part: &str, setting: &str) -> String {
    named(
        synths::MSG_PART_SETTING_LABEL,
        &[
            (
                fill::PART,
                named_in(labels::MSG_PART_NAMES, part).as_str().into(),
            ),
            (fill::SETTING, setting.into()),
        ],
    )
}

fn rate_shown(rate: i64) -> String {
    if rate == 0 {
        synths::MSG_RATE_OFF_SHOWN.to_string()
    } else {
        named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, rate.into())])
    }
}

impl Identity for InstrumentEditor {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        let section = Section::INSTRUMENTS;
        crate::ui::page::follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        crate::ui::page::named_exists(app, Section::INSTRUMENTS, &self.name)
    }

    fn name(&self) -> &'static str {
        "InstrumentEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![
            labels::Crumb::INSTRUMENTS.to_string(),
            named(
                labels::MSG_ITEM_CRUMB,
                &[(fill::NAME, self.name.as_str().into())],
            ),
        ]
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = named_in(labels::MSG_CAPTION_WORDS, Section::INSTRUMENTS).to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (spec::WHAT, what.as_str().into()),
                (spec::NAME, self.name.as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::INSTRUMENTS)
    }
}

impl Form for InstrumentEditor {
    /// ENTER on the Name field and F2 ask for a new name, refusing an empty one or one already taken.
    fn rename(&self, app: &mut App) -> Option<()> {
        ask_rename(
            app,
            Section::INSTRUMENTS,
            &self.name,
            messages::MSG_RENAME_INSTRUMENT_PROMPT,
        );
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let (nodes, ids) = self.built(app);
        map_fields(nodes, &|field| self.handled(field, &ids))
    }

    fn offers(&self) -> &'static [OwnOffer<Self>] {
        OWN_KEYS
    }
}

/// The Instrument page's own keys: the keyswitch map, and the key that plays or stops the instrument.
static OWN_KEYS: &[OwnOffer<InstrumentEditor>] = &[
    OwnOffer {
        binding: &Keys::KEYSWITCH_MAP,
        on: on_any_row,
        act: |page, app, _| page.open_keyswitch_map(app),
    },
    OwnOffer {
        binding: &Keys::LISTEN,
        on: |page, app, _| !page.is_listening(app),
        act: |page, app, _| page.listen_or_stop(app),
    },
    OwnOffer {
        binding: &Keys::STOP_LISTENING,
        on: |page, app, _| page.is_listening(app),
        act: |page, app, _| page.listen_or_stop(app),
    },
];

/// General MIDI's families for the sound picker, each its name with its sounds, each labeled by its number and name.
fn sound_families() -> Vec<(String, Vec<(String, usize)>)> {
    use llamatron_model::schema::tables::limits::GM_FAMILY_SIZE;
    labels::MSG_GM_FAMILIES
        .iter()
        .enumerate()
        .map(|(place, family)| {
            let first = place as i64 * GM_FAMILY_SIZE + MIN_GM_SOUND;
            let sounds = (first..first + GM_FAMILY_SIZE)
                .map(|sound| {
                    let name = labels::MSG_GM_SOUNDS
                        .get((sound - MIN_GM_SOUND) as usize)
                        .copied()
                        .unwrap_or("");
                    (
                        named(
                            synths::MSG_GM_SOUND_SHOWN,
                            &[(fill::NUMBER, sound.into()), (fill::NAME, name.into())],
                        ),
                        sound as usize,
                    )
                })
                .collect();
            (family.to_string(), sounds)
        })
        .collect()
}

/// A General MIDI sound as its field shows it: its number and its name.
fn gm_sound_shown(sound: i64) -> String {
    let name = labels::MSG_GM_SOUNDS
        .get((sound - MIN_GM_SOUND) as usize)
        .copied()
        .unwrap_or("");
    named(
        synths::MSG_GM_SOUND_SHOWN,
        &[(fill::NUMBER, sound.into()), (fill::NAME, name.into())],
    )
}

/// A part's Arpeggio: its steps in a row, or none, edited in their own editor.
fn arpeggio_field(id: usize, value: &Data) -> Field {
    let steps: Vec<String> = value.as_list().map_or(Vec::new(), |steps| {
        steps
            .iter()
            .map(|step| step.as_i64().unwrap_or(0).to_string())
            .collect()
    });
    let shown = if steps.is_empty() {
        marks::MSG_NONE_SHOWN.to_string()
    } else {
        steps.join(synths::MSG_ARPEGGIO_SEPARATOR)
    };
    Field::custom(id, synths::MSG_ARPEGGIO_LABEL, &shown)
        .with_enter(legends::What::EDIT)
        .with_clear(marks::MSG_NONE_SHOWN)
}

/// The field at an id, wherever it stands, in a tab box or not.
#[cfg(test)]
fn field_at(nodes: &[Node], id: usize) -> Option<Field> {
    nodes.iter().find_map(|node| match node {
        Node::Field(field) => field.find(id).cloned(),
        Node::TabBox(tab_box) => tab_box.tabs.iter().find_map(|tab| {
            tab.every_field()
                .into_iter()
                .find_map(|field| field.find(id).cloned())
        }),
    })
}

/// The CC a Mod Matrix slot's Source or Via is made to read by an edit: the slot, which of the two, and the CC.
struct ReadsCc {
    number: usize,
    name: &'static str,
    control: i64,
}

/// What an edit makes a slot's Source or Via read, where it makes it read a CC: MIDI CC chosen or stepped to reads the
/// CC it read before, else CC 74, and the CC's number on the row under the slot, typed, stepped or cleared, changes it.
fn controlled_by_cc(write: Write, edit: &Edit, sound: &Sound) -> Option<ReadsCc> {
    let (number, name, control) = match (write, edit) {
        (
            Write::Item(spec::MATRIX, number, name @ (spec::SOURCE | spec::VIA)),
            Edit::Choice(chosen),
        ) if chosen == words::MIDI_CC => {
            let read = text(&sound.matrix_setting(number, name));
            (number, name, control_number(&read).unwrap_or(DEFAULT_CC))
        }
        (Write::Item(spec::MATRIX, number, spec::SOURCE_CC), Edit::Number(control)) => {
            (number, spec::SOURCE, *control)
        }
        (Write::Item(spec::MATRIX, number, spec::VIA_CC), Edit::Number(control)) => {
            (number, spec::VIA, *control)
        }
        (Write::Item(spec::MATRIX, number, spec::SOURCE_CC), Edit::Clear) => {
            (number, spec::SOURCE, DEFAULT_CC)
        }
        (Write::Item(spec::MATRIX, number, spec::VIA_CC), Edit::Clear) => {
            (number, spec::VIA, DEFAULT_CC)
        }
        _ => return None,
    };
    Some(ReadsCc {
        number,
        name,
        control,
    })
}

/// The value an edit writes, None taking the setting out of the file, or None where the edit writes nothing; `[` and
/// `]` on the General MIDI sound step from the one written, none below the first.
fn value_of(edit: Edit, write: Write, gm_sound: i64) -> Option<Option<Data>> {
    match edit {
        Edit::Number(number) => Some(Some(Data::whole(number))),
        Edit::Toggle(on) => Some(Some(Data::Bool(on))),
        Edit::Choice(chosen) => Some(Some(Data::text(&chosen))),
        Edit::Clear => Some(None),
        Edit::Adjust(offset) if write == Write::GmSound => {
            let sound = gm_sound + offset;
            Some((sound > 0).then_some(Data::whole(sound.min(MAX_GM_SOUND))))
        }
        _ => None,
    }
}

/// The sound with a setting of it changed, or None where the write is not one of the sound's: an effect's rate is a
/// number of hertz, chosen as its text, and an effect turned analog starts from its warm starting point.
fn sound_written(sound: &Sound, write: Write, value: Option<Data>) -> Option<Data> {
    let sound_value = |value: Option<Data>| value.unwrap_or(Data::Null);
    match write {
        Write::Sound(name) => Some(sound.with_value(name, sound_value(value))),
        Write::PartType(part) => {
            let kind = value
                .as_ref()
                .and_then(Data::as_str)
                .unwrap_or("")
                .to_string();
            // Choosing a type that unhooks a connection switches it off, in the same undo step, a connection switched
            // on by hand giving way; leaving the type gives it back, but one switched off by hand stays off.
            let mut changed = sound.with_part_type(part, &kind);
            let unhooks =
                crate::tables::sounds::described(&kind).map_or(&[][..], |part| part.unhooks);
            for key in unhooks {
                if changed.get(key) == Some(&Data::Bool(false)) {
                    changed.remove(key);
                }
            }
            Some(changed)
        }
        Write::Connection(key) => {
            // The toggle shows the connection on; the sound holds whether it is unhooked.
            let on = value.as_ref().is_some_and(flag);
            Some(sound.with_value(key, Data::Bool(!on)))
        }
        Write::Part(part, name) => Some(sound.with_part_value(part, name, sound_value(value))),
        Write::ListItem(part, number, name) => {
            let list = part_list(sound, part)?;
            Some(sound.with_list_item(&list, number, name, sound_value(value)))
        }
        Write::ListEntry(part, key, place) => {
            Some(sound.with_list_entry(part, key, place, sound_value(value)))
        }
        Write::Item(spec::EFFECTS, number, name)
            if starting_point(sound, number, name, value.as_ref()).is_some() =>
        {
            let sets = starting_point(sound, number, name, value.as_ref()).unwrap_or_default();
            Some(sound.with_item_values(spec::EFFECTS, number, &sets))
        }
        Write::Item(list, number, name) => {
            let value = match (name, value) {
                (spec::RATE, Some(Data::Text(text))) if list == spec::EFFECTS => {
                    text.parse::<i128>().ok().map(Data::Whole)
                }
                (_, value) => value,
            };
            Some(sound.with_item(list, number, name, sound_value(value)))
        }
        Write::Setting(_) | Write::EngineOf | Write::Percussion | Write::GmSound => None,
    }
}

/// The list a part's type lays out as columns, where its type is laid out as one.
fn part_list(sound: &Sound, part: &'static str) -> Option<PartList> {
    let described = crate::tables::sounds::described(&sound.part_type(part))?;
    let Layout::List(list) = described.layout else {
        return None;
    };
    let first = list.items.iter().find_map(|item| match item {
        LayoutItem::Setting(setting) | LayoutItem::When(_, setting) => Some(*setting),
        LayoutItem::Row(_) => None,
    })?;
    Some(PartList {
        part,
        key: list.key,
        first,
    })
}
