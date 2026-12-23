// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's choices about one player of the subgenre's band: whether the player plays, its kind, its sound, the
//! Musician's touch settings a person sets over what its kind sets and, for the lead, how it doubles the last chorus;
//! each left out where the subgenre's, or the kind's, stands.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_model::objects::generators::musician;
use llamatron_model::objects::generators::musician::{
    ACCENTS, ACTIVITY, GIVES_WAY, LOOSENESS, LOUDNESS, NOTES, RANGE, TOUCH_SETTINGS,
};
use llamatron_model::objects::instrument::gm_sounds::{gm_families, gm_sound_choices};
use llamatron_model::objects::instrument::settings::{MAX_GM_SOUND, MIN_GM_SOUND};
use llamatron_strings::{labels, messages, synths};

use crate::band::{MemberType, PlayerRole};
use crate::band_choices::{BandMember, TouchSetting};
use crate::choices::{word_or_nothing, WizardChoicesContext};
use crate::constants::tabs::BAND_TAB;
use crate::constants::wizard::ChoiceWord;
use crate::last_chorus::LeadDouble;

/// Whether the player plays in the song.
pub static PLAYS: Setting<FlagKind> =
    Setting::optional(ChoiceWord::PLAYS, synths::MSG_PLAYS_LABEL, FlagKind);
/// The kind of player.
pub(crate) static TYPE: Setting<ChoiceKind<MemberType>> =
    Setting::optional(ChoiceWord::TYPE, labels::MSG_WIZARD_TYPE_LABEL, ChoiceKind::as_written());
/// The player's General MIDI sound, counted from 1.
pub static SOUND: Setting<WholeKind> = Setting::optional(
    ChoiceWord::SOUND,
    labels::MSG_WIZARD_SOUND_LABEL,
    WholeKind::between(MIN_GM_SOUND, MAX_GM_SOUND),
)
.drawn(ControlKind::SoundPicker);
/// How the lead doubles the last chorus's tune.
pub(crate) static DOUBLE: Setting<ChoiceKind<LeadDouble>> = Setting::optional(
    ChoiceWord::DOUBLE,
    labels::MSG_WIZARD_LAST_CHORUS_LABEL,
    ChoiceKind::as_written(),
);

/// A person's choices about one player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MemberChoices {
    settings: Settings,
}

impl HasSettings for MemberChoices {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<WizardChoicesContext<'a>> for MemberChoices {
    fn of(settings: Settings) -> MemberChoices {
        MemberChoices { settings }
    }

    /// A player's choices, as its panel on the Band tab shows them: the subgenre's where a person leaves them out, and
    /// the Musician's touch the player's type's, or where the type sets none, what the Musician plays.
    fn layout() -> ObjectLayout<MemberChoices, WizardChoicesContext<'a>> {
        let mut entries = player_entries();
        entries.extend(touch_entries());
        entries.push(
            ObjectSetting::of(&DOUBLE)
                .when_in(has_last_chorus)
                .inherited_from(InheritedFrom::Subgenre, |_, at| {
                    word_or_nothing(at.chart.subgenre_double(at.place))
                }),
        );
        ObjectLayout::column(BAND_TAB, entries)
    }
}

/// Whether the player plays, its type and its sound, each the subgenre's where left out.
fn player_entries<'a>() -> Vec<ObjectSetting<MemberChoices, WizardChoicesContext<'a>>> {
    vec![
        // Every player of the subgenre's band plays, until a person leaves one out.
        ObjectSetting::of(&PLAYS)
            .inherited_from(InheritedFrom::Subgenre, |_, _| PlainValue::Flag(true)),
        ObjectSetting::of(&TYPE).inherited_from(InheritedFrom::Subgenre, |_, at| {
            word_or_nothing(at.member().map(|member| member.style.player_type))
        }),
        ObjectSetting::of(&SOUND)
            .inherited_from(InheritedFrom::Subgenre, |_, at: &WizardChoicesContext<'a>| {
                at.member()
                    .map_or(PlainValue::Nothing, |member| PlainValue::Whole(member.style.sound))
            })
            .offering(|_, _| gm_sound_choices())
            .titled(messages::MSG_GM_SOUND_TITLE.to_string())
            .grouped(gm_families),
    ]
}

/// The Musician's touch, each the player's type's where left out, or where the type sets none, what the Musician
/// plays.
fn touch_entries<'a>() -> Vec<ObjectSetting<MemberChoices, WizardChoicesContext<'a>>> {
    vec![
        ObjectSetting::of(&ACTIVITY)
            .inherited_from(InheritedFrom::Type, |_, at| at.typed(ACTIVITY.id())),
        ObjectSetting::of(&LOUDNESS)
            .inherited_from(InheritedFrom::Type, |_, at| at.typed(LOUDNESS.id())),
        ObjectSetting::of(&LOOSENESS)
            .inherited_from(InheritedFrom::Type, |_, at| at.typed(LOOSENESS.id())),
        ObjectSetting::of(&GIVES_WAY)
            .inherited_from(InheritedFrom::Type, |_, at: &WizardChoicesContext<'_>| {
                at.typed(GIVES_WAY.id())
            })
            .unset_label(|_, at| at.instruments(GIVES_WAY.id())),
        ObjectSetting::of(&ACCENTS)
            .inherited_from(InheritedFrom::Type, |_, at| at.typed(ACCENTS.id())),
        ObjectSetting::of(&NOTES)
            .inherited_from(InheritedFrom::Type, |_, at: &WizardChoicesContext<'_>| {
                at.typed(NOTES.id())
            })
            .unset_label(|_, at| at.instruments(NOTES.id())),
        ObjectSetting::of(&RANGE).inherited_from(InheritedFrom::Type, |_, at| at.typed(RANGE.id())),
    ]
}

/// Whether the player is the lead of a song with a last chorus, which the lead may double.
fn has_last_chorus(_: &MemberChoices, at: &WizardChoicesContext<'_>) -> bool {
    let is_lead = at.member().is_some_and(|member| member.style.role == PlayerRole::LeadFills);
    is_lead && at.chart.subgenre_double(at.place).is_some()
}

impl WizardChoicesContext<'_> {
    /// The player of the band at the context's place, as the song plays it.
    fn member(&self) -> Option<&BandMember> {
        self.chart.band.get(self.place)
    }

    /// What the player's type sets a Musician's touch setting to; nothing where it sets none.
    fn typed(&self, setting: SettingId) -> PlainValue {
        let touch = self.member().map(|member| member.player_type.touch()).unwrap_or_default();
        let typed = touch.into_iter().find(|(each, _)| *each == setting);
        typed.map_or(PlainValue::Nothing, |(_, value)| value)
    }

    /// The text a setting the Musician takes from its instrument shows where neither a person nor the type sets it.
    fn instruments(&self, setting: SettingId) -> Option<String> {
        let is_left_to_instrument = self.typed(setting) == PlainValue::Nothing;
        is_left_to_instrument.then(|| musician::MSG_INSTRUMENT_CHOICE.to_string())
    }
}

impl MemberChoices {
    /// The Musician's touch settings a person set, each over what the type sets.
    pub(crate) fn touch(&self) -> Vec<TouchSetting> {
        let layout = <MemberChoices as HasLayout<WizardChoicesContext<'_>>>::layout();
        let set = |setting: &SettingId| {
            let own = layout.setting(*setting)?.value().own(self);
            (own != PlainValue::Nothing).then_some((*setting, own))
        };
        TOUCH_SETTINGS.iter().filter_map(set).collect()
    }
}
