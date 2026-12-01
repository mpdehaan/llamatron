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
mod listening;
mod matrix;
mod oscillators;
mod pickers;
mod slots;
#[cfg(test)]
mod tests;
mod writing;

use std::rc::Rc;

use llamatron_backend::parts::effects::EFFECT_BLOCKS;
use llamatron_backend::parts::synth::{oscillators as oscillator_types, speeds as lfo_speed};
use llamatron_backend::parts::{Layout, LayoutItem};
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Instrument;
use llamatron_model::schema::tables::defaults::{DEFAULT_PAN, DEFAULT_VELOCITY};
use llamatron_model::schema::tables::file_format::{
    InstrumentSetting, Section, BIPOLAR_SOURCES, FILTER_SHARINGS, FLUIDSYNTH_DEVICE,
    MATRIX_DESTINATIONS, MATRIX_POLARITIES, MATRIX_SOURCES,
};
use llamatron_model::schema::tables::limits::{
    LFO_COUNT, MATRIX_SLOTS, MAX_GLIDE_MS, MAX_INSTRUMENT_LATENCY, MAX_KEYSWITCH_LEAD, MAX_PAN,
    MAX_SID_RATE, MAX_VELOCITY_PERCENT, MAX_VOICES, MAX_VOLUME_PERCENT, MIN_GM_SOUND,
    MIN_INSTRUMENT_LATENCY, MIN_KEYSWITCH_LEAD, MIN_PAN, MIN_VELOCITY_PERCENT,
};
use llamatron_names::file_format::{InstrumentKind, InstrumentRole, TrackSetting};
use llamatron_names::midi::{MAX_CC_NUMBER, MAX_CHANNEL, MAX_VELOCITY, MIN_CHANNEL, MIN_VELOCITY};
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_names::{fill, spec, words};
use llamatron_strings::{labels, legends, marks, messages, named, synths};

use self::fields::condition_holds;
use self::slots::Slot;
use crate::dialogs::keyswitch_map::KeyswitchMapDialog;
use crate::dialogs::rename::ask_rename;
#[cfg(test)]
use crate::fields::field::Kind as FieldKind;
use crate::fields::field::{ChoiceField, Edit, Field, NumberField};
use crate::fields::field_page::{on_any_row, Form, Node, OwnOffer};
use crate::fields::gauges::{bounded_gauge, gauge, hertz_shown, Bounded};
use crate::fields::handlers::with_edit_handlers;
use crate::keybindings::{InstrumentEditor as Keys, KeyClass};
use crate::playback::instrument_sound::{PartList, PresetData, Sound, ENVELOPE_PARTS};
use crate::settings::named_in;
use crate::tables::sounds::SID_ATTACK_MS;
use crate::ui::app::App;
use crate::ui::page::{Identity, Named};
use crate::ui::themes::{self, Color};
use crate::widgets::controls::horizontal_gauge::{
    Breadth, Growth, HorizontalGauge, WordedGauge, GAUGE_CELLS,
};
use crate::widgets::controls::number_field::{Strides, STEPS_OF_ONE};
use crate::widgets::panels::tab_box::{Tab, TabBox, TabColumn};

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

