// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Engine tab, which chooses what plays the instrument.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{InstrumentKind, FLUIDSYNTH_DEVICE};
use llamatron_model::objects::choices::instrument_engine::InstrumentEngine;
use llamatron_model::objects::instrument::{
    Instrument, CHANNEL, DEVICE, GLIDES, GM_SOUND, KEYSWITCH_LEAD, LATENCY, MIXER, PAN, TRACK,
};
use llamatron_model::objects::named_choice::{shown_name_of, NamedChoice};
use llamatron_strings::synths;

use super::gm_sounds::gm_sound_text;
use super::plays::ENGINES;
use super::values::{chosen, named_choice};
use super::wiring::{Wiring, Write};
use super::{InstrumentEditor, InstrumentView};
use crate::constants::spec;
use crate::fields::field::{ChoiceField, Clearing, Field};
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

/// What MIDI adds; what FluidSynth adds after its Mixer No.; and what FluidSynth's Voice tab holds: the General MIDI
/// sound, for a melodic instrument alone, and the channel. Each in the order they stand.
const MIDI_LABELS: [&str; 4] = [
    synths::MSG_DEVICE_LABEL,
    synths::MSG_CHANNEL_LABEL,
    synths::MSG_KEYSWITCH_LEAD_LABEL,
    synths::MSG_LATENCY_LABEL,
];
const FLUIDSYNTH_PLACING_LABELS: [&str; 1] = [synths::MSG_PAN_LABEL];
const FLUIDSYNTH_VOICE_LABELS: [&str; 2] = [synths::MSG_GM_SOUND_LABEL, synths::MSG_CHANNEL_LABEL];
/// The line Mixer No. takes.
const MIXER_FIELD: usize = 1;
/// The most Synth adds: Mixer No., Pan and, with more than one voice, Filter; and the line a column's heading takes.
const SYNTH_FIELDS: usize = 3;
const HEADING_LINES: usize = 1;
/// The line the Glide switch takes under what MIDI adds.
const GLIDE_SWITCH: usize = 1;

/// The fields of what an instrument sends, in the order of their labels.
fn fields_labeled(sending: &[Field], labels: &[&str]) -> Vec<Field> {
    labels
        .iter()
        .filter_map(|label| sending.iter().find(|field| field.label == *label))
        .cloned()
        .collect()
}

/// The name the Engine field shows an engine's word by.
fn engine_name(word: &str) -> String {
    let name = shown_name_of::<InstrumentEngine>(word);
    name.unwrap_or(word).to_string()
}

impl InstrumentEditor {
    /// The Engine field, which chooses what makes the instrument's sound.
    pub(super) fn engine_field(
        &self,
        app: &App,
        instrument: &Instrument,
        wiring: &mut Wiring,
    ) -> Field {
        let engine = Self::engine_of(instrument);
        let engine_names: Vec<String> = ENGINES.iter().map(|engine| engine_name(engine)).collect();
        let engines = ChoiceField {
            unavailable: self.unavailable_engines(app),
            ..named_choice(synths::MSG_ENGINE_LABEL, ENGINES, &engine_names, engine)
        };
        wiring.connected(Write::Engine, Field::choice(engines))
    }

    /// The column of what the instrument's Engine adds, under the Engine's heading, keeping the lines of the longest
    /// such column so that changing the Engine never changes the tab's height.
    pub(super) fn engine_column(
        &self,
        app: &App,
        shown: &InstrumentView<'_>,
        wiring: &mut Wiring,
    ) -> TabColumn {
        let InstrumentView { instrument, sound } = *shown;
        let engine = Self::engine_of(instrument);
        let fields = match engine {
            llamatron_model::objects::choices::constants::pages::BUILT_IN_SYNTH => {
                let mut fields =
                    vec![self.declared_field(app, MIXER.id()), self.declared_field(app, PAN.id())];
                fields.extend(Self::filter_sharing_field(sound, wiring));
                fields
            }
            InstrumentKind::OTHER_TRACK => instrument
                .other_track()
                .map(|other| vec![self.other_track_field(app, &other, wiring)])
                .unwrap_or_default(),
            llamatron_model::objects::choices::constants::pages::FLUIDSYNTH => {
                let sending = self.sending_fields(app, instrument, wiring);
                let mut fields = vec![self.declared_field(app, MIXER.id())];
                fields.extend(fields_labeled(&sending, &FLUIDSYNTH_PLACING_LABELS));
                fields
            }
            InstrumentKind::MIDI => {
                let sending = self.sending_fields(app, instrument, wiring);
                let mut fields = fields_labeled(&sending, &MIDI_LABELS);
                fields.push(Self::glide_switch(instrument, wiring));
                fields
            }
            _ => Vec::new(),
        };
        let heading = InstrumentEngine::named(engine).and_then(InstrumentEngine::heading);
        let mut column = TabColumn::new(heading, fields);
        let longest = [
            MIDI_LABELS.len() + GLIDE_SWITCH,
            MIXER_FIELD + FLUIDSYNTH_PLACING_LABELS.len(),
            SYNTH_FIELDS,
        ]
        .into_iter()
        .max()
        .unwrap_or(0);
        column.reserved_lines = HEADING_LINES + longest;
        column
    }

