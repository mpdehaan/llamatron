// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Texture Space, played as playback writes its sound: every setting changes the sound.

use libtest_mimic::Trial;
use llamatron_core::data::Data;
use llamatron_core::editing::edited::{RowIndex, SavedObjectAccess};
use llamatron_core::editing::plain::PlainValue;
use llamatron_synthesis::constants::spec::{self, EFFECT, EFFECTS};
use llamatron_synthesis::effects::texture_space::constants as space;
use llamatron_synthesis::synth::sound::editor;
use llamatron_tests_sound::item_test::test_of_each;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::sounds::{list, moved, shown_rows};
use llamatron_tests_sound::synth_playing::{differs, instrument, played, sound, text, whole};
use llamatron_tests_sound::tried_settings::FULL_MIX;

/// The tests of this file, one for each setting shown.
pub(super) fn tests() -> Vec<Trial> {
    test_of_each(
        ShownSetting::every(),
        ShownSetting::name,
        every_texture_space_setting_changes_the_sound,
    )
}

/// Texture Space's block with the settings given, at full Mix.
fn space_block(settings: &[(&str, Data)]) -> Data {
    let mut block = vec![(EFFECT, text(space::NAME)), (spec::MIX, whole(FULL_MIX))];
    block.extend(settings.iter().cloned());
    sound(&block)
}

/// An instrument playing its note through a block in its first place.
fn through(block: Data) -> PlayedInstrument {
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

/// The object that edits Texture Space's settings.
fn space_editor() -> SavedObjectAccess {
    editor(EFFECTS, space::NAME).expect("Texture Space has an object")
}

/// A setting that Texture Space's tab shows, its row there, the values that the row is moved to, and Sync as it is off
/// or on.
struct ShownSetting {
    setting: &'static str,
    row: RowIndex,
    moved_to: Vec<PlainValue>,
    synced: Data,
}

impl ShownSetting {
    /// Every setting shown with Sync off, then every one shown with it on.
    fn every() -> Vec<ShownSetting> {
        let shown_with = |synced: Data| {
            let shown = space_block(&[(space::SYNC, synced.clone())]);
            shown_rows(&space_editor(), &shown).into_iter().filter_map(move |row| {
                let setting = row.facts.setting?;
                let moved_to = moved(&row.facts);
                Some(ShownSetting { setting, row: row.key, moved_to, synced: synced.clone() })
            })
        };
        [Data::Bool(false), Data::Bool(true)].into_iter().flat_map(shown_with).collect()
    }

    /// The setting, marked where Sync is on.
    fn name(&self) -> String {
        let mark = if self.synced == Data::Bool(true) { " synced" } else { "" };
        format!("{}{mark}", self.setting)
    }
}

/// Every setting Texture Space's tab shows, with Sync off and on, moved across its range, changes the sound.
fn every_texture_space_setting_changes_the_sound(shown: &ShownSetting) {
    let mut settings = settings_needed(shown.setting);
    settings.push((space::SYNC, shown.synced.clone()));
    let (editor, block) = (space_editor(), space_block(&settings));
    let playings: Vec<Vec<f32>> = shown
        .moved_to
        .iter()
        .filter_map(|value| (editor.store)(&block, &Data::Null, shown.row, value).ok())
        .map(|mut changed| {
            // The object's data contains its settings; the block names its effect.
            changed.set(EFFECT, text(space::NAME));
            played(&through(changed))
        })
        .collect();
    let changes_sound = playings.iter().skip(1).any(|playing| differs(&playings[0], playing));
    assert!(changes_sound, "the setting changes nothing");
}
