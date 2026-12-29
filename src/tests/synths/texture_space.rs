// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Texture Space, played as playback writes its sound: every setting changes the sound.

use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, EFFECT, EFFECTS};
use llamatron_synthesis::effects::texture_space::constants as space;
use llamatron_synthesis::synth::sound::editor;
use llamatron_tests::sounds::{list, moved, shown_rows};

use crate::synths::testing::{differs, instrument, played, sound, text, whole};
use crate::synths::tried::FULL_MIX;

/// Texture Space's block with the settings given, at full Mix.
fn space_block(settings: &[(&str, Data)]) -> Data {
    let mut block = vec![(EFFECT, text(space::NAME)), (spec::MIX, whole(FULL_MIX))];
    block.extend(settings.iter().cloned());
    sound(&block)
}

/// An instrument playing its note through a block in its first place.
fn through(block: Data) -> Instrument {
    instrument(sound(&[(EFFECTS, list(vec![block]))]))
}

/// The settings a setting is tried among, where alone it changes nothing: the Interval with Shimmer at full, and Sync
/// with each Decay on its swell side.
fn settings_needed(setting: &str) -> Vec<(&'static str, Data)> {
    let full = 100;
    let (free_swell, synced_swell) = (-1000, -4);
    match setting {
        space::INTERVAL => vec![(space::SHIMMER, whole(full))],
        space::SYNC | space::SYNCED_DECAY => {
            vec![(space::DECAY, whole(free_swell)), (space::SYNCED_DECAY, whole(synced_swell))]
        }
        _ => Vec::new(),
    }
}

/// Every setting Texture Space's tab shows, with Sync off and on, moved across its range, changes the sound.
#[test]
fn every_texture_space_setting_changes_the_sound() {
    let editor = editor(EFFECTS, space::NAME).expect("Texture Space has an object");
    let mut unheard = Vec::new();
    for synced in [false, true] {
        let shown = space_block(&[(space::SYNC, Data::Bool(synced))]);
        for row in shown_rows(&editor, &shown) {
            let Some(setting) = row.facts.setting else {
                continue;
            };
            let mut settings = settings_needed(setting);
            settings.push((space::SYNC, Data::Bool(synced)));
            let block = space_block(&settings);
            let playings: Vec<Vec<f32>> = moved(&row.facts)
                .into_iter()
                .filter_map(|value| (editor.store)(&block, &Data::Null, row.key, &value).ok())
                .map(|mut changed| {
                    // The object's data contains its settings; the block names its effect.
                    changed.set(EFFECT, text(space::NAME));
                    played(&through(changed))
                })
                .collect();
            if !playings.iter().skip(1).any(|playing| differs(&playings[0], playing)) {
                unheard.push(setting);
            }
        }
    }
    assert!(unheard.is_empty(), "these settings change nothing: {unheard:?}");
}
