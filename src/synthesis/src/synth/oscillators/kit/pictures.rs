// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a kit is drawn: each of its voices by its own hit, so that a voice changed is the only one drawn again.

use super::{text, LEVEL, NAME, NOTE, PAN};
use crate::drums::pictures::HIT;
use crate::pictures::{MovedBy, PictureEntry, PicturePlan, PictureRoom};
use crate::synth::oscillators::drum_voice::{CHOKE, OVERLAP};

pub(super) const PLAN: PicturePlan = PicturePlan::Nothing(text::MSG_KIT_DRAWN_BY_ITS_VOICES);

/// How a voice of a kit is drawn: the outline of its hit, at full height, its Level being its number beside it, in its
/// part of the tile that the voices share, and the hit's harmonics in the panel, since that part is too narrow for them.
pub const VOICE_PLAN: PicturePlan = PicturePlan::Pictures(&[PictureEntry {
    moved_by: MovedBy::EveryBut(&[
        CHOKE.id(),
        OVERLAP.id(),
        NAME.id(),
        LEVEL.id(),
        PAN.id(),
        NOTE.id(),
    ]),
    room: PictureRoom::TileThenPanel,
    ..HIT
}]);
