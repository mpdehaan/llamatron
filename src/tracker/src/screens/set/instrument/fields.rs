// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields every tab is built from: a part's type, its settings by their kinds, and the voices.

use super::*;

impl InstrumentEditor {
    pub(super) fn type_field(sound: &Sound, part: &'static str, ids: &mut Ids) -> Field {
        let label = part_label(part, synths::MSG_PART_TYPE_LABEL);
        let types = listed_types(part);
        let kinds: Vec<&str> = types.iter().map(|(kind, _)| *kind).collect();
        let names: Vec<String> = types.into_iter().map(|(_, name)| name).collect();
        chosen(
            ids.at(Write::PartType(part)),
            &label,
            &kinds,
            &names,
            &sound.part_type(part),
        )
        .with_shown_label(synths::MSG_PART_TYPE_LABEL)
    }

    pub(super) fn setting_fields(sound: &Sound, part: &'static str, ids: &mut Ids) -> Vec<Field> {
        let kind = sound.part_type(part);
        let settings: &[&str] = TYPE_SETTINGS
            .iter()
            .find(|(found, _)| *found == kind)
            .map_or(&[], |(_, settings)| settings);
        // A modded setting shows only with the part's Circuit set to Modded.
        let modded = sound.part_value(part, CIRCUIT).as_str() == Some(MODDED);
        settings
            .iter()
            .filter(|name| {
                modded || !crate::tables::sounds::MODDED_SETTINGS.contains(&(kind.as_str(), **name))
            })
            .filter(|name| Self::acts_with(sound, part, name))
            .map(|name| Self::setting_field(sound, part, &kind, name, ids))
            .collect()
    }

    /// Whether a setting acts with the part's other settings as they stand: a vactrol's or a gate's Trigger time only
    /// with its Trigger lighting it by a flash, and a gate's Ping time only with a Ping in its Signal.
    pub(super) fn acts_with(sound: &Sound, part: &str, name: &str) -> bool {
        let chosen = |setting: &str| sound.part_value(part, setting).as_str().map(str::to_string);
        match name {
            spec::TRIGGER_TIME => chosen(spec::TRIGGER).as_deref() == Some(spec::TRIGGER),
            spec::PING_TIME => chosen(spec::SIGNAL).as_deref() != Some(spec::OSCILLATOR),
            _ => true,
        }
    }

