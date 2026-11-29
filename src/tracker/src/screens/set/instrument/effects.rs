// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab: each effect block, with the fields of MultiTap, the analog echo, the tone control, Bitcrush and
//! saturation.

use super::*;

impl InstrumentEditor {
    /// One of Bax's shelves: a gauge of decibels from a cut of 15 to a lift of 15, halfway at 0 dB, which Bksp brings back,
    /// as wide as the FX blocks' other gauges so that two blocks fit side by side.
    pub(super) fn shelf_field(id: usize, label: &str, decibels: i64) -> Field {
        let shown = |decibels: i64| {
            let template = if decibels > 0 {
                synths::MSG_LIFT_DB_SHOWN
            } else {
                synths::MSG_DB_SHOWN
            };
            named(template, &[(fill::NUMBER, decibels.into())])
        };
        let share =
            (decibels + MOST_BAX_DECIBELS) as f64 / (MOST_BAX_DECIBELS + MOST_BAX_DECIBELS) as f64;
        let bar = gauge_bar(share, BLOCK_CELLS);
        let value = named(
            synths::MSG_SOUND_GAUGE,
            &[
                (spec::GAUGE, bar.as_str().into()),
                (spec::VALUE, shown(decibels).as_str().into()),
            ],
        );
        Field::number(
            id,
            label,
            Some(decibels),
            Some(-MOST_BAX_DECIBELS),
            Some(MOST_BAX_DECIBELS),
            0,
            Some(value),
        )
        .with_clear(&shown(0))
    }

