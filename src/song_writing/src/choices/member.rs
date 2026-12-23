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
use llamatron_model::objects::generators::musician::{
    ACCENTS, ACTIVITY, GIVES_WAY, LOOSENESS, LOUDNESS, NOTES, RANGE, TOUCH_SETTINGS,
};
use llamatron_model::objects::instrument::gm_sounds::{gm_families, gm_sound_choices};
use llamatron_model::objects::instrument::settings::{MAX_GM_SOUND, MIN_GM_SOUND};
use llamatron_strings::{labels, messages, synths};

use crate::band::{MemberType, PlayerRole};
use crate::band_choices::{touch_value, BandMember, TouchSetting};
use crate::choices::trait_choice::TraitChoices;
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
    traits: TraitChoices,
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
        MemberChoices { settings, traits: TraitChoices::default() }
    }

    /// A player's choices, as its panel on the Band tab shows them, those a person changes least under More: the
    /// subgenre's where a person leaves them out, and the Musician's touch the player's type's, or where the type sets
    /// none, the subgenre's, else what a Musician plays.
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
        let first = vec![PLAYS.id(), TYPE.id(), SOUND.id(), ACTIVITY.id(), LOUDNESS.id()];
        let more = vec![LOOSENESS.id(), GIVES_WAY.id(), ACCENTS.id(), NOTES.id(), RANGE.id()];
        let columns =
            vec![(None, first), (None, vec![DOUBLE.id()]), (Some(labels::MSG_MORE_HEADING), more)];
        ObjectLayout::filed(entries).tab(BAND_TAB, columns)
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

/// The Musician's touch, each the player's type's where left out, or where the type sets none, the subgenre's where it
/// states one, else what a Musician plays.
fn touch_entries<'a>() -> Vec<ObjectSetting<MemberChoices, WizardChoicesContext<'a>>> {
    vec![
        ObjectSetting::of(&ACTIVITY)
            .inherited_from(InheritedFrom::Type, |_, at| at.typed(ACTIVITY.id())),
        ObjectSetting::of(&LOUDNESS)
            .inherited_from(InheritedFrom::Type, |_, at| at.typed(LOUDNESS.id())),
        ObjectSetting::of(&LOOSENESS)
            .inherited_from(InheritedFrom::Type, |_, at| at.typed(LOOSENESS.id())),
        ObjectSetting::of(&GIVES_WAY)
            .inherited_from(InheritedFrom::Type, |_, at: &WizardChoicesContext<'a>| {
                at.typed(GIVES_WAY.id())
            })
            .inherited_from(InheritedFrom::Subgenre, |_, at| at.stated(GIVES_WAY.id())),
        ObjectSetting::of(&ACCENTS)
            .inherited_from(InheritedFrom::Type, |_, at| at.typed(ACCENTS.id())),
        ObjectSetting::of(&NOTES)
            .inherited_from(InheritedFrom::Type, |_, at: &WizardChoicesContext<'a>| {
                at.typed(NOTES.id())
            })
            .inherited_from(InheritedFrom::Subgenre, |_, at| at.stated(NOTES.id())),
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
        self.member()
            .map_or(PlainValue::Nothing, |member| touch_value(&member.player_type.touch(), setting))
    }

    /// What the subgenre states a Musician's touch setting to be for the player; nothing where it states none.
    fn stated(&self, setting: SettingId) -> PlainValue {
        self.member()
            .map_or(PlainValue::Nothing, |member| touch_value(&member.style.touch(), setting))
    }
}

impl MemberChoices {
    /// The choices for the player's rows of traits.
    pub(crate) fn traits(&self) -> &TraitChoices {
        &self.traits
    }

    pub(crate) fn traits_mut(&mut self) -> &mut TraitChoices {
        &mut self.traits
    }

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
