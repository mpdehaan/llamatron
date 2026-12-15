// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reset part as an operation: what it puts back as its type starts, the part of a sound a field belongs to, by what
//! the field's rows change, named as the question before it names it.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{messages, named, synths};
use llamatron_synthesis::constants::spec::{self, EFFECT, EFFECTS, KIT_VOICES, LFOS, OSCILLATORS};
use llamatron_synthesis::effects::text::MSG_EFFECT_BLOCK_LABEL;
use llamatron_synthesis::synth::sound::{part_type_setting, settings, VOICE_PARTS};
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::sound_addresses::{kit_of, plays_a_kit, voice_name, SoundOwner, VoicePlace};
use crate::commands::operation::{Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::commands::prompt::Prompt;
use crate::objects::instrument::sound::Sound;
use crate::objects::setlist::shown::named_in;

/// Reset part: asked first, naming the part, then the part put back as its type starts.
pub static RESET_PART: Operation =
    Operation::new(ActionTitle::RESET_PART, reset_prompt, apply_reset);

/// What a reset puts back: a part of the voice in a slot of its own, a kit's voice, or an item of one of the sound's
/// lists. Voices and items are counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResetTarget {
    Part(&'static str),
    Voice(usize),
    Slot(&'static str, usize),
}

impl ResetTarget {
    /// The part a field of one of the sound's settings belongs to, its tab showing the setting beside it: a part's
    /// type, Volume the Amp's, Voices the oscillators', and each envelope's connection.
    pub fn of_sound(setting: SettingId) -> Option<ResetTarget> {
        let typed = VOICE_PARTS.into_iter().find(|part| part_type_setting(part) == Some(setting));
        let beside = settings_beside().into_iter().find(|(each, _)| *each == setting);
        beside.map(|(_, part)| part).or(typed).map(ResetTarget::Part)
    }

    /// The part in a place of the voice.
    pub fn of_place(place: VoicePlace) -> ResetTarget {
        match place {
            VoicePlace::Part(part) => ResetTarget::Part(part),
            VoicePlace::Item { list, number } => ResetTarget::Slot(list, number),
            VoicePlace::KitVoice { number } => ResetTarget::Voice(number),
        }
    }

    /// Whether a sound offers its reset: a kit's oscillators are its voices, each reset of its own.
    pub fn is_offered(self, is_kit: bool) -> bool {
        !(is_kit && self == ResetTarget::Part(OSCILLATORS))
    }

    /// What the question before the reset calls it.
    fn name(self, sound: &Sound) -> String {
        match self {
            ResetTarget::Part(part) => named_in(MSG_PART_HEADINGS, part),
            ResetTarget::Voice(number) => voice_name(sound, number).unwrap_or_default(),
            ResetTarget::Slot(list, number) => {
                let template = match list {
                    EFFECTS => MSG_EFFECT_BLOCK_LABEL,
                    LFOS => synths::MSG_LFO_LABEL,
                    _ => synths::MSG_SLOT_HEADING,
                };
                named(template, &[(fill::NUMBER, number.into())])
            }
        }
    }

    /// The sound with the part put back as its type starts.
    pub fn reset(self, sound: &Sound) -> Data {
        match self {
            ResetTarget::Part(part) => {
                let mut changed = sound.with_part_reset(part);
                if let Some(setting) = setting_beside(part) {
                    changed.remove(setting);
                }
                changed
            }
            ResetTarget::Voice(number) => {
                let mut kit = kit_of(sound);
                kit.reset_voice(number);
                sound.with_part_value(OSCILLATORS, KIT_VOICES, kit.voices_data())
            }
            ResetTarget::Slot(list, number) => {
                let type_key = match list {
                    EFFECTS => EFFECT,
                    _ => spec::TYPE,
                };
                sound.with_item_reset(list, number, type_key)
            }
        }
    }
}

/// A part of an owner's sound that a reset puts back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundReset {
    pub owner: SoundOwner,
    pub target: ResetTarget,
}

impl SoundReset {
    /// The reset where the owner's sound offers it; none for a kit's oscillators or an owner the set does not hold.
    pub fn offered(self, scope: ReadScope<'_>) -> Option<SoundReset> {
        let sound = self.owner.sound_in(scope)?;
        self.target.is_offered(plays_a_kit(&sound)).then_some(self)
    }

    /// What the question before the reset calls the part.
    pub fn name(&self, scope: ReadScope<'_>) -> String {
        self.owner.sound_in(scope).map(|sound| self.target.name(&sound)).unwrap_or_default()
    }

    /// Puts the part back in the set being edited, or says why the owner refused it.
    fn reset_in(&self, edited: &mut EditScope<'_>) -> Result<(), String> {
        self.owner.change_in(edited, |sound| Some(Ok(self.target.reset(&sound))))
    }
}

/// The part a request puts back.
fn reset(request: &Request) -> Option<&SoundReset> {
    match &request.target {
        Target::Reset(reset) => Some(reset),
        _ => None,
    }
}

/// Asked once, naming the part.
fn reset_prompt(scope: ReadScope<'_>, request: &Request) -> Result<Option<Prompt>, Refused> {
    let Some(reset) = reset(request).filter(|_| request.answers.is_empty()) else {
        return Ok(None);
    };
    let what = reset.name(scope);
    Ok(Some(Prompt::confirm(named(messages::MSG_RESET_QUESTION, &[(fill::WHAT, what.into())]))))
}

/// The part put back as its type starts, the cursor on a kit's voice following its name; refused, nothing changed,
/// where the owner refuses it.
fn apply_reset(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(reset) = reset(request) else { return Ok(Outcome::default()) };
    reset.reset_in(scope).map_err(Refused::said)?;
    Ok(match reset.target {
        ResetTarget::Voice(number) => Outcome::at(FocusAfter::Voice(number)),
        _ => Outcome::default(),
    })
}

/// The settings that a part's tab shows and the sound stores beside the part, each with its part.
fn settings_beside() -> Vec<(SettingId, &'static str)> {
    vec![
        (settings::VOLUME.id(), spec::AMP),
        (settings::VOICES.id(), OSCILLATORS),
        (settings::DISCONNECT_AMP.id(), spec::ENV1),
        (settings::DISCONNECT_FILTER.id(), spec::ENV2),
    ]
}

/// The setting that a part's tab shows and the sound stores beside the part, by its word.
fn setting_beside(part: &str) -> Option<&'static str> {
    let beside = settings_beside().into_iter().find(|(_, each)| *each == part);
    beside.map(|(setting, _)| setting.name())
}
