// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a player sits against the beat, played through the Timing generator: every eighth pushed early or laid back
//! by a share of a step, as the player's type says, or for each drum track as its drummer's feel says.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::time::{Time, TimeUnit};
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::Rational;
use llamatron_model::objects::generators::constants::generators::TIMING;
use llamatron_model::objects::generators::timing::{set_part_steps, TimingPart};
use llamatron_model::objects::generators::GeneratorSettings;

use crate::band::MemberType;
use crate::drums::{DrumFeel, DrumTrack};
use crate::writing::new_generator;

/// The length of each step of a Timing row: an eighth, so that the one step of the row covers every eighth.
const EIGHTH: (i128, i128) = (1, 8);
/// How far the busy player and the show-off push ahead, and the melodic player and the one who leaves most out lay
/// back, in percent of an eighth.
const PUSHED: i64 = 6;
const SHOWN_OFF: i64 = 8;
const LAID_BACK: i64 = 6;
const WELL_BACK: i64 = 10;

/// Which way a player leans against the beat, and by how much, in percent of an eighth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lean {
    Ahead(i64),
    Behind(i64),
}

impl MemberType {
    /// Where the type sits against the beat, or None for one who plays on it.
    pub fn lean(self) -> Option<Lean> {
        match self {
            MemberType::Anchors => None,
            MemberType::Busy => Some(Lean::Ahead(PUSHED)),
            MemberType::ShowsOff => Some(Lean::Ahead(SHOWN_OFF)),
            MemberType::Melodic => Some(Lean::Behind(LAID_BACK)),
            MemberType::LeavesMostOut => Some(Lean::Behind(WELL_BACK)),
        }
    }
}

/// The milliseconds of a minute, the eighths of a beat, a share's whole, and the most a Timing row moves a note: half
/// a step.
const MILLISECONDS_IN_A_MINUTE: f64 = 60_000.0;
const EIGHTHS_IN_A_BEAT: f64 = 2.0;
const PERCENT: f64 = 100.0;
const MOST_SHARE: i64 = 50;

/// The lean of a drum track whose drummer plays with a feel, at a tempo: the feel's milliseconds as a share of an
/// eighth there, so that a song made at that tempo sounds as measured; None for a drummer on the beat.
pub(crate) fn drum_lean(feel: DrumFeel, track: DrumTrack, tempo: i64) -> Option<Lean> {
    let offset = feel.offset_of(track);
    let eighth = MILLISECONDS_IN_A_MINUTE / tempo.max(1) as f64 / EIGHTHS_IN_A_BEAT;
    let share = ((offset.abs() / eighth * PERCENT).round() as i64).min(MOST_SHARE);
    if share == 0 {
        return None;
    }
    if offset > 0.0 {
        Some(Lean::Behind(share))
    } else {
        Some(Lean::Ahead(share))
    }
}

/// The Timing that plays a lean on every eighth, or None where Timing is not offered.
pub(crate) fn timing_for(lean: Lean) -> Result<GeneratorSettings, ValueError> {
    let mut timing = new_generator(TIMING)?;
    let (part, share) = match lean {
        Lean::Ahead(share) => (TimingPart::Rush, share),
        Lean::Behind(share) => (TimingPart::Drag, share),
    };
    let every_eighth = vec![true];
    set_part_steps(&mut timing, part, Some(every_eighth))?;
    let eighth = Time::new(Rational::new(EIGHTH.0, EIGHTH.1), TimeUnit::WholeNotes);
    timing.set(part.settings().step, Some(eighth))?;
    let percent = part.settings().percent.ok_or_else(ValueError::wrong_kind)?;
    timing.set(percent, Some(share))?;
    Ok(timing)
}
