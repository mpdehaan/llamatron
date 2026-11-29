// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bax: a tone control of two shelves, bass and treble, each lifted or cut.

pub mod names;
mod sound;
pub mod texts;

pub use self::sound::*;
use crate::parts::{Control, Layout, Offers, Part, Preset, Read, Setting};

/// How far either shelf lifts or cuts, in decibels.
const MOST_DECIBELS: i64 = 15;

pub static BAX: Part = Part {
    name: names::NAME,
    shown_name: texts::MSG_NAME_SHOWN,
    settings: &[
        &Setting {
            key: names::BASS,
            label: texts::MSG_EFFECT_BASS_LABEL,
            shown: Some(texts::MSG_EFFECT_BASS_SHOWN),
            control: Control::Shelf {
                most: MOST_DECIBELS,
            },
            default: Preset::Whole(0),
            read: Read::AsWritten,
        },
        &Setting {
            key: names::TREBLE,
            label: texts::MSG_EFFECT_TREBLE_LABEL,
            shown: Some(texts::MSG_EFFECT_TREBLE_SHOWN),
            control: Control::Shelf {
                most: MOST_DECIBELS,
            },
            default: Preset::Whole(0),
            read: Read::AsWritten,
        },
    ],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
