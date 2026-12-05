// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Engine tab, which chooses what plays the instrument.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::schema::tables::defaults::DEFAULT_PAN;
use llamatron_model::schema::tables::limits::{
    FIRST_SUBMIXER, MAX_INSTRUMENT_LATENCY, MAX_KEYSWITCH_LEAD, MAX_PAN, MIN_INSTRUMENT_LATENCY,
    MIN_KEYSWITCH_LEAD, MIN_PAN, SUBMIXERS,
};
use llamatron_names::file_format::{InstrumentKind, InstrumentSetting, FLUIDSYNTH_DEVICE};
use llamatron_names::midi::{MAX_CHANNEL, MIN_CHANNEL};
use llamatron_names::pairs::lookup;
use llamatron_names::{fill, page_names, spec};
use llamatron_strings::{labels, marks, messages, named, synths};

use super::gm_sounds::gm_sound_text;
use super::plays::ENGINES;
use super::values::{chosen, named_choice, names_in};
use super::wiring::{Wiring, Write};
use super::{InstrumentEditor, InstrumentView};
use crate::fields::field::{ChoiceField, Field, NumberField};
use crate::fields::gauges::{bounded_gauge_text, gauge, BoundedNumber};
use crate::fields::tab_box::{Tab, TabColumn};
use crate::page_core::app::App;
use crate::widgets::controls::horizontal_gauge::{GaugeLayout, Growth, HorizontalGauge};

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

