// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The LFOs tab: each Modulators slot's type, rate and fade-in, and Snail's column.

use super::*;

impl InstrumentEditor {
    /// An LFO's Rate: a ratio to the note where it follows the key, or else a percentage across its Speed's span, shown
    /// with the hertz it gives, such as 74% (5.0 Hz).
    pub(super) fn lfo_rate_field(
        ids: &mut Ids,
        number: usize,
        speed: &str,
        keyed: bool,
        percent: &Data,
        ratio: &str,
    ) -> Field {
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let shown_label = named_in(labels::MSG_LFO_SHOWN_LABELS, synths::MSG_LFO_RATE_LABEL);
        if keyed {
            return chosen(
                ids.at(Write::Item(spec::LFOS, number, spec::RATIO)),
                &numbered(synths::MSG_LFO_RATIO_LABEL),
                lfo_speed::RATIOS,
                &lfo_speed::RATIOS
                    .iter()
                    .map(|ratio| ratio.to_string())
                    .collect::<Vec<_>>(),
                ratio,
            )
            .with_shown_label(&shown_label);
        }
        let percent = whole(percent);
        let hertz = hertz_shown(lfo_speed::hertz(speed, percent as f64));
        let value = named(
            synths::MSG_LFO_RATE_SHOWN,
            &[
                (fill::PERCENT, percent.into()),
                (fill::HERTZ, hertz.as_str().into()),
            ],
        );
        let most = lfo_speed::MOST_PERCENT as i64;
        let bar = gauge_bar(percent as f64 / most as f64, BLOCK_CELLS);
        let shown = named(
            synths::MSG_SOUND_GAUGE,
            &[
                (fill::GAUGE, bar.as_str().into()),
                (fill::VALUE, value.as_str().into()),
            ],
        );
        Field::number(
            ids.at(Write::Item(spec::LFOS, number, spec::RATE_PERCENT)),
            &numbered(synths::MSG_LFO_RATE_LABEL),
            Some(percent),
            Some(0),
            Some(most),
            0,
            Some(shown),
        )
        .with_shown_label(&shown_label)
    }

    /// An LFO+'s Fade in: a gauge of how long its depth takes to rise after a note, 0 to 10 s, "off" at 0.
    pub(super) fn fade_in_field(ids: &mut Ids, number: usize, milliseconds: i64) -> Field {
        let label = named(
            synths::MSG_LFO_FADE_IN_LABEL,
            &[(fill::NUMBER, number.into())],
        );
        let id = ids.at(Write::Item(spec::LFOS, number, spec::FADE_IN));
        if milliseconds == 0 {
            let bar = gauge_bar(0.0, BLOCK_CELLS);
            let shown = named(
                synths::MSG_SOUND_GAUGE,
                &[
                    (spec::GAUGE, bar.as_str().into()),
                    (spec::VALUE, synths::MSG_FADE_IN_OFF.into()),
                ],
            );
            return Field::number(
                id,
                &label,
                Some(0),
                Some(0),
                Some(LONGEST_FADE_IN_MS),
                0,
                Some(shown),
            );
        }
        gauge(
            id,
            &label,
            milliseconds,
            (0, LONGEST_FADE_IN_MS),
            BLOCK_CELLS,
            synths::MSG_MILLISECONDS_SHOWN,
            (true, 1),
        )
    }

    /// A Modulators slot's Type: what the slot holds, an LFO or a Snail.
    pub(super) fn slot_type_field(sound: &Sound, ids: &mut Ids, number: usize) -> Field {
        let label = named(synths::MSG_LFO_TYPE_LABEL, &[(fill::NUMBER, number.into())]);
        chosen(
            ids.at(Write::Item(spec::LFOS, number, spec::TYPE)),
            &label,
            LFO_TYPES,
            &names_in(labels::MSG_LFO_TYPE_NAMES, LFO_TYPES),
            &text(&sound.lfo_setting(number, spec::TYPE)),
        )
        .with_shown_label(&named_in(
            labels::MSG_LFO_SHOWN_LABELS,
            synths::MSG_LFO_TYPE_LABEL,
        ))
    }

