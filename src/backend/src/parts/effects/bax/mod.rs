// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bax: a tone control of two shelves, bass and treble, each lifted or cut.

mod sound;

use llamatron_names::spec;
use llamatron_strings::synths;

pub use self::sound::*;
use crate::parts::{Control, Layout, Part, Preset, Read, Setting};

/// How far either shelf lifts or cuts, in decibels.
const MOST_DECIBELS: i64 = 15;

pub static BAX: Part = Part {
    name: spec::BAX,
    settings: &[
        &Setting {
            key: spec::BASS,
            label: synths::MSG_EFFECT_BASS_LABEL,
            control: Control::Shelf {
                most: MOST_DECIBELS,
            },
            default: Preset::Whole(0),
            read: Read::AsWritten,
        },
        &Setting {
            key: spec::TREBLE,
            label: synths::MSG_EFFECT_TREBLE_LABEL,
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
};