    /// FluidSynth's Voice tab: the General MIDI sound that plays the instrument, which a drum instrument leaves to its
    /// kit, and the channel it plays on.
    pub(super) fn voice_tab(
        &self,
        app: &App,
        instrument: &Instrument,
        wiring: &mut Wiring,
    ) -> FieldTab {
        let percussion = self.role(app, instrument) == spec::PERCUSSION;
        let sending = self.sending_fields(app, instrument, wiring);
        let mut fields = fields_labeled(&sending, &FLUIDSYNTH_VOICE_LABELS);
        if percussion {
            fields.retain(|field| field.label != synths::MSG_GM_SOUND_LABEL);
        }
        FieldTab::new(synths::MSG_VOICE_TAB, vec![TabColumn::new(None, fields)])
    }

    /// The Glide switch of a MIDI instrument, which plays the glides of its track's steps when it is on.
    fn glide_switch(instrument: &Instrument, wiring: &mut Wiring) -> Field {
        wiring.connected(
            Write::Setting(GLIDES.id()),
            Field::toggle(synths::MSG_GLIDE_LABEL, instrument.glides()),
        )
    }

    /// The Track field, which chooses the track whose instrument is used.
    fn other_track_field(&self, app: &App, other: &str, wiring: &mut Wiring) -> Field {
        let tracks = self.tracks_to_use(app);
        let choices: Vec<&str> = tracks.iter().map(String::as_str).collect();
        wiring.connected(
            Write::Setting(TRACK.id()),
            chosen(labels::MSG_TRACK_SIDE, &choices, &tracks, other),
        )
    }

    /// The channel it plays on, which FluidSynth chooses itself: the drum channel for drums, else the next free one.
    fn channel_field(&self, app: &App, through_fluidsynth: bool, percussion: bool) -> Field {
        if !through_fluidsynth {
            return self.declared_field(app, CHANNEL.id());
        }
        let shown = if percussion {
            synths::MSG_DRUM_CHANNEL_SHOWN
        } else {
            synths::MSG_AUTO_CHANNEL_SHOWN
        };
        Field::fixed(synths::MSG_CHANNEL_LABEL, shown)
    }

    /// What it sends and where: its device, channel, General MIDI sound, pan, keyswitch lead and latency.
    pub(super) fn sending_fields(
        &self,
        app: &App,
        instrument: &Instrument,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let percussion = self.role(app, instrument) == spec::PERCUSSION;
        let device = instrument.own(&DEVICE);
        let through_fluidsynth = device.as_deref() == Some(FLUIDSYNTH_DEVICE);
        let sound = instrument.own(&GM_SOUND);
        let sound_shown = sound.map_or(marks::MSG_NONE_SHOWN.to_string(), gm_sound_text);
        let mut fields = vec![
            wiring.connected(
                Write::Setting(DEVICE.id()),
                Field::picker(
                    synths::MSG_DEVICE_LABEL,
                    device.as_deref().unwrap_or(marks::MSG_NONE_SHOWN),
                )
                .with_clear(Clearing::Clear),
            ),
            self.channel_field(app, through_fluidsynth, percussion),
            wiring.connected(
                Write::GmSound,
                Field::stepped_picker(synths::MSG_GM_SOUND_LABEL, &sound_shown)
                    .with_clear(Clearing::Clear),
            ),
            self.declared_field(app, PAN.id()),
            self.declared_field(app, KEYSWITCH_LEAD.id()),
            self.declared_field(app, LATENCY.id()),
        ];
        if !through_fluidsynth {
            fields.retain(|field| field.label != synths::MSG_PAN_LABEL);
        }
        fields
    }
}
