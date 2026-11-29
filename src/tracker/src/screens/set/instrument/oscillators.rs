// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Oscillators tab: the oscillators' type and Voices, Basic's oscillators' columns, and any type's own columns.

use super::*;

impl InstrumentEditor {
    pub(super) fn oscillators_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let mut top = vec![Self::type_field(sound, spec::OSCILLATORS, ids)];
        top.extend(Self::voices_field(sound, ids));
        let kind = sound.part_type(spec::OSCILLATORS);
        let mut columns = Vec::new();
        if kind == spec::BASIC {
            for number in 1..=BASIC_OSCILLATORS {
                let heading = named(
                    synths::MSG_OSCILLATOR_LABEL,
                    &[(fill::NUMBER, number.into())],
                );
                let waveform = text(&sound.oscillator(number, spec::WAVEFORM));
                let detune = whole(&sound.oscillator(number, spec::DETUNE));
                let fields = vec![
                    chosen(
                        ids.at(Write::Oscillator(number, spec::WAVEFORM)),
                        &heading,
                        OSCILLATOR_WAVEFORMS,
                        &names_in(labels::MSG_WAVEFORM_NAMES, OSCILLATOR_WAVEFORMS),
                        &waveform,
                    )
                    .with_shown_label(synths::MSG_WAVE_LABEL),
                    bounded_gauge(
                        ids.at(Write::Oscillator(number, spec::DETUNE)),
                        &named(
                            synths::MSG_OSCILLATOR_DETUNE_LABEL,
                            &[(fill::NUMBER, number.into())],
                        ),
                        detune,
                        (-MAX_DETUNE_CENTS, MAX_DETUNE_CENTS),
                        &named(synths::MSG_CENTS_SHOWN, &[(fill::NUMBER, detune.into())]),
                    )
                    .with_shown_label(synths::MSG_DETUNE_LABEL),
                    gauge(
                        ids.at(Write::Oscillator(number, spec::FINE)),
                        &named(
                            synths::MSG_OSCILLATOR_FINE_LABEL,
                            &[(fill::NUMBER, number.into())],
                        ),
                        whole(&sound.oscillator(number, spec::FINE)),
                        (-MOST_FINE_TENTHS, MOST_FINE_TENTHS),
                        GAUGE_CELLS,
                        synths::MSG_TENTH_CENTS_SHOWN,
                        (false, TENTHS),
                    )
                    .with_shown_label(synths::MSG_FINE_LABEL),
                    gauge(
                        ids.at(Write::Oscillator(number, spec::LEVEL)),
                        &named(
                            synths::MSG_OSCILLATOR_LEVEL_LABEL,
                            &[(fill::NUMBER, number.into())],
                        ),
                        whole(&sound.oscillator(number, spec::LEVEL)),
                        (0, MAX_PERCENT),
                        GAUGE_CELLS,
                        synths::MSG_SOUND_PERCENT_SHOWN,
                        (false, 1),
                    )
                    .with_shown_label(synths::MSG_LEVEL_LABEL),
                ];
                columns.push(TabColumn::new(Some(&heading), fields));
            }
        }
        // A type laid out in columns, such as Asheville's oscillators and its panel, stands them in the one row the
        // box scrolls along.
        if let Some(laid_out) = Self::described_columns(sound, spec::OSCILLATORS, ids) {
            columns.extend(laid_out);
            let mut tab = Tab::new(synths::MSG_OSCILLATORS_TAB, columns);
            tab.top = top;
            tab.not_ready = not_ready;
            return tab;
        }
        let mut own = Self::setting_fields(sound, spec::OSCILLATORS, ids);
        if kind == spec::DRUM {
            let knobs = sound.part_value(spec::OSCILLATORS, spec::KNOBS);
            for place in 0..KNOB_COUNT as usize {
                let number = knobs
                    .as_list()
                    .and_then(|knobs| knobs.get(place))
                    .map_or(0, whole);
                own.push(gauge(
                    ids.at(Write::Knob(place)),
                    labels::MSG_KNOB_LABELS[place],
                    number,
                    (0, MAX_KNOB),
                    GAUGE_CELLS,
                    synths::MSG_NUMBER_SHOWN,
                    (false, 1),
                ));
            }
        }
        // A type of no settings of its own, such as Basic, whose one oscillator has its column, shows no empty column.
        if !own.is_empty() {
            columns.push(TabColumn::new(
                Some(&named_in(labels::MSG_PART_HEADINGS, spec::OSCILLATORS)),
                own,
            ));
        }
        let mut tab = Tab::new(synths::MSG_OSCILLATORS_TAB, columns);
        tab.top = top;
        tab.not_ready = not_ready;
        tab
    }
}
