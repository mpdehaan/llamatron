// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Mod Matrix route's settings as an object: what it reads, what scales it, what it moves, which way and how far, each
//! offering what the parts of the sound holding it give; and the number of the MIDI CC its Source or Via reads, on the
//! row under its lane.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{fill, messages, synths};

use super::offered::{destination_names, OfferPlace, OfferTable};
use super::route_context::{destinations, sources, vias, RouteContext};
use super::source_kind::RouteSourceKind;
use super::text::{MSG_CC_SHOWN, MSG_POLARITIES_SHOWN, MSG_POLARITY_NAMES};
use super::{
    control_named, control_word, AMOUNT, DEFAULT_CONTROL, DESTINATION, POLARITY, SOURCE, VIA,
};
use crate::constants::{spec, tabs};
use crate::dsp::HIGHEST_CONTROL;
use crate::registry::part_heading;
use crate::synth::sound::list_item::SoundListItem;
use crate::synth::sound::SynthSound;

/// Whether a route that reads a source swinging both ways moves its destination both ways, or one way alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    Bipolar,
    Unipolar,
}

impl ClosedSet for Polarity {
    const ALL: &'static [Polarity] = &[Polarity::Bipolar, Polarity::Unipolar];
    const WORDS: &'static [&'static str] = &[spec::BIPOLAR, spec::UNIPOLAR];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatrixRoute {
    settings: Settings,
}

impl MatrixRoute {
    /// Whether its Source reads a MIDI CC.
    fn reads_control(&self) -> bool {
        control_named(&self.get(&SOURCE)).is_some()
    }

    /// Whether its Via reads a MIDI CC.
    fn scales_by_control(&self) -> bool {
        control_named(&self.get(&VIA)).is_some()
    }

    /// The word its data writes for what it reads, what scales it or what it moves, one that no component of the program
    /// has any longer included; none where it writes no word.
    fn written_word<K: ValueKind>(&self, end: &Setting<K>) -> &str {
        self.settings.written(end).and_then(Data::as_str).unwrap_or(spec::NONE)
    }

    /// Whether it reads something and moves something, however far.
    pub fn is_connected(&self) -> bool {
        self.get(&SOURCE) != spec::NONE && self.get(&DESTINATION) != spec::NONE
    }

    /// Whether it reads the modulator of a number, from 1, or something of the modulator's, as its Source or its Via.
    pub fn reads_modulator(&self, number: usize) -> bool {
        let is_of_modulator = |word: &str| OfferPlace::Slot(number).offer(word).is_some();
        is_of_modulator(&self.get(&SOURCE)) || is_of_modulator(&self.get(&VIA))
    }

    /// Whether it reads a part of the voice, such as an envelope, as its Source or its Via.
    pub fn reads_part(&self, part: &str) -> bool {
        self.get(&SOURCE) == part || self.get(&VIA) == part
    }

    /// Whether some offers hold all it names: what it reads, what scales it and what it moves, each of them a MIDI CC,
    /// which every sound hears, nothing, or one of the offers.
    pub(crate) fn is_offered_by(&self, offers: &OfferTable) -> bool {
        let is_read = |word: &str| {
            word == spec::NONE || control_named(word).is_some() || offers.has_source(word)
        };
        let moves = self.written_word(&DESTINATION);
        is_read(self.written_word(&SOURCE))
            && is_read(self.written_word(&VIA))
            && (moves == spec::NONE || offers.has_destination(moves))
    }
}

/// The polarities, each by its name, its cell showing its mark before it.
fn polarities(_route: &MatrixRoute, _around: &RouteContext) -> Vec<LabeledChoice> {
    let polarity = |((word, name), shown): (&(&str, &str), &str)| {
        LabeledChoice::word(word, name.to_string()).with_short(shown.to_string())
    };
    MSG_POLARITY_NAMES.iter().zip(MSG_POLARITIES_SHOWN).map(polarity).collect()
}