    /// A MultiTap's fields after its effect: Sync, a row for each tap of its time and level, then Feedback and Tone.
    pub(super) fn multitap_fields(sound: &Sound, number: usize, ids: &mut Ids) -> Vec<Field> {
        let effect = |name: &str| sound.effect_setting(number, name);
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let shown_label = |label: &str| named_in(labels::MSG_EFFECT_SHOWN_LABELS, label);
        let synced = flag_or_on(&effect(spec::SYNC));
        let analog = text(&effect(spec::MODE)) == ANALOG;
        let mut fields = vec![
            chosen(
                ids.at(Write::Item(spec::EFFECTS, number, spec::MODE)),
                &numbered(synths::MSG_EFFECT_MODE_LABEL),
                &DELAY_MODES,
                &names_in(labels::MSG_DELAY_MODE_NAMES, &DELAY_MODES),
                &text(&effect(spec::MODE)),
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_MODE_LABEL)),
            Field::toggle(
                ids.at(Write::Item(spec::EFFECTS, number, spec::SYNC)),
                &numbered(synths::MSG_EFFECT_SYNC_LABEL),
                synced,
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_SYNC_LABEL)),
        ];
        // The analog device's one clock always glides, so it has no choice of how a time changes.
        if !analog {
            fields.push(
                chosen(
                    ids.at(Write::Item(spec::EFFECTS, number, spec::TIME_CHANGE)),
                    &numbered(synths::MSG_EFFECT_TIME_CHANGE_LABEL),
                    &TIME_CHANGES,
                    &names_in(labels::MSG_TIME_CHANGE_NAMES, &TIME_CHANGES),
                    &text(&effect(spec::TIME_CHANGE)),
                )
                .with_shown_label(&shown_label(synths::MSG_EFFECT_TIME_CHANGE_LABEL)),
            );
        }
        for (tap, names) in TAP_SETTINGS.iter().enumerate() {
            fields.push(Self::tap_row(sound, number, (tap, *names), synced, ids));
        }
        fields.push(
            chosen(
                ids.at(Write::Item(spec::EFFECTS, number, spec::FEEDBACK_FROM)),
                &numbered(synths::MSG_EFFECT_FEEDBACK_FROM_LABEL),
                &FEEDBACK_FROM_TAPS,
                &names_in(labels::MSG_FEEDBACK_FROM_NAMES, &FEEDBACK_FROM_TAPS),
                &text(&effect(spec::FEEDBACK_FROM)),
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_FEEDBACK_FROM_LABEL)),
        );
        fields.push(
            gauge(
                ids.at(Write::Item(spec::EFFECTS, number, spec::FEEDBACK)),
                &numbered(synths::MSG_EFFECT_FEEDBACK_LABEL),
                whole(&effect(spec::FEEDBACK)),
                (0, MAX_TAP_FEEDBACK),
                BLOCK_CELLS,
                synths::MSG_SOUND_PERCENT_SHOWN,
                (false, 1),
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_FEEDBACK_LABEL)),
        );
        let filters = [
            (
                spec::TONE,
                synths::MSG_EFFECT_TONE_LABEL,
                (MIN_TAP_TONE, MAX_TAP_TONE),
            ),
            (
                spec::LOW_CUT,
                synths::MSG_EFFECT_LOW_CUT_LABEL,
                (MIN_TAP_LOW_CUT, MAX_TAP_LOW_CUT),
            ),
        ];
        // The echoes' tone and low cut are frequencies, stepped coarser as they rise.
        for (name, label, bounds) in filters {
            fields.push(
                gauge(
                    ids.at_gauge(Write::Item(spec::EFFECTS, number, name), HERTZ_STRIDES),
                    &numbered(label),
                    whole(&effect(name)),
                    bounds,
                    BLOCK_CELLS,
                    synths::MSG_HERTZ_SHOWN,
                    (true, 1),
                )
                .with_shown_label(&shown_label(label)),
            );
        }
        if analog {
            fields.extend(Self::analog_fields(sound, number, ids));
        }
        fields
    }

    /// The analog echo's own settings, each a percent gauge.
    pub(super) fn analog_fields(sound: &Sound, number: usize, ids: &mut Ids) -> Vec<Field> {
        let shown_label = |label: &str| named_in(labels::MSG_EFFECT_SHOWN_LABELS, label);
        ANALOG_SETTINGS
            .iter()
            .map(|(name, label)| {
                gauge(
                    ids.at(Write::Item(spec::EFFECTS, number, name)),
                    &named(label, &[(fill::NUMBER, number.into())]),
                    whole(&sound.effect_setting(number, name)),
                    (0, MAX_PERCENT),
                    BLOCK_CELLS,
                    synths::MSG_SOUND_PERCENT_SHOWN,
                    (false, 1),
                )
                .with_shown_label(&shown_label(label))
            })
            .collect()
    }

    /// A multi-tap echo's row for one tap: its switch, its time, as a division of the beat where the echo is synced or
    /// milliseconds where not, and its level.
    pub(super) fn tap_row(
        sound: &Sound,
        number: usize,
        (tap, names): (
            usize,
            (&'static str, &'static str, &'static str, &'static str),
        ),
        synced: bool,
        ids: &mut Ids,
    ) -> Field {
        let effect = |name: &str| sound.effect_setting(number, name);
        let tapped = |label: &str| {
            named(
                label,
                &[(fill::NUMBER, number.into()), (fill::TAP, (tap + 1).into())],
            )
        };
        let (on, division, ms, level) = names;
        let switch = Field::toggle(
            ids.at(Write::Item(spec::EFFECTS, number, on)),
            &tapped(synths::MSG_EFFECT_TAP_ON_LABEL),
            flag_or_on(&effect(on)),
        );
        let time = if synced {
            let divisions: Vec<&str> = DELAY_DIVISIONS.iter().map(|(name, _)| *name).collect();
            chosen(
                ids.at(Write::Item(spec::EFFECTS, number, division)),
                &tapped(synths::MSG_EFFECT_TAP_TIME_LABEL),
                &divisions,
                &names_in(labels::MSG_DELAY_DIVISION_NAMES, &divisions),
                &text(&effect(division)),
            )
        } else {
            let milliseconds = whole(&effect(ms));
            let shown = named(
                synths::MSG_MILLISECONDS_SHOWN,
                &[(fill::NUMBER, milliseconds.into())],
            );
            Field::number(
                ids.at_gauge(Write::Item(spec::EFFECTS, number, ms), TIME_STRIDES),
                &tapped(synths::MSG_EFFECT_TAP_TIME_LABEL),
                Some(milliseconds),
                Some(1),
                Some(MAX_TAP_MS),
                1,
                Some(shown),
            )
        };
        let percent = whole(&effect(level));
        let bar = gauge_bar(percent as f64 / MAX_PERCENT as f64, TAP_LEVEL_CELLS);
        let value = named(
            synths::MSG_SOUND_PERCENT_SHOWN,
            &[(fill::NUMBER, percent.into())],
        );
        let shown = named(
            synths::MSG_NARROW_GAUGE,
            &[
                (fill::GAUGE, bar.as_str().into()),
                (fill::VALUE, value.as_str().into()),
            ],
        );
        let loudness = Field::number(
            ids.at(Write::Item(spec::EFFECTS, number, level)),
            &tapped(synths::MSG_EFFECT_TAP_LEVEL_LABEL),
            Some(percent),
            Some(0),
            Some(MAX_PERCENT),
            0,
            Some(shown),
        );
        let time = time.padded_to(if synced { DIVISION_WIDTH } else { TAP_MS_WIDTH });
        let row_label = named(
            synths::MSG_TAP_SHOWN_LABEL,
            &[(fill::TAP, (tap + 1).into())],
        );
        Field::cells(
            ids.next(),
            &tapped(synths::MSG_EFFECT_TAP_LABEL),
            vec![switch, time, loudness],
        )
        .stepped()
        .with_shown_label(&row_label)
    }

    /// The bitcrusher's fields: its bits, its dither and its rate, chosen among its rates.
    /// Bax's fields: its Bass and Treble shelves.
    pub(super) fn bax_fields(sound: &Sound, number: usize, ids: &mut Ids) -> Vec<Field> {
        let effect = |number: usize, name: &str| sound.effect_setting(number, name);
        let shown_label = |label: &str| named_in(labels::MSG_EFFECT_SHOWN_LABELS, label);
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let mut fields = Vec::new();
        for (name, label) in [
            (spec::BASS, synths::MSG_EFFECT_BASS_LABEL),
            (spec::TREBLE, synths::MSG_EFFECT_TREBLE_LABEL),
        ] {
            fields.push(
                Self::shelf_field(
                    ids.at(Write::Item(spec::EFFECTS, number, name)),
                    &numbered(label),
                    whole(&effect(number, name)),
                )
                .with_shown_label(&shown_label(label)),
            );
        }
        fields
    }

    pub(super) fn bitcrush_fields(sound: &Sound, number: usize, ids: &mut Ids) -> Vec<Field> {
        let effect = |number: usize, name: &str| sound.effect_setting(number, name);
        let shown_label = |label: &str| named_in(labels::MSG_EFFECT_SHOWN_LABELS, label);
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let mut fields = Vec::new();
        let bits = whole(&effect(number, spec::BITS));
        fields.push(
            Field::number(
                ids.at(Write::Item(spec::EFFECTS, number, spec::BITS)),
                &numbered(synths::MSG_EFFECT_BITS_LABEL),
                Some(bits),
                Some(MIN_BITS),
                Some(MAX_BITS),
                MIN_BITS,
                None,
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_BITS_LABEL)),
        );
        fields.push(
            Field::toggle(
                ids.at(Write::Item(spec::EFFECTS, number, spec::DITHER)),
                &numbered(synths::MSG_EFFECT_DITHER_LABEL),
                flag(&effect(number, spec::DITHER)),
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_DITHER_LABEL)),
        );
        let rate = whole(&effect(number, spec::RATE));
        let rates: Vec<String> = CRUSH_RATES.iter().map(|rate| rate.to_string()).collect();
        let rate_names: Vec<String> = CRUSH_RATES.iter().map(|rate| rate_shown(*rate)).collect();
        let rate_choices: Vec<&str> = rates.iter().map(String::as_str).collect();
        fields.push(
            chosen(
                ids.at(Write::Item(spec::EFFECTS, number, spec::RATE)),
                &numbered(synths::MSG_EFFECT_RATE_LABEL),
                &rate_choices,
                &rate_names,
                &rate.to_string(),
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_RATE_LABEL)),
        );
        fields
    }

    /// A saturator's fields: its curve, the first where the one written is not one of them, and its amount.
    pub(super) fn saturation_fields(sound: &Sound, number: usize, ids: &mut Ids) -> Vec<Field> {
        let effect = |number: usize, name: &str| sound.effect_setting(number, name);
        let shown_label = |label: &str| named_in(labels::MSG_EFFECT_SHOWN_LABELS, label);
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let mut fields = Vec::new();
        let curve = text(&effect(number, spec::CURVE));
        let curve = if CURVES.contains(&curve.as_str()) {
            curve
        } else {
            CURVES[0].to_string()
        };
        fields.push(
            chosen(
                ids.at(Write::Item(spec::EFFECTS, number, spec::CURVE)),
                &numbered(synths::MSG_EFFECT_CURVE_LABEL),
                CURVES,
                &names_in(labels::MSG_CURVE_NAMES, CURVES),
                &curve,
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_CURVE_LABEL)),
        );
        fields.push(
            gauge(
                ids.at(Write::Item(spec::EFFECTS, number, spec::AMOUNT)),
                &numbered(synths::MSG_EFFECT_AMOUNT_LABEL),
                whole(&effect(number, spec::AMOUNT)),
                (0, MAX_PERCENT),
                BLOCK_CELLS,
                synths::MSG_SOUND_PERCENT_SHOWN,
                (false, 1),
            )
            .with_shown_label(&shown_label(synths::MSG_EFFECT_AMOUNT_LABEL)),
        );
        fields
    }

    pub(super) fn effects_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let effect = |number: usize, name: &str| sound.effect_setting(number, name);
        let shown_label = |label: &str| named_in(labels::MSG_EFFECT_SHOWN_LABELS, label);
        let mut columns = Vec::new();
        for number in 1..=EFFECT_BLOCKS as usize {
            let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
            let chosen_effect = text(&effect(number, spec::EFFECT));
            let mut fields = vec![chosen(
                ids.at(Write::Item(spec::EFFECTS, number, spec::EFFECT)),
                &numbered(synths::MSG_EFFECT_BLOCK_LABEL),
                EFFECTS,
                &names_in(labels::MSG_EFFECT_NAMES, EFFECTS),
                &chosen_effect,
            )];
            if chosen_effect != NONE_EFFECT {
                if chosen_effect == MULTITAP {
                    fields.extend(Self::multitap_fields(sound, number, ids));
                } else if chosen_effect == BAX {
                    fields.extend(Self::bax_fields(sound, number, ids));
                } else if chosen_effect == BITCRUSH {
                    fields.extend(Self::bitcrush_fields(sound, number, ids));
                } else {
                    fields.extend(Self::saturation_fields(sound, number, ids));
                }
                fields.push(
                    gauge(
                        ids.at(Write::Item(spec::EFFECTS, number, spec::MIX)),
                        &numbered(synths::MSG_EFFECT_MIX_LABEL),
                        whole(&effect(number, spec::MIX)),
                        (0, MAX_PERCENT),
                        BLOCK_CELLS,
                        synths::MSG_SOUND_PERCENT_SHOWN,
                        (false, 1),
                    )
                    .with_shown_label(&shown_label(synths::MSG_EFFECT_MIX_LABEL)),
                );
            }
            let mut column = TabColumn::new(None, fields);
            column.boxed = true;
            columns.push(column);
        }
        let mut tab = Tab::new(synths::MSG_FX_TAB, columns);
        tab.not_ready = not_ready;
        tab
    }
}
