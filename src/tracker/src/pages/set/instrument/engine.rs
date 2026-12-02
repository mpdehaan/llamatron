// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Engine tab: the engine, the device and channel a MIDI instrument plays through, and how it is sent.

use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::schema::tables::defaults::DEFAULT_PAN;
use llamatron_model::schema::tables::limits::{
    MAX_INSTRUMENT_LATENCY, MAX_KEYSWITCH_LEAD, MAX_PAN, MIN_INSTRUMENT_LATENCY,
    MIN_KEYSWITCH_LEAD, MIN_PAN,
};
use llamatron_names::file_format::{InstrumentKind, InstrumentSetting, FLUIDSYNTH_DEVICE};
use llamatron_names::midi::{MAX_CHANNEL, MIN_CHANNEL};
use llamatron_names::{fill, page_names, spec};
use llamatron_strings::{labels, marks, messages, named, synths};

use super::gm_sounds::gm_sound_text;
use super::plays::ENGINES;
use super::values::{chosen, names_in};
use super::wiring::{Wiring, Write};
use super::{InstrumentEditor, InstrumentView};
use crate::fields::field::{Field, NumberField};
use crate::fields::gauges::gauge;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::page_core::app::App;
use crate::widgets::controls::horizontal_gauge::{Growth, HorizontalGauge, GAUGE_CELLS};

impl InstrumentEditor {
    /// The Engine tab: the Engine and Percussion, then what the engine chosen plays by: a device's port and channel, a
    /// General MIDI sound and pan, or the built-in synths' Voice settings.
    pub(super) fn engine_tab(
        &self,
        app: &App,
        shown: &InstrumentView<'_>,
        wiring: &mut Wiring,
    ) -> Tab {
        let InstrumentView { instrument, sound } = *shown;
        let engine = Self::engine_of(instrument);
        let percussion = self.role(app, instrument, sound) == spec::PERCUSSION;
        let top = vec![
            wiring.wired(
                Write::EngineOf,
                chosen(
                    synths::MSG_ENGINE_LABEL,
                    ENGINES,
                    &names_in(labels::MSG_ENGINE_KIND_NAMES, ENGINES),
                    engine,
                ),
            ),
            wiring.wired(
                Write::Percussion,
                Field::toggle(synths::MSG_PERCUSSION_LABEL, percussion),
            ),
        ];
        let sending = self.sending_fields(instrument, percussion, wiring);
        let kept: &[&str] = match engine {
            InstrumentKind::MIDI => &[
                synths::MSG_DEVICE_LABEL,
                synths::MSG_CHANNEL_LABEL,
                synths::MSG_KEYSWITCH_LEAD_LABEL,
                synths::MSG_LATENCY_LABEL,
            ],
            page_names::FLUIDSYNTH if percussion => {
                &[synths::MSG_PAN_LABEL, synths::MSG_CHANNEL_LABEL]
            }
            page_names::FLUIDSYNTH => &[
                synths::MSG_GM_SOUND_LABEL,
                synths::MSG_PAN_LABEL,
                synths::MSG_CHANNEL_LABEL,
            ],
            _ => &[],
        };
        let mut fields: Vec<Field> = Vec::new();
        for label in kept {
            fields.extend(
                sending
                    .iter()
                    .filter(|field| field.label == *label)
                    .cloned(),
            );
        }
        if engine == page_names::LLAMASYNTH {
            fields = Self::voice_fields(sound, wiring);
        }
        let mut tab = Tab::new(synths::MSG_ENGINE_TAB, vec![TabColumn::new(None, fields)]);
        tab.top = top;
        tab
    }

    /// Every field of how an instrument is sent to a device or FluidSynth, which the Engine tab shows those of its
    /// engine from: its Device, Channel, General MIDI sound, Pan, keyswitch lead and latency.
    /// An instrument's Channel: typed within MIDI's channels, or through FluidSynth, where every track gets a channel of
    /// its own, shown as the drums' 10 for a percussion instrument and chosen for any other.
    pub(super) fn channel_field(
        instrument: &Instrument,
        through_fluidsynth: bool,
        percussion: bool,
        wiring: &mut Wiring,
    ) -> Field {
        if through_fluidsynth {
            // Every track through FluidSynth gets a channel of its own, a percussion instrument's tracks the drums' 10.
            let shown = if percussion {
                synths::MSG_DRUM_CHANNEL_SHOWN
            } else {
                synths::MSG_AUTO_CHANNEL_SHOWN
            };
            Field::custom(synths::MSG_CHANNEL_LABEL, shown)
        } else {
            let channel = instrument
                .stored_value(InstrumentSetting::CHANNEL)
                .and_then(Data::as_i64)
                .unwrap_or(1);
            wiring.wired(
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
            wiring.wired(
                Write::Setting(InstrumentSetting::DEVICE),
                Field::custom(
                    synths::MSG_DEVICE_LABEL,
                    device.unwrap_or(marks::MSG_NONE_SHOWN),
                )
                .with_picker()
                .with_clear(marks::MSG_NONE_SHOWN),
            ),
            channel,
            wiring.wired(
                Write::GmSound,
                Field::custom(synths::MSG_GM_SOUND_LABEL, &sound_shown)
                    .with_adjust()
                    .with_picker()
                    .with_clear(marks::MSG_NONE_SHOWN),
            ),
            Self::pan_field(instrument, wiring),
            wiring.wired(
                Write::Setting(InstrumentSetting::KEYSWITCH_LEAD),
                Field::number(NumberField {
                    label: synths::MSG_KEYSWITCH_LEAD_LABEL,
                    number: Some(lead),
                    lowest: Some(MIN_KEYSWITCH_LEAD),
                    highest: Some(MAX_KEYSWITCH_LEAD),
                    shown: Some(milliseconds(lead)),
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
            wiring.wired(
                Write::Setting(InstrumentSetting::LATENCY),
                Field::number(NumberField {
                    label: synths::MSG_LATENCY_LABEL,
                    number: Some(latency),
                    lowest: Some(MIN_INSTRUMENT_LATENCY),
                    highest: Some(MAX_INSTRUMENT_LATENCY),
                    shown: Some(milliseconds(latency)),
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
        // Only FluidSynth is sent the pan, since a device's own pan is its player's to set.
        if device != Some(FLUIDSYNTH_DEVICE) {
            fields.retain(|field| field.label != synths::MSG_PAN_LABEL);
        }
        fields
    }

    /// A FluidSynth instrument's Pan, a gauge from hard left at 0% to hard right at 100%, the middle at 50% unless set.
    pub(super) fn pan_field(instrument: &Instrument, wiring: &mut Wiring) -> Field {
        let pan = instrument.pan();
        let unit = if pan == DEFAULT_PAN {
            synths::MSG_PAN_CENTER_SHOWN
        } else {
            synths::MSG_SOUND_PERCENT_SHOWN
        };
        let center = named(
            synths::MSG_PAN_CENTER_SHOWN,
            &[(fill::NUMBER, DEFAULT_PAN.into())],
        );
        let measured = HorizontalGauge {
            number: pan,
            lowest: MIN_PAN,
            highest: MAX_PAN,
            cells: GAUGE_CELLS,
            unit,
            growth: Growth::Even,
            divisor: 1,
        };
        wiring.wired(
            Write::Setting(InstrumentSetting::PAN),
            gauge(synths::MSG_PAN_LABEL, &measured).with_clear(&center),
        )
    }
}