/// The number of the CC a Source or Via reads, stored as the source that reads it; nothing starts it on the CC it
/// starts on.
fn control_number(end: &'static Setting<RouteSourceKind>) -> ValueAccess<MatrixRoute> {
    let read = move |route: &MatrixRoute| control_named(&route.get(end)).map(i64::from);
    let store = move |route: &mut MatrixRoute, number: Option<i64>| {
        route.set(end, Some(control_word(number.unwrap_or(DEFAULT_CONTROL))))
    };
    ValueAccess::of(read, store, move |route| read(route).unwrap_or(DEFAULT_CONTROL))
}

/// The entry of the number of the CC a Source or Via reads, under a label of its own.
fn control_entry(
    end: &'static Setting<RouteSourceKind>,
    label: &'static str,
) -> ObjectSetting<MatrixRoute, RouteContext> {
    ObjectSetting::with_access(end, move || control_number(end))
        .again()
        .labeled(label)
        .ranged(|_, _| 0..=i64::from(HIGHEST_CONTROL))
        .formatted_as(Format::filled(MSG_CC_SHOWN, fill::NUMBER))
        .titled(messages::MSG_MIDI_CC_TITLE.to_string())
}

impl MatrixRoute {
    /// The route with what it reads, scales by and moves of one effect block's put on the other block's, and the
    /// other's on the one's, so that it follows its effect when the two blocks swap places, by their numbers from 1.
    pub(crate) fn with_blocks_swapped(mut self, one: usize, other: usize) -> MatrixRoute {
        let swapped = |word: &str| OfferPlace::block_word_swapped(word, one, other);
        for end in [&SOURCE, &VIA] {
            if let Some(word) = self.own(end) {
                // A word of an effect's offers spelled as another block's is offered as surely as its own.
                let _ = self.set(end, Some(swapped(&word)));
            }
        }
        let destination = self.own(&DESTINATION).map(swapped);
        let listed = destination.and_then(|word| {
            destination_names().iter().map(|(listed, _)| *listed).find(|listed| *listed == word)
        });
        if listed.is_some() {
            let _ = self.set(&DESTINATION, listed);
        }
        self
    }
}

impl SoundListItem for MatrixRoute {
    type Context = RouteContext;

    const LIST: &'static str = spec::MATRIX;

    fn of_item(item: &Data) -> MatrixRoute {
        MatrixRoute { settings: Settings::read(item, MatrixRoute::names().into_iter()) }
    }

    fn row(setting: SettingId) -> Option<ObjectSetting<MatrixRoute, RouteContext>> {
        MatrixRoute::layout().into_setting(setting)
    }

    fn context(sound: &SynthSound) -> RouteContext {
        RouteContext::of(sound)
    }

    /// The route as its lane writes it: its settings in their order, each held at its default left out.
    fn item_data(&self) -> Data {
        Data::Map(MatrixRoute::settings_layout().written(&self.settings))
    }
}

impl HasSettings for MatrixRoute {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout<RouteContext> for MatrixRoute {
    fn of(settings: Settings) -> MatrixRoute {
        MatrixRoute { settings }
    }

    fn layout() -> ObjectLayout<MatrixRoute, RouteContext> {
        let entries = vec![
            ObjectSetting::of(&SOURCE).offering(sources),
            ObjectSetting::of(&VIA).offering(vias),
            ObjectSetting::of(&DESTINATION).offering(destinations),
            ObjectSetting::of(&POLARITY).offering(polarities),
            ObjectSetting::of(&AMOUNT),
            control_entry(&SOURCE, synths::MSG_SLOT_SOURCE_CC_LABEL)
                .when(MatrixRoute::reads_control),
            control_entry(&VIA, synths::MSG_SLOT_VIA_CC_LABEL).when(MatrixRoute::scales_by_control),
        ];
        ObjectLayout::column(tabs::MATRIX, entries)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::MATRIX)
    }
}
