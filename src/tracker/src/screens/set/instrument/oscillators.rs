// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Oscillators tab: the oscillators' type and Voices, their columns, and Asheville's.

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
        if kind == ASHEVILLE {
            columns.extend(Self::asheville_columns(sound, ids));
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

    /// Asheville's columns, after its panel: a column for each oscillator, its Range, its Wave (or, on the Continuous
    /// model, its Shape), Tune, Mix, Sub and On, then the panel's own settings.
    pub(super) fn asheville_columns(sound: &Sound, ids: &mut Ids) -> Vec<TabColumn> {
        let mut columns = Vec::new();
        for (number, names) in ASHEVILLE_OSCILLATORS.iter().enumerate() {
            let heading = named(
                synths::MSG_OSCILLATOR_LABEL,
                &[(fill::NUMBER, (number + 1).into())],
            );
            let speed = text(&sound.part_value(spec::OSCILLATORS, names[0]));
            let fields = names
                .iter()
                .filter(|name| Self::asheville_shows(sound, &speed, name))
                .map(|name| {
                    let column_label = named_in(
                        labels::MSG_ASHEVILLE_COLUMN_LABELS,
                        name.rsplit_once(characters::WORD_JOINER)
                            .map_or(*name, |(_, own)| own),
                    );
                    let field = if name.ends_with(RATE_SUFFIX) {
                        Self::oscillator_rate_field(sound, &speed, name, ids)
                    } else {
                        Self::setting_field(sound, spec::OSCILLATORS, ASHEVILLE, name, ids)
                    };
                    field.with_shown_label(&column_label)
                })
                .collect();
            columns.push(TabColumn::new(Some(&heading), fields));
        }
        let own = ASHEVILLE_PANEL
            .iter()
            .map(|name| Self::setting_field(sound, spec::OSCILLATORS, ASHEVILLE, name, ids))
            .collect();
        // The panel's own settings stand after the oscillators, in the one row the box scrolls along.
        columns.push(TabColumn::new(
            Some(&named_in(labels::MSG_PART_HEADINGS, spec::OSCILLATORS)),
            own,
        ));
        columns
    }

    /// Whether an Asheville oscillator's setting shows: its Wave on the Classic model and its Shape on Continuous, its
    /// Range at the Audio speed and its Rate at an LFO's.
    pub(super) fn asheville_shows(sound: &Sound, speed: &str, name: &str) -> bool {
        let continuous =
            sound.part_value(spec::OSCILLATORS, spec::MODEL).as_str() == Some(CONTINUOUS);
        let audio = speed == AUDIO_SPEED;
        let model_hides = if continuous {
            WAVE_SUFFIX
        } else {
            SHAPE_SUFFIX
        };
        let speed_hides = if audio { RATE_SUFFIX } else { RANGE_SUFFIX };
        !name.ends_with(model_hides) && !name.ends_with(speed_hides)
    }

    /// An Asheville oscillator's Rate at an LFO's speed: a gauge of its percent, shown with the hertz it gives there.
    pub(super) fn oscillator_rate_field(
        sound: &Sound,
        speed: &str,
        name: &'static str,
        ids: &mut Ids,
    ) -> Field {
        let percent = whole(&sound.part_value(spec::OSCILLATORS, name));
        let hertz = hertz_shown(lfo_speed::hertz(speed, percent as f64));
        let value = named(
            synths::MSG_LFO_RATE_SHOWN,
            &[
                (fill::PERCENT, percent.into()),
                (fill::HERTZ, hertz.as_str().into()),
            ],
        );
        let label = part_label(
            spec::OSCILLATORS,
            &named_in(labels::MSG_PART_SETTING_NAMES, name),
        );
        let most = lfo_speed::MOST_PERCENT as i64;
        bounded_gauge(
            ids.at(Write::Part(spec::OSCILLATORS, name)),
            &label,
            percent,
            (0, most),
            &value,
        )
    }
}
