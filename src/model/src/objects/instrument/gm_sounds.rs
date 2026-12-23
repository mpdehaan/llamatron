// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The General MIDI sounds as a picker offers them: each by its number and name, in their families.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::picker::{PickerGroup, PickerPage};
use llamatron_core::editing::plain::PlainValue;
use llamatron_strings::{fill, labels, named, synths};

use crate::objects::instrument::settings::{GM_FAMILY_SIZE, MAX_GM_SOUND, MIN_GM_SOUND};

/// A General MIDI sound's name, such as "Acoustic Grand Piano"; nothing for a number that is none's.
pub fn gm_sound_name(sound: i64) -> &'static str {
    labels::MSG_GM_SOUNDS.get((sound - MIN_GM_SOUND) as usize).copied().unwrap_or("")
}

/// A General MIDI sound as a page shows it, its number and its name, such as "1 Acoustic Grand Piano".
pub fn gm_sound_text(sound: i64) -> String {
    let words = [(fill::NUMBER, sound.into()), (fill::NAME, gm_sound_name(sound).into())];
    named(synths::MSG_GM_SOUND_SHOWN, &words)
}

/// Every General MIDI sound, in number order, each shown by its number and name.
pub fn gm_sound_choices() -> Vec<LabeledChoice> {
    let choice = |sound| LabeledChoice::of(PlainValue::Whole(sound), gm_sound_text(sound));
    (MIN_GM_SOUND..=MAX_GM_SOUND).map(choice).collect()
}

/// The sounds' families, such as the pianos, in one column, each its sounds by their numbers.
pub fn gm_families() -> Vec<PickerPage> {
    let family = |(place, heading): (usize, &&'static str)| {
        let first = place as i64 * GM_FAMILY_SIZE + MIN_GM_SOUND;
        let keys = (first..first + GM_FAMILY_SIZE).map(|sound| sound.to_string()).collect();
        PickerGroup { heading: Some(heading), keys }
    };
    let groups = labels::MSG_GM_FAMILIES.iter().enumerate().map(family).collect();
    vec![PickerPage { label: None, columns: vec![groups] }]
}
