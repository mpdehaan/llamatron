// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An effect block of an instrument's or a mixer's sound moved onto another of its blocks: the two swap places, each
//! with its effect and settings, so that nothing is lost (3604 A), as one undo step.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_synthesis::constants::spec::EFFECTS;
use llamatron_synthesis::effects;
pub use llamatron_synthesis::effects::EFFECT_BLOCKS;
use llamatron_synthesis::synth::sound::block::{EffectBlock, EFFECT};

use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::sound_addresses::{SoundOwner, VoicePartRef, VoicePlace};
use crate::commands::dialog::Answer;
use crate::commands::operation::{Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::objects::instrument::sound::Sound;
use crate::pages::page_tab::{PageRow, PageTab};

/// An effect block, by its number from 1, moved onto the block whose number from 1 is the answer.
pub static MOVE_EFFECT_BLOCK: Operation = Operation::on_cell(move_effect_block);

/// The rows and the setting of the FX field at the head of an owner's effect block, by its number from 1.
pub fn head(owner: SoundOwner, number: usize) -> (RowsAddress, SettingId) {
    (RowsAddress::SoundItem { owner, list: EFFECTS, number }, EFFECT.id())
}

/// The effect block rows stand in, by its owner and its number from 1: the block's own rows (its FX and Bypass) or its
/// effect's; none for any other rows.
pub fn block_of(rows: &RowsAddress) -> Option<(&SoundOwner, usize)> {
    match rows {
        RowsAddress::SoundItem { owner, list: EFFECTS, number } => Some((owner, *number)),
        RowsAddress::VoicePart(VoicePartRef {
            owner,
            place: VoicePlace::Item { list: EFFECTS, number },
        }) => Some((owner, *number)),
        _ => None,
    }
}

/// The effect block whose FX field a setting of rows is, by its owner and its number from 1; none for any other field.
pub fn head_of(rows: &RowsAddress, setting: SettingId) -> Option<(&SoundOwner, usize)> {
    match rows {
        RowsAddress::SoundItem { owner, list: EFFECTS, number } if setting == EFFECT.id() => {
            Some((owner, *number))
        }
        _ => None,
    }
}

/// The effect block whose tile a tab is chosen on, by its owner and its number from 1: the one whose FX field heads the
/// tab; none for any other tab.
pub fn block_on_tile(tab: &PageTab) -> Option<(SoundOwner, usize)> {
    let first = tab.tile.as_ref().and(tab.columns.first())?.rows.first()?;
    let PageRow::Setting { rows, setting } = first else { return None };
    let address = rows.address();
    head_of(&address, *setting).map(|(owner, number)| (owner.clone(), number))
}

/// Whether an owner's effect block, by its number from 1, holds an effect that can be moved.
pub fn is_movable(scope: ReadScope<'_>, owner: &SoundOwner, number: usize) -> bool {
    let Some(sound) = owner.sound_in(scope) else { return false };
    let held = sound.synth().list_item::<EffectBlock>(number).get(&EFFECT);
    (1..=EFFECT_BLOCKS).contains(&number) && effects::entry(&held).is_some()
}

/// The block swapped with the block answered; nothing changed for a block onto itself or past the last, or one that
/// holds no effect; refused, nothing changed, where the owner refuses it.
fn move_effect_block(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Target::EffectBlock { owner, number }, Some(&Answer::Number(onto))) =
        (&request.target, request.answers.first())
    else {
        return Ok(Outcome::default());
    };
    let onto = usize::try_from(onto).unwrap_or_default();
    let is_movable = scope.read_scope().is_some_and(|read| is_movable(read, owner, *number));
    if onto == *number || !(1..=EFFECT_BLOCKS).contains(&onto) || !is_movable {
        return Ok(Outcome::default());
    }
    let swap = |sound: Sound| {
        let mut synth = sound.synth().clone();
        synth.swap_effect_blocks(*number, onto);
        Some(Ok(synth.to_data()))
    };
    owner.change_in(scope, swap)?;
    Ok(Outcome::default())
}
