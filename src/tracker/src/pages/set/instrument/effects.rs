// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab, and the effect blocks of a mixer: a box for each block, its effect's choice above the columns its
//! effect's object describes, whose owner's sound, an instrument's or a mixer's, holds the block.

use llamatron_backend::mixers::MIXER_EFFECT_BLOCKS;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec::EFFECTS;
use llamatron_synthesis::effects;
use llamatron_synthesis::effects::EFFECT_BLOCKS;
use llamatron_synthesis::synth::sound::block::{EffectBlock, BYPASS, EFFECT};

use super::mixer_ref::MixerRef;
use super::reset::ResetTarget;
use super::voice_part_settings::{SoundItemRef, SoundOwner, VoicePartRef, VoicePlace};
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

/// The effect blocks of a sound to draw: the sound, whose they are, and how many blocks it has.
struct EffectBoxes<'a> {
    app: &'a App,
    owner: SoundOwner,
    sound: &'a Sound,
    blocks: usize,
}

impl InstrumentEditor {
    pub(super) fn effects_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let owner = SoundOwner::Instrument(self.name.clone());
        let boxes = EffectBoxes { app, owner, sound, blocks: EFFECT_BLOCKS as usize };
        FieldTab::new(synths::MSG_FX_TAB, Self::effect_columns(&boxes, wiring))
    }

    /// The boxes of a mixer's effect blocks, drawn as an instrument's are, written into the mixer.
    pub(in crate::pages::set) fn mixer_effect_columns(
        app: &App,
        mixer: MixerRef,
        sound: &Sound,
        wiring: &mut Wiring,
    ) -> Vec<TabColumn> {
        let owner = SoundOwner::Mixer(mixer);
        let boxes = EffectBoxes { app, owner, sound, blocks: MIXER_EFFECT_BLOCKS };
        Self::effect_columns(&boxes, wiring)
    }

    /// The boxes of a sound's effect blocks, one for each, each with the columns of its effect's object inside it.
    fn effect_columns(boxes: &EffectBoxes<'_>, wiring: &mut Wiring) -> Vec<TabColumn> {
        let mut columns = Vec::new();
        for number in 1..=boxes.blocks {
            columns.extend(Self::effect_box(boxes, number, wiring));
        }
        columns
    }

    /// The columns of one effect block: its effect's choice, then its effect's settings with its Bypass under them in
    /// a box, and the effect's further columns joined beside it.
    fn effect_box(boxes: &EffectBoxes<'_>, number: usize, wiring: &mut Wiring) -> Vec<TabColumn> {
        let block = SoundItemRef::<EffectBlock>::new(boxes.owner.clone(), number, boxes.sound);
        let context = TargetContext { app: boxes.app, target: &block };
        let reset = Some(ResetTarget::Slot(EFFECTS, number));
        let block_field = |setting: SettingId, wiring: &Wiring| {
            wiring.with_reset(reset, setting_field(setting, &context))
        };
        let mut fields = vec![block_field(EFFECT.id(), wiring)];
        let mut further = Vec::new();
        let mut first_heading = None;
        let held = boxes.sound.synth().list_item::<EffectBlock>(number).get(&EFFECT);
        if effects::entry(&held).is_some() {
            let place = VoicePlace::Item { list: EFFECTS, number };
            let target = VoicePartRef { owner: boxes.owner.clone(), place };
            let mut own = Self::object_columns(boxes.app, wiring, &target);
            let beside = own.split_off(own.len().min(1));
            if let Some(first) = own.pop() {
                first_heading = first.heading.clone();
                fields.extend(first.fields);
            }
            let lowered = usize::from(first_heading.is_some());
            further = beside
                .into_iter()
                .map(|column| lowered_by(joined(boxed(column)), lowered))
                .collect();
            fields.push(block_field(BYPASS.id(), wiring).with_gap_above());
        }
        let mut first = boxed(TabColumn::new(first_heading.as_deref(), fields));
        // The effect's choice stands above the heading of its first column of settings.
        first.fields_above_heading = 1;
        let mut columns = vec![first];
        columns.extend(further);
        columns
    }
}

fn boxed(mut column: TabColumn) -> TabColumn {
    column.boxed = true;
    column
}

/// A column joined to the box before it.
fn joined(mut column: TabColumn) -> TabColumn {
    column.joined = true;
    column
}

/// A column started some blank lines lower, so that its heading stands beside the first column's.
fn lowered_by(mut column: TabColumn, lines: usize) -> TabColumn {
    column.blank_lines_above = lines;
    column
}