    /// A Snail's weighting of one circuit: a gauge from -100% to +100%, 0 the circuit at its knob's center.
    pub(super) fn weighting_field(
        sound: &Sound,
        ids: &mut Ids,
        number: usize,
        name: &'static str,
        label: &str,
    ) -> Field {
        let percent = whole(&sound.lfo_setting(number, name));
        let (lowest, highest) = (-SNAIL_WEIGHTING_REACH, SNAIL_WEIGHTING_REACH);
        let shown = gauge_text(
            percent,
            lowest,
            highest,
            BLOCK_CELLS,
            synths::MSG_SIGNED_PERCENT_SHOWN,
            false,
            1,
        );
        let full = named(label, &[(fill::NUMBER, number.into())]);
        Field::number(
            ids.at(Write::Item(spec::LFOS, number, name)),
            &full,
            Some(percent),
            Some(lowest),
            Some(highest),
            0,
            Some(shown),
        )
        .with_shown_label(&named_in(labels::MSG_LFO_SHOWN_LABELS, label))
    }

    /// A Snail's lane's speed: a gauge of about how long a trip of the lane takes, in its own unit.
    pub(super) fn lane_speed_field(
        sound: &Sound,
        ids: &mut Ids,
        number: usize,
        lane: usize,
        label: &str,
    ) -> Field {
        let speed = &crate::sound_spec::SNAIL_LANES[lane];
        let held = sound
            .lfo_setting(number, speed.name)
            .as_whole()
            .map_or(speed.default, |held| held as i64);
        let shown = gauge_text(
            held,
            speed.lowest,
            speed.highest,
            BLOCK_CELLS,
            speed.shown,
            false,
            speed.divisor,
        );
        let full = named(label, &[(fill::NUMBER, number.into())]);
        let id = ids.at(Write::Item(spec::LFOS, number, speed.name));
        Field::number(
            id,
            &full,
            Some(held),
            Some(speed.lowest),
            Some(speed.highest),
            speed.default,
            Some(shown),
        )
        .with_shown_label(&named_in(labels::MSG_LFO_SHOWN_LABELS, label))
    }

    /// A slot holding a Snail: its Type, its two weightings A and B together, each lane's speed, and its switch.
    pub(super) fn snail_column(sound: &Sound, ids: &mut Ids, number: usize) -> TabColumn {
        let fields = vec![
            Self::slot_type_field(sound, ids, number),
            Self::weighting_field(sound, ids, number, spec::SLOW, synths::MSG_SNAIL_SLOW_LABEL),
            Self::weighting_field(
                sound,
                ids,
                number,
                spec::SLOWER,
                synths::MSG_SNAIL_SLOWER_LABEL,
            ),
            Self::lane_speed_field(
                sound,
                ids,
                number,
                SLOW_LANE,
                synths::MSG_SNAIL_SLOW_SPEED_LABEL,
            ),
            Self::lane_speed_field(
                sound,
                ids,
                number,
                SLOWER_LANE,
                synths::MSG_SNAIL_SLOWER_SPEED_LABEL,
            ),
            Self::lane_speed_field(
                sound,
                ids,
                number,
                SLOWEST_LANE,
                synths::MSG_SNAIL_SLOWEST_SPEED_LABEL,
            ),
            Field::toggle(
                ids.at(Write::Item(spec::LFOS, number, spec::ON)),
                &named(synths::MSG_LFO_ON_LABEL, &[(fill::NUMBER, number.into())]),
                flag(&sound.lfo_setting(number, spec::ON)),
            )
            .with_shown_label(&named_in(
                labels::MSG_LFO_SHOWN_LABELS,
                synths::MSG_LFO_ON_LABEL,
            )),
        ];
        let mut column = TabColumn::new(
            Some(&named(
                synths::MSG_LFO_LABEL,
                &[(fill::NUMBER, number.into())],
            )),
            fields,
        );
        column.boxed = true;
        column
    }

