// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object standing as an item of one of a sound's lists, such as an effect block or a Mod Matrix route: read from the
//! item, written back to it as it holds its settings, and its rows standing where the sound holding it places them.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::setting_declaration::SettingId;

use super::SynthSound;

pub trait SoundListItem: HasSettings + PartialEq {
    /// Where its rows stand, such as what the sound's parts offer a route.
    type Context;

    /// The word of the sound's list it is an item of.
    const LIST: &'static str;

    /// The object an item holds, with what it holds in the item's order.
    fn of_item(item: &Data) -> Self;

    /// The row of one of its settings, for its page.
    fn row(setting: SettingId) -> Option<SettingRow<Self, Self::Context>>;

    /// Where its rows stand in a sound.
    fn context(sound: &SynthSound) -> Self::Context;

    /// The item as it holds its settings, in the order they were read and set.
    fn item_data(&self) -> Data {
        self.settings().to_data()
    }
}