impl InstrumentEditor {
    /// The Engine field, which chooses what makes the instrument's sound.
    pub(super) fn engine_field(
        &self,
        app: &App,
        instrument: &Instrument,
        wiring: &mut Wiring,
    ) -> Field {
        let engine = Self::engine_of(instrument);
        let engine_names = names_in(labels::MSG_ENGINE_KIND_NAMES, ENGINES);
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
        let percussion = self.role(app, instrument) == spec::PERCUSSION;
        let fields = match engine {
            page_names::BUILT_IN_SYNTH => {
                let mut fields = vec![
                    Self::mixer_field(instrument, wiring),
                    Self::pan_field(instrument, wiring),
                ];
                fields.extend(Self::filter_sharing_field(sound, wiring));
                fields
            }
            InstrumentKind::OTHER_TRACK => instrument
                .other_track()
                .map(|other| vec![self.other_track_field(app, other, wiring)])
                .unwrap_or_default(),
            page_names::FLUIDSYNTH => {
                let sending = self.sending_fields(instrument, percussion, wiring);
                let mut fields = vec![Self::mixer_field(instrument, wiring)];
                fields.extend(fields_labeled(&sending, &FLUIDSYNTH_PLACING_LABELS));
                fields
            }
            InstrumentKind::MIDI => {
                let sending = self.sending_fields(instrument, percussion, wiring);
                let mut fields = fields_labeled(&sending, &MIDI_LABELS);
                fields.push(Self::glide_switch(instrument, wiring));
                fields
            }
            _ => Vec::new(),
        };
        let heading = lookup(labels::MSG_ENGINE_HEADINGS, &engine).copied();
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
    pub(super) fn voice_tab(&self, app: &App, instrument: &Instrument, wiring: &mut Wiring) -> Tab {
        let percussion = self.role(app, instrument) == spec::PERCUSSION;
        let sending = self.sending_fields(instrument, percussion, wiring);
        let mut fields = fields_labeled(&sending, &FLUIDSYNTH_VOICE_LABELS);
        if percussion {
            fields.retain(|field| field.label != synths::MSG_GM_SOUND_LABEL);
        }
        Tab::new(synths::MSG_VOICE_TAB, vec![TabColumn::new(None, fields)])
    }

    /// The Glide switch of a MIDI instrument, which plays the glides of its track's steps when it is on.
    fn glide_switch(instrument: &Instrument, wiring: &mut Wiring) -> Field {
        wiring.connected(
            Write::Setting(InstrumentSetting::GLIDES),
            Field::toggle(synths::MSG_GLIDE_LABEL, instrument.glides()),
        )
    }

    /// The Track field, which chooses the track whose instrument is used.
    fn other_track_field(&self, app: &App, other: &str, wiring: &mut Wiring) -> Field {
        let tracks = self.tracks_to_use(app);
        let choices: Vec<&str> = tracks.iter().map(String::as_str).collect();
        wiring.connected(
            Write::Setting(InstrumentSetting::TRACK),
            chosen(labels::MSG_TRACK_SIDE, &choices, &tracks, other),
        )
    }

    pub(super) fn channel_field(
        instrument: &Instrument,
        through_fluidsynth: bool,
        percussion: bool,
        wiring: &mut Wiring,
    ) -> Field {
        if through_fluidsynth {
            let shown = if percussion {
                synths::MSG_DRUM_CHANNEL_SHOWN
            } else {
                synths::MSG_AUTO_CHANNEL_SHOWN
            };
            Field::fixed(synths::MSG_CHANNEL_LABEL, shown)
        } else {
            let channel = instrument
                .stored_value(InstrumentSetting::CHANNEL)
                .and_then(Data::as_i64)
                .unwrap_or(1);
            wiring.connected(
                Write::Setting(InstrumentSetting::CHANNEL),
                Field::number(NumberField {
                    label: synths::MSG_CHANNEL_LABEL,
                    number: Some(channel),
                    lowest: Some(MIN_CHANNEL),
                    highest: Some(MAX_CHANNEL),
                    start: 1,
                    prompt: Some(named(
                        messages::MSG_CHANNEL_PROMPT,
                        &[
                            (fill::LOWEST, MIN_CHANNEL.into()),
                            (fill::HIGHEST, MAX_CHANNEL.into()),
                        ],
                    )),
                    ..NumberField::default()
                }),
            )
        }
    }

    pub(super) fn sending_fields(
        &self,
        instrument: &Instrument,
        percussion: bool,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let device = instrument
            .stored_value(InstrumentSetting::DEVICE)
            .and_then(Data::as_str);
        let channel = Self::channel_field(
            instrument,
            device == Some(FLUIDSYNTH_DEVICE),
            percussion,
            wiring,
        );
        let sound = instrument
            .stored_value(InstrumentSetting::GM_SOUND)
            .and_then(Data::as_i64);
        let sound_shown = sound.map_or(marks::MSG_NONE_SHOWN.to_string(), gm_sound_text);
        let lead = instrument
            .stored_value(InstrumentSetting::KEYSWITCH_LEAD)
            .and_then(Data::as_i64)
            .unwrap_or(0);
        let latency = instrument
            .stored_value(InstrumentSetting::LATENCY)
            .and_then(Data::as_i64)
            .unwrap_or(0);
        let milliseconds = |number: i64| {
            named(
                synths::MSG_KEYSWITCH_LEAD_SHOWN,
                &[(fill::MILLISECONDS, number.into())],
            )
        };
        let mut fields = vec![
            wiring.connected(
                Write::Setting(InstrumentSetting::DEVICE),
                Field::picker(
                    synths::MSG_DEVICE_LABEL,
                    device.unwrap_or(marks::MSG_NONE_SHOWN),
                )
                .with_clear(marks::MSG_NONE_SHOWN),
            ),
            channel,
            wiring.connected(
                Write::GmSound,
                Field::stepped_picker(synths::MSG_GM_SOUND_LABEL, &sound_shown)
                    .with_clear(marks::MSG_NONE_SHOWN),
            ),
            Self::pan_field(instrument, wiring),
            wiring.connected(
                Write::Setting(InstrumentSetting::KEYSWITCH_LEAD),
                Field::number(NumberField {
                    label: synths::MSG_KEYSWITCH_LEAD_LABEL,
                    number: Some(lead),
                    lowest: Some(MIN_KEYSWITCH_LEAD),
                    highest: Some(MAX_KEYSWITCH_LEAD),
                    shown: Some(bounded_gauge_text(&BoundedNumber {
                        number: lead,
                        lowest: MIN_KEYSWITCH_LEAD,
                        highest: MAX_KEYSWITCH_LEAD,
                        value: &milliseconds(lead),
                        layout: GaugeLayout::Field,
                    })),
                    prompt: Some(named(
                        messages::MSG_KEYSWITCH_LEAD_PROMPT,
                        &[
                            (spec::LOWEST, MIN_KEYSWITCH_LEAD.into()),
                            (spec::HIGHEST, MAX_KEYSWITCH_LEAD.into()),
                        ],
                    )),
                    ..NumberField::default()
                }),
            ),
            wiring.connected(
                Write::Setting(InstrumentSetting::LATENCY),
                Field::number(NumberField {
                    label: synths::MSG_LATENCY_LABEL,
                    number: Some(latency),
                    lowest: Some(MIN_INSTRUMENT_LATENCY),
                    highest: Some(MAX_INSTRUMENT_LATENCY),
                    shown: Some(bounded_gauge_text(&BoundedNumber {
                        number: latency,
                        lowest: MIN_INSTRUMENT_LATENCY,
                        highest: MAX_INSTRUMENT_LATENCY,
                        value: &milliseconds(latency),
                        layout: GaugeLayout::Field,
                    })),
                    prompt: Some(named(
                        messages::MSG_LATENCY_PROMPT,
                        &[
                            (spec::LOWEST, MIN_INSTRUMENT_LATENCY.into()),
                            (spec::HIGHEST, MAX_INSTRUMENT_LATENCY.into()),
                        ],
                    )),
                    ..NumberField::default()
                }),
            ),
        ];
        if device != Some(FLUIDSYNTH_DEVICE) {
            fields.retain(|field| field.label != synths::MSG_PAN_LABEL);
        }
        fields
    }

    /// The Mixer field, a gauge that chooses the submixer the instrument plays into, by its number, so that every
    /// submixer it may choose shows.
    pub(super) fn mixer_field(instrument: &Instrument, wiring: &mut Wiring) -> Field {
        let measured = HorizontalGauge {
            number: instrument.mixer(),
            lowest: FIRST_SUBMIXER,
            highest: SUBMIXERS,
            unit: synths::MSG_NUMBER_SHOWN,
            growth: Growth::Even,
            divisor: 1,
        };
        wiring.connected(
            Write::Setting(InstrumentSetting::MIXER),
            gauge(synths::MSG_MIXER_LABEL, &measured),
        )
    }

    pub(super) fn pan_field(instrument: &Instrument, wiring: &mut Wiring) -> Field {
        let center = named(
            synths::MSG_SOUND_PERCENT_SHOWN,
            &[(fill::NUMBER, DEFAULT_PAN.into())],
        );
        let measured = HorizontalGauge {
            number: instrument.pan(),
            lowest: MIN_PAN,
            highest: MAX_PAN,
            unit: synths::MSG_SOUND_PERCENT_SHOWN,
            growth: Growth::Even,
            divisor: 1,
        };
        wiring.connected(
            Write::Setting(InstrumentSetting::PAN),
            gauge(synths::MSG_PAN_LABEL, &measured).with_clear(&center),
        )
    }
}