    pub(super) fn setting_field(
        sound: &Sound,
        part: &'static str,
        kind: &str,
        name: &'static str,
        ids: &mut Ids,
    ) -> Field {
        let value = sound.part_value(part, name);
        let shown_label = named_in(labels::MSG_PART_SETTING_NAMES, name);
        let label = part_label(part, &shown_label);
        if name == ARPEGGIO {
            return arpeggio_field(ids.at(Write::Part(part, ARPEGGIO)), &value);
        }
        let how = TYPE_SETTING_KINDS
            .iter()
            .find(|(found, setting, _)| *found == kind && *setting == name)
            .map(|(.., how)| *how)
            .or_else(|| {
                SETTING_KINDS
                    .iter()
                    .find(|(found, _)| *found == name)
                    .map(|(_, how)| *how)
            })
            .unwrap_or(SettingKind::Toggle);
        let strides = match how {
            SettingKind::Gauge {
                what: spec::MILLISECONDS,
                ..
            } => Some(TIME_STRIDES),
            SettingKind::Gauge {
                what: spec::HERTZ, ..
            } => Some(HERTZ_STRIDES),
            _ => None,
        };
        let id = ids.at_gauge(Write::Part(part, name), strides.unwrap_or(STEPS_OF_ONE));
        let field = match how {
            SettingKind::Choice { choices, names } => {
                let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
                chosen(id, &label, choices, &names, &text(&value))
            }
            SettingKind::Toggle => Field::toggle(id, &label, flag(&value)),
            SettingKind::Number {
                lowest,
                highest,
                unit,
                zero,
            } => {
                // A number with ends is a horizontal gauge, stepped and typed (UX.md, "Settings pages").
                let number = whole(&value);
                let value_shown = match zero {
                    Some(zero) if number == 0 => zero.to_string(),
                    _ => named(unit, &[(fill::NUMBER, number.into())]),
                };
                bounded_gauge(id, &label, number, (lowest, highest), &value_shown)
            }
            SettingKind::SidTime { times, .. } => {
                let rate = whole(&value);
                let milliseconds = SID_ATTACK_MS.get(rate as usize).copied().unwrap_or(0) * times;
                let shown = named(
                    synths::MSG_SID_RATE_SHOWN,
                    &[
                        (fill::NUMBER, rate.into()),
                        (fill::MILLISECONDS, milliseconds.into()),
                    ],
                );
                Field::number(
                    id,
                    &label,
                    Some(rate),
                    Some(0),
                    Some(MAX_SID_RATE),
                    0,
                    Some(shown),
                )
            }
            SettingKind::Gauge {
                lowest,
                highest,
                what,
            } => {
                let (shown, scale) = match what {
                    spec::MILLISECONDS => (synths::MSG_MILLISECONDS_SHOWN, (true, 1)),
                    spec::TENTHS => (synths::MSG_TENTH_MILLISECONDS_SHOWN, (true, TENTHS)),
                    spec::TENTH_CENTS => (synths::MSG_TENTH_CENTS_SHOWN, (false, TENTHS)),
                    spec::HERTZ => (synths::MSG_HERTZ_SHOWN, (true, 1)),
                    _ => (synths::MSG_SOUND_PERCENT_SHOWN, (false, 1)),
                };
                gauge(
                    id,
                    &label,
                    whole(&value),
                    (lowest, highest),
                    GAUGE_CELLS,
                    shown,
                    scale,
                )
            }
        };
        field.with_shown_label(&shown_label)
    }

    pub(super) fn voice_fields(sound: &Sound, ids: &mut Ids) -> Vec<Field> {
        let sharing = text(&sound.value(spec::FILTER_SHARING));
        let mut fields = vec![
            Field::toggle(
                ids.at(Write::Sound(spec::GLIDES)),
                synths::MSG_GLIDE_LABEL,
                glides_on(sound),
            ),
            gauge(
                ids.at_gauge(Write::Sound(spec::GLIDE), TIME_STRIDES),
                synths::MSG_GLIDE_TIME_LABEL,
                whole(&sound.value(spec::GLIDE)),
                (0, MAX_GLIDE_MS),
                GAUGE_CELLS,
                synths::MSG_MILLISECONDS_SHOWN,
                (true, 1),
            ),
            chosen(
                ids.at(Write::Sound(spec::FILTER_SHARING)),
                synths::MSG_FILTER_SHARING_LABEL,
                FILTER_SHARINGS,
                &names_in(labels::MSG_FILTER_SHARING_NAMES, FILTER_SHARINGS),
                &sharing,
            ),
        ];
        // A note's own filter or a shared one differ only while two notes sound at once, which one voice never does.
        if whole(&sound.value(spec::VOICES)) <= 1 {
            fields.retain(|field| field.label != synths::MSG_FILTER_SHARING_LABEL);
        }
        fields
    }

    /// Voices, how many notes sound at once, beside the oscillators that play them, from 1 to 8, the Type's own unless
    /// set; none for a drum, whose hits are its own.
    pub(super) fn voices_field(sound: &Sound, ids: &mut Ids) -> Option<Field> {
        if sound.part_type(spec::OSCILLATORS) == spec::DRUM {
            return None;
        }
        Some(Field::number(
            ids.at(Write::Sound(spec::VOICES)),
            synths::MSG_VOICES_LABEL,
            Some(whole(&sound.value(spec::VOICES))),
            Some(1),
            Some(MAX_VOICES),
            1,
            None,
        ))
    }
}
