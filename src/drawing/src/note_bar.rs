// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws one note, or one hit of a kit, as a bar that tells its settings: how dark it is, its dots and its cuts, the
//! signs at its corners, the arc of a tie under it and the line of a glide from it.

use llamatron_math::constants::units::HALVES;
use llamatron_math::Rational;
use llamatron_model::objects::pattern::note_settings::NoteSettings;
use llamatron_model::objects::pattern::rows::MAX_PROBABILITY;

use crate::drawn::{BarLook, CornerSign, Dot, DotArea, Primitive, Role};

/// How dark the bar of a note of velocity 0 is, and that of the loudest, in percent.
const SOFTEST_DARKNESS: u32 = 60;
const FULL_DARKNESS: u32 = 100;
/// The area of a corner's sign, about as wide as it is tall on the glass, in dots.
const SIGN_ACROSS: u32 = 8;
const SIGN_DOWN: u32 = 4;
/// The dots a corner's sign is past its bar's sides and its top.
const SIGN_OVERHANG: u32 = 1;
/// How far a tie's arc reaches into the bar on each side of the place they meet, and how far under them, in dots.
const TIE_REACH: u32 = 6;
const TIE_DEPTH: u32 = 3;
/// How far the curve of a glide goes across before it turns to the other note's row, in dots.
const GLIDE_BEND: u32 = 5;

/// How dark the bar of a note is, in percent, evenly between the softest and the loudest.
fn darkness(settings: &NoteSettings) -> u32 {
    let louder = Rational::whole((FULL_DARKNESS - SOFTEST_DARKNESS).into()) * settings.loudness();
    SOFTEST_DARKNESS + louder.round() as u32
}

/// The bar of a tied step in an area, which its note goes on sounding through without repeating.
pub fn tied_bar(area: DotArea, settings: &NoteSettings, role: Role) -> Primitive {
    let is_dotted = settings.probability < MAX_PROBABILITY;
    let look = BarLook { darkness: darkness(settings), is_dotted, cuts: 0 };
    Primitive::Bar { area, look, role }
}

/// The bar of a note, or of the first of its tied steps, in an area; one of a chord's other notes is as dark as the
/// chord's written note, which alone tells the rest.
pub fn note_bar(area: DotArea, settings: &NoteSettings, role: Role) -> Primitive {
    let darkness = darkness(settings);
    let look = match role {
        Role::ChordNote => BarLook { darkness, is_dotted: false, cuts: 0 },
        _ => BarLook {
            darkness,
            is_dotted: settings.probability < MAX_PROBABILITY,
            cuts: settings.ratchet.saturating_sub(1).max(0) as u32,
        },
    };
    Primitive::Bar { area, look, role }
}

/// The signs at the corners of a note's bar, or of its tied steps' bars from the first's left to the last's right: the
/// accent's at the upper left, the keyswitch's at the upper right and the Draw's at the lower right, the two at the
/// right past the end of a bar too short for them beside the one at the left.
pub fn corner_signs(area: DotArea, settings: &NoteSettings) -> Vec<Primitive> {
    let left = area.left.saturating_sub(SIGN_OVERHANG);
    let top = area.top.saturating_sub(SIGN_OVERHANG);
    let end = area.left + area.width + SIGN_OVERHANG;
    let right = end.saturating_sub(SIGN_ACROSS).max(left + SIGN_ACROSS);
    let sign = |sign, left, top| Primitive::Corner {
        area: DotArea { left, top, width: SIGN_ACROSS, height: SIGN_DOWN },
        sign,
    };
    let signs = [
        (settings.is_accented, CornerSign::Accent, left, top),
        (settings.switches_keys, CornerSign::Keyswitch, right, top),
        (settings.uses_draw, CornerSign::Draw, right, top + SIGN_DOWN),
    ];
    let set = signs.into_iter().filter(|(is_set, ..)| *is_set);
    set.map(|(_, each, left, top)| sign(each, left, top)).collect()
}

/// The arc of a tie under two bars, from inside the one to inside the next, no farther than their middles.
pub fn tie_arc(before: DotArea, after: DotArea) -> Primitive {
    let y = before.top + before.height;
    let into = |area: DotArea| TIE_REACH.min(area.width.div_ceil(HALVES as u32));
    let from = Dot { x: before.left + before.width - into(before), y };
    let to = Dot { x: after.left + into(after), y };
    let controls = [from, to].map(|end| Dot { y: y + TIE_DEPTH, ..end });
    Primitive::Curve { from, controls, to, role: Role::Tie }
}

/// The line of a glide from the end of a note's bar to a dot where the note it glides into starts.
pub fn glide_line(bar: DotArea, to: Dot) -> Primitive {
    let from = Dot { x: bar.left + bar.width, y: bar.top + bar.height / 2 };
    let controls = [
        Dot { x: from.x + GLIDE_BEND, y: from.y },
        Dot { x: to.x.saturating_sub(GLIDE_BEND), y: to.y },
    ];
    Primitive::Curve { from, controls, to, role: Role::Glide }
}
