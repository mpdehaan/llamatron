// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes General MIDI sounds as text, alone and in their families.

use llamatron_model::schema::tables::limits::MIN_GM_SOUND;
use llamatron_names::fill;
use llamatron_strings::{labels, named, synths};

pub(crate) fn sound_families() -> Vec<(String, Vec<(String, usize)>)> {
    use llamatron_model::schema::tables::limits::GM_FAMILY_SIZE;
    labels::MSG_GM_FAMILIES
        .iter()
        .enumerate()
        .map(|(place, family)| {
            let first = place as i64 * GM_FAMILY_SIZE + MIN_GM_SOUND;
            let sounds = (first..first + GM_FAMILY_SIZE)
                .map(|sound| {
                    let name = labels::MSG_GM_SOUNDS
                        .get((sound - MIN_GM_SOUND) as usize)
                        .copied()
                        .unwrap_or("");
                    (
                        named(
                            synths::MSG_GM_SOUND_SHOWN,
                            &[(fill::NUMBER, sound.into()), (fill::NAME, name.into())],
                        ),
                        sound as usize,
                    )
                })
                .collect();
            (family.to_string(), sounds)
        })
        .collect()
}

pub(crate) fn gm_sound_text(sound: i64) -> String {
    let name = labels::MSG_GM_SOUNDS
        .get((sound - MIN_GM_SOUND) as usize)
        .copied()
        .unwrap_or("");
    named(
        synths::MSG_GM_SOUND_SHOWN,
        &[(fill::NUMBER, sound.into()), (fill::NAME, name.into())],
    )
}
