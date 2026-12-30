// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the drawing of a note or of a kit's hit tells of its settings: how loud it plays, how often, how many times, and
//! which of its settings are marked on it.

use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_midi::MAX_VELOCITY;

use crate::file::constants::file_format::{
    PatternRowWords, DRAW_NOTE_ROWS, DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS,
};
use crate::objects::pattern::kit_hits::KitHit;
use crate::objects::pattern::notes::value;
use crate::objects::pattern::roll::Roll;
use crate::objects::pattern::rows::{DEFAULT_PROBABILITY, DEFAULT_RATCHET, DEFAULT_RATCHET_OFFSET};
use crate::objects::pattern::Pattern;

/// The settings of a note or a hit that its drawing tells: the velocity it plays at, the chance in percent that it
/// plays, how many times it repeats within its length and how far each repeat moves along the scale, and whether it is
/// accented, switches its instrument's keys and uses a Draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteSettings {
    pub velocity: i64,
    pub probability: i64,
    pub ratchet: i64,
    pub ratchet_offset: i64,
    pub is_accented: bool,
    pub switches_keys: bool,
    pub uses_draw: bool,
}

/// Whether a step adds, subtracts or resets a Draw.
fn uses_draw(pattern: &Pattern, step: usize) -> bool {
    let rows = [DRAW_NOTE_ROWS, DRAW_VELOCITY_ROWS, DRAW_RESET_ROWS];
    rows.iter()
        .flat_map(|rows| rows.iter())
        .any(|(_, row)| value(pattern, row, step).is_some_and(Data::is_truthy))
}

impl NoteSettings {
    /// How loud the note plays, from 0 to 1, the loudest velocity.
    pub fn loudness(&self) -> Rational {
        let velocity = self.velocity.clamp(0, MAX_VELOCITY);
        Rational::new(velocity.into(), MAX_VELOCITY.into())
    }

    /// The settings of the note that starts on a step, playing at a velocity where it has none of its own.
    pub fn from_step(roll: &Roll<'_>, step: usize, default_velocity: i64) -> NoteSettings {
        let number = |row| value(roll.pattern, row, step).and_then(Data::as_i64);
        NoteSettings {
            velocity: number(PatternRowWords::VELOCITY).unwrap_or(default_velocity),
            probability: number(PatternRowWords::PROBABILITY).unwrap_or(DEFAULT_PROBABILITY),
            ratchet: number(PatternRowWords::RATCHET).unwrap_or(DEFAULT_RATCHET),
            ratchet_offset: number(PatternRowWords::RATCHET_OFFSET)
                .unwrap_or(DEFAULT_RATCHET_OFFSET),
            is_accented: value(roll.pattern, PatternRowWords::ACCENT, step)
                .is_some_and(Data::is_true),
            switches_keys: roll.switches_keys(step),
            uses_draw: uses_draw(roll.pattern, step),
        }
    }

    /// The settings of a kit's hit, playing at a velocity where it has none of its own.
    pub fn from_hit(hit: KitHit, default_velocity: i64) -> NoteSettings {
        NoteSettings {
            velocity: hit.velocity.or_default(default_velocity),
            probability: hit.chance.unwrap_or(DEFAULT_PROBABILITY),
            ratchet: DEFAULT_RATCHET,
            ratchet_offset: DEFAULT_RATCHET_OFFSET,
            is_accented: hit.accent,
            switches_keys: false,
            uses_draw: false,
        }
    }
}
