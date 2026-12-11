// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's choices about one player of the subgenre's band: whether the player plays, its kind, its sound and, for
//! the lead, how it doubles the last chorus, each left out where the subgenre's stands; and the Musician's settings a
//! person set over what its kind sets.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_model::schema::tables::limits::{MAX_GM_SOUND, MIN_GM_SOUND};
use llamatron_strings::{labels, synths};

use crate::band::MemberType;
use crate::band_choices::TouchSetting;
use crate::constants::wizard::ChoiceWord;
use crate::last_chorus::LeadDouble;

/// Whether the player plays in the song.
pub static PLAYS: SettingDeclaration<FlagKind> =
    SettingDeclaration::optional(ChoiceWord::PLAYS, synths::MSG_PLAYS_LABEL, FlagKind);
/// The kind of player.
pub static TYPE: SettingDeclaration<ChoiceKind<MemberType>> = SettingDeclaration::optional(
    ChoiceWord::TYPE,
    labels::MSG_WIZARD_TYPE_LABEL,
    ChoiceKind::as_written(),
);
/// The player's General MIDI sound, counted from 1.
pub static SOUND: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    ChoiceWord::SOUND,
    labels::MSG_WIZARD_SOUND_LABEL,
    WholeKind::between(MIN_GM_SOUND, MAX_GM_SOUND),
);
/// How the lead doubles the last chorus's tune.
pub static DOUBLE: SettingDeclaration<ChoiceKind<LeadDouble>> = SettingDeclaration::optional(
    ChoiceWord::DOUBLE,
    labels::MSG_WIZARD_LAST_CHORUS_LABEL,
    ChoiceKind::as_written(),
);

/// A person's choices about one player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MemberChoices {
    settings: Settings,
    /// The Musician's settings a person set, each over what the type sets.
    touch: Vec<TouchSetting>,
}

impl HasSettings for MemberChoices {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl MemberChoices {
    /// The Musician's settings a person set.
    pub fn touch(&self) -> &[TouchSetting] {
        &self.touch
    }

    /// The touch setting a person set, by the setting's id.
    pub fn touch_of(&self, setting: SettingId) -> Option<&PlainValue> {
        self.touch.iter().find(|(each, _)| *each == setting).map(|(_, value)| value)
    }

    /// The choice with one touch setting set, or given back to the type with None.
    pub fn set_touch(&mut self, setting: SettingId, value: Option<PlainValue>) {
        self.touch.retain(|(each, _)| *each != setting);
        if let Some(value) = value {
            self.touch.push((setting, value));
        }
    }
}
