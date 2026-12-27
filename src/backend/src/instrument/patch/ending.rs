// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How an instrument that the song no longer plays comes to silence.

use crate::constants::audio::STEREO;
use crate::instrument::patch::{BlockOutcome, Patch};

/// Whether the song plays an instrument, and how it ends once the song does not.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum PatchEnding {
    /// The song plays it.
    #[default]
    Played,
    /// Its notes and its effects' tail sound to their end.
    RingsOut,
    /// Its last sample on each side falls to nothing within one block, its effects asked for no more sound.
    FadesOut([f32; STEREO]),
}

impl Patch {
    /// End it, the song no longer playing it: what a plugin shapes fades out at once from what the plugin gave already,
    /// since another instrument may play that plugin from now on; anything else rings out, a sound that an effect
    /// holds turned down to nothing.
    pub(crate) fn end(&mut self) {
        if self.effects.has_outside_effect() {
            self.ending = PatchEnding::FadesOut(self.last_samples());
            return;
        }
        if self.effects.is_holding() {
            self.side_levels.turn_off();
        }
        self.ending = PatchEnding::RingsOut;
    }

    /// Whether it has ended and come to silence, asked once a block has been mixed.
    pub(crate) fn has_ended(&self) -> bool {
        match self.ending {
            PatchEnding::Played => false,
            PatchEnding::RingsOut => !self.is_busy(),
            PatchEnding::FadesOut(_) => true,
        }
    }

    /// The last sample of the last block it sounded in, on each side; nothing where that block was silent.
    fn last_samples(&self) -> [f32; STEREO] {
        let last = self.chunk.frames.checked_sub(1);
        let Some(last) = last.filter(|_| self.worked == BlockOutcome::Sounded) else {
            return [0.0; STEREO];
        };
        let left = self.buffer[last];
        [left, self.right.as_ref().map_or(left, |channel| channel.buffer[last])]
    }

    /// Fill its block with its last samples falling to nothing.
    pub(super) fn fade_out(&mut self, [left, right]: [f32; STEREO], frames: usize) {
        fall_from(left, &mut self.buffer[..frames]);
        if let Some(channel) = self.right.as_deref_mut() {
            fall_from(right, &mut channel.buffer[..frames]);
        }
    }
}

/// Fill a block with a level falling evenly to nothing at its last sample.
fn fall_from(level: f32, block: &mut [f32]) {
    let step = level / block.len().max(1) as f32;
    for (sample, left) in block.iter_mut().rev().zip(0_u16..) {
        *sample = step * f32::from(left);
    }
}