fn chosen(label: &str, choices: &[&str], names: &[String], current: &str) -> Field {
    let place = choices
        .iter()
        .position(|choice| *choice == current)
        .unwrap_or(0);
    let shown = names.get(place).cloned().unwrap_or_default();
    Field::choice(ChoiceField {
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

/// What makes the page's fields write: the editor each field that writes hands its edits to.
struct Wiring {
    editor: InstrumentEditor,
    /// Each field that writes, with what it writes, for the tests to find it by.
    #[cfg(test)]
    wired: Vec<(Write, Field)>,
}

impl Wiring {
    fn of(editor: &InstrumentEditor) -> Wiring {
        Wiring {
            editor: editor.clone(),
            #[cfg(test)]
            wired: Vec::new(),
        }
    }

    /// A field with handlers writing what it is said to write.
    fn wired(&mut self, write: Write, field: Field) -> Field {
        let field = self.editor.handled(field, write);
        #[cfg(test)]
        self.wired.push((write, field.clone()));
        field
    }
}

/// The instrument the page shows, and its sound.
pub(super) struct Shown<'a> {
    pub instrument: &'a Instrument,
    pub sound: &'a Sound,
}

impl InstrumentEditor {
    /// A field with handlers writing what it is said to write.
    fn handled(&self, field: Field, write: Write) -> Field {
        let editor = self.clone();
        let handled = with_edit_handlers(
            field,
            Rc::new(move |app: &mut App, edit: &Edit| editor.edit_write(app, write, edit)),
        );
        if !pickers::asks_for(write) {
            return handled;
        }
        let asker = self.clone();
        handled.asks(move |app| pickers::asked(asker.instrument(app), write))
    }

    /// One of the editor's methods as a handler of an event that gives no value, holding the editor.
    fn event(&self, act: fn(&InstrumentEditor, &mut App)) -> impl Fn(&mut App) + 'static {
        let editor = self.clone();
        move |app| act(&editor, app)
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

    fn built(&self, app: &App) -> (Vec<Node>, Wiring) {
        let Some(instrument) = self.instrument(app) else {
            return (Vec::new(), Wiring::of(self));
        };
        let sound = Sound::of(instrument);
        let mut wiring = Wiring::of(self);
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
            Field::name(&self.name),
            wiring.wired(
                Write::Setting(InstrumentSetting::DEFAULT_VELOCITY),
                Field::number(NumberField {
                    label: labels::MSG_DEFAULT_VELOCITY_LABEL,
                    number: Some(in_effect),
                    lowest: Some(MIN_VELOCITY),
                    highest: Some(MAX_VELOCITY),
                    start: DEFAULT_VELOCITY,
                    ..NumberField::default()
                })
                .with_clear(&DEFAULT_VELOCITY.to_string()),
            ),
            wiring.wired(
                Write::Setting(InstrumentSetting::ACCENT),
                Field::number(NumberField {
                    label: labels::MSG_ACCENT_LABEL,
                    number: Some(accent),
                    lowest: Some(0),
                    highest: Some(MOST_INSTRUMENT_ACCENT),
                    start: DEFAULT_ACCENT,
                    shown: Some(accent_shown(accent)),
                })
                .with_clear(&accent_shown(DEFAULT_ACCENT)),
            ),
            wiring.wired(
                Write::Setting(InstrumentSetting::VELOCITY),
                Field::number(NumberField {
                    label: labels::MSG_VELOCITY_PERCENT_LABEL,
                    number: percent,
                    lowest: Some(MIN_VELOCITY_PERCENT),
                    highest: Some(MAX_VELOCITY_PERCENT),
                    start: UNCHANGED_PERCENT,
                    shown: Some(percent_shown(percent.unwrap_or(UNCHANGED_PERCENT))),
                })
                .with_clear(&percent_shown(UNCHANGED_PERCENT)),
            ),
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
                &mut wiring,
            ),
        ];
        if Self::engine_of(instrument) == words::LLAMASYNTH {
            tabs.extend([
                Self::oscillators_tab(&sound, &mut wiring),
                Self::envelopes_tab(&sound, &mut wiring),
                Self::lfos_tab(&sound, &mut wiring),
                Self::filter_tab(&sound, &mut wiring),
                Self::amp_tab(&sound, &mut wiring),
                Self::effects_tab(&sound, &mut wiring),
                Self::matrix_tab(&sound, &mut wiring),
            ]);
        }
        nodes.push(Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs,
        }));
        nodes.extend(
            self.buttons(app)
                .into_iter()
                .map(|field| Node::Field(Box::new(field))),
        );
        (nodes, wiring)
    }

    /// The page's buttons, each pressing what it says: the preview pattern, the keyswitch map, and listening.
    fn buttons(&self, app: &App) -> Vec<Field> {
        vec![
            Field::button(synths::MSG_PREVIEW_PATTERN_LABEL, "", legends::What::EDIT)
                .on_press(self.event(InstrumentEditor::open_preview)),
            Field::button(
                synths::MSG_KEYSWITCH_MAP_LABEL,
                Keys::KEYSWITCH_MAP.name,
                Keys::KEYSWITCH_MAP.what,
            )
            .on_press(self.event(InstrumentEditor::open_keyswitch_map)),
            self.listen_button(app)
                .on_press(self.event(InstrumentEditor::listen_or_stop)),
        ]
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

impl Named for InstrumentEditor {
    fn name(&self) -> &'static str {
        "InstrumentEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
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
        let (nodes, _) = self.built(app);
        nodes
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
fn arpeggio_field(value: &Data) -> Field {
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
    Field::custom(synths::MSG_ARPEGGIO_LABEL, &shown)
        .with_enter(legends::What::EDIT)
        .with_clear(marks::MSG_NONE_SHOWN)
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
