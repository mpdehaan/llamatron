// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab: each effect block, its effect's fields drawn from the effect's description, MultiTap's and its
//! analog echo's by their own layout.

use llamatron_backend::parts::{effects, Control, Layout, Part, Setting};

use super::*;

impl InstrumentEditor {
    /// A shelf: a gauge of decibels from a cut of its most to a lift of its most, halfway at 0 dB, which Bksp brings back,
    /// as wide as the FX blocks' other gauges so that two blocks fit side by side.
    pub(super) fn shelf_field(id: usize, label: &str, decibels: i64, most: i64) -> Field {
        let shown = |decibels: i64| {
            let template = if decibels > 0 {
                synths::MSG_LIFT_DB_SHOWN
            } else {
                synths::MSG_DB_SHOWN
            };
            named(template, &[(fill::NUMBER, decibels.into())])
        };
        let share = (decibels + most) as f64 / (most + most) as f64;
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
            Some(-most),
            Some(most),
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

    /// An effect's fields as its description lays them out, in order, each by its kind: a number, a gauge of a share,
    /// a shelf, a toggle, a choice of names or of sample rates.
    pub(super) fn described_fields(
        part: &Part,
        sound: &Sound,
        number: usize,
        ids: &mut Ids,
    ) -> Vec<Field> {
        part.settings
            .iter()
            .filter_map(|setting| Self::described_field(setting, sound, number, ids))
            .collect()
    }

    /// One setting of an effect as its kind shows it, labeled with its block's number; none for a setting its part's
    /// own layout draws.
    fn described_field(
        setting: &Setting,
        sound: &Sound,
        number: usize,
        ids: &mut Ids,
    ) -> Option<Field> {
        let value = sound.effect_setting(number, setting.key);
        let id = ids.at(Write::Item(spec::EFFECTS, number, setting.key));
        let label = named(setting.label, &[(fill::NUMBER, number.into())]);
        let shown_label = named_in(labels::MSG_EFFECT_SHOWN_LABELS, setting.label);
        let field = match setting.control {
            Control::Number { lowest, highest } => Field::number(
                id,
                &label,
                Some(whole(&value)),
                Some(lowest),
                Some(highest),
                lowest,
                None,
            ),
            Control::Percent => gauge(
                id,
                &label,
                whole(&value),
                (0, MAX_PERCENT),
                BLOCK_CELLS,
                synths::MSG_SOUND_PERCENT_SHOWN,
                (false, 1),
            ),
            Control::Shelf { most } => Self::shelf_field(id, &label, whole(&value), most),
            Control::Toggle => Field::toggle(id, &label, flag(&value)),
            Control::Named { choices, shown } => {
                let current = text(&value);
                let current = if choices.contains(&current.as_str()) {
                    current
                } else {
                    choices[0].to_string()
                };
                chosen(id, &label, choices, &names_in(shown, choices), &current)
            }
            Control::SampleRate { rates } => {
                let written: Vec<String> = rates.iter().map(|rate| rate.to_string()).collect();
                let names: Vec<String> = rates.iter().map(|rate| rate_shown(*rate)).collect();
                let choices: Vec<&str> = written.iter().map(String::as_str).collect();
                chosen(id, &label, &choices, &names, &whole(&value).to_string())
            }
            Control::ByLayout => return None,
        };
        Some(field.with_shown_label(&shown_label))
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
            if let Some(part) = effects::effect(&chosen_effect) {
                let own = match part.layout {
                    Layout::MultiTap => Self::multitap_fields(sound, number, ids),
                    Layout::InOrder => Self::described_fields(part, sound, number, ids),
                };
                fields.extend(own);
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
