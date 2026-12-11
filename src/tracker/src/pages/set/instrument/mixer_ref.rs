// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of the current song's mixers as the mixers page edits it: its Volume, Mute and Character drawn from its rows,
//! each stored through the mixer's object back into the song.

use llamatron_core::data::Data;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_synthesis::mixers::{MixerChannel, MixerPlace};

use crate::document::Document;
use crate::fields::row_facts::RowFacts;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{EditScope, SettingsTarget};

impl SettingsTarget for MixerPlace {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<MixerPlace>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        let mixer = document.song().mixer(*self);
        MixerChannel::row(setting)?.value.own(&mixer).into_data()
    }

    fn write_in(&self, edited: &mut EditScope<'_>, setting: SettingId, value: Option<Data>) {
        let (Some(row), Some(song)) = (MixerChannel::row(setting), edited.song()) else {
            return;
        };
        let mut mixer = song.mixer(*self);
        if row.value.store(&mut mixer, &PlainValue::of(value.as_ref())).is_ok() {
            song.set_mixer(*self, &mixer);
        }
    }

    fn exists(&self, _document: &Document) -> bool {
        true
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<RowFacts> {
        let mixer = document.song().mixer(*self);
        Some(RowFacts::of(&MixerChannel::row(setting)?, &mixer, &(), &mixer))
    }
}