    pub(super) fn lfos_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let lfo = |number: usize, name: &str| sound.item(spec::LFOS, number, name, LFO_DEFAULTS);
        let shown_label = |label: &str| named_in(labels::MSG_LFO_SHOWN_LABELS, label);
        let mut columns = Vec::new();
        for number in 1..=LFO_COUNT as usize {
            if text(&sound.lfo_setting(number, spec::TYPE)) == SNAIL_TYPE {
                columns.push(Self::snail_column(sound, ids, number));
                continue;
            }
            let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
            let (shapes, speeds) = (LFO_SHAPES, lfo_speed::SPEED_NAMES);
            let shape = text(&sound.lfo_setting(number, spec::SHAPE));
            let speed = text(&sound.lfo_setting(number, spec::SPEED));
            let synced = flag(&lfo(number, spec::SYNC));
            let keyed = !synced && speed == lfo_speed::AUDIO_SPEED && flag(&lfo(number, spec::KEY));
            // Synced, the Rate is a length of the beat; free, a Speed and a Rate within it.
            let rate = if synced {
                chosen(
                    ids.at(Write::Item(spec::LFOS, number, spec::DIVISION)),
                    &numbered(synths::MSG_LFO_DIVISION_LABEL),
                    lfo_speed::DIVISIONS,
                    &names_in(labels::MSG_LFO_DIVISION_NAMES, lfo_speed::DIVISIONS),
                    &text(&lfo(number, spec::DIVISION)),
                )
                .with_shown_label(&shown_label(synths::MSG_LFO_DIVISION_LABEL))
            } else {
                Self::lfo_rate_field(
                    ids,
                    number,
                    &speed,
                    keyed,
                    &lfo(number, spec::RATE_PERCENT),
                    &text(&lfo(number, spec::RATIO)),
                )
            };
            let mut fields = vec![
                Self::slot_type_field(sound, ids, number),
                chosen(
                    ids.at(Write::Item(spec::LFOS, number, spec::SHAPE)),
                    &numbered(synths::MSG_LFO_SHAPE_LABEL),
                    shapes,
                    &names_in(labels::MSG_LFO_SHAPE_NAMES, shapes),
                    &shape,
                )
                .with_shown_label(&shown_label(synths::MSG_LFO_SHAPE_LABEL)),
                Field::toggle(
                    ids.at(Write::Item(spec::LFOS, number, spec::SYNC)),
                    &numbered(synths::MSG_LFO_SYNC_LABEL),
                    synced,
                )
                .with_shown_label(&shown_label(synths::MSG_LFO_SYNC_LABEL)),
            ];
            if !synced {
                fields.push(
                    chosen(
                        ids.at(Write::Item(spec::LFOS, number, spec::SPEED)),
                        &numbered(synths::MSG_LFO_SPEED_LABEL),
                        speeds,
                        &names_in(labels::MSG_LFO_SPEED_NAMES, speeds),
                        &speed,
                    )
                    .with_shown_label(&shown_label(synths::MSG_LFO_SPEED_LABEL)),
                );
            }
            fields.push(rate);
            if !synced && speed == lfo_speed::AUDIO_SPEED {
                fields.push(
                    Field::toggle(
                        ids.at(Write::Item(spec::LFOS, number, spec::KEY)),
                        &numbered(synths::MSG_LFO_KEY_LABEL),
                        keyed,
                    )
                    .with_shown_label(&shown_label(synths::MSG_LFO_KEY_LABEL)),
                );
            }
            fields.push(
                Self::fade_in_field(ids, number, whole(&lfo(number, spec::FADE_IN)))
                    .with_shown_label(&shown_label(synths::MSG_LFO_FADE_IN_LABEL)),
            );
            fields.extend([chosen(
                ids.at(Write::Item(spec::LFOS, number, spec::RESTART)),
                &numbered(synths::MSG_LFO_RESTART_LABEL),
                LFO_RESTARTS,
                &names_in(labels::MSG_LFO_RESTART_NAMES, LFO_RESTARTS),
                &text(&lfo(number, spec::RESTART)),
            )
            .with_shown_label(&shown_label(synths::MSG_LFO_RESTART_LABEL))]);
            // The switch stands last, under the settings it turns on; each LFO starts on.
            fields.push(
                Field::toggle(
                    ids.at(Write::Item(spec::LFOS, number, spec::ON)),
                    &numbered(synths::MSG_LFO_ON_LABEL),
                    flag(&lfo(number, spec::ON)),
                )
                .with_shown_label(&shown_label(synths::MSG_LFO_ON_LABEL)),
            );
            let mut column = TabColumn::new(Some(&numbered(synths::MSG_LFO_LABEL)), fields);
            column.boxed = true;
            columns.push(column);
        }
        let mut tab = Tab::new(synths::MSG_LFOS_TAB, columns);
        tab.not_ready = not_ready;
        tab
    }
}
