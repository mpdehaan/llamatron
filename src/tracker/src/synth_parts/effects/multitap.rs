// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiTap: four echoes, each its own time, synced to the beat or in milliseconds, level and switch, fed back from a
//! tap, and an analog mode with the darkness, noise, drive, wow and flutter of a bucket-brigade line. Its tab is drawn
//! by a layout of its own, a row a tap; its echoes start mixed in under the sound.

use llamatron_names::spec;

use crate::synth_parts::{Control, Layout, Part, Read, Setting};
use crate::tables::sounds::Preset;

/// How much of the echoes a new MultiTap mixes in.
const STARTING_MIX: i64 = 35;
/// The longest a tap's own time may be, in milliseconds; the most feedback, in percent; and the Tone's and the Low
/// cut's ranges, in hertz.
pub(crate) const MAX_TAP_MS: i64 = 4000;
pub(crate) const MAX_TAP_FEEDBACK: i64 = 90;
pub(crate) const MIN_TAP_TONE: i64 = 500;
pub(crate) const MAX_TAP_TONE: i64 = 18000;
pub(crate) const MIN_TAP_LOW_CUT: i64 = 20;
pub(crate) const MAX_TAP_LOW_CUT: i64 = 2000;

/// A third, for the triplet divisions; each division of the beat a synced tap may take, with the quarter notes it
/// lasts; and how many taps there are, the last of which feeds back unless another is chosen.
const THIRD: f64 = 1.0 / 3.0;
pub(crate) const DELAY_DIVISIONS: [(&str, f64); 13] = [
    ("1/32", 0.125),
    ("1/16t", 0.25 * 2.0 * THIRD),
    ("1/16", 0.25),
    ("1/16d", 0.375),
    ("1/8t", THIRD),
    ("1/8", 0.5),
    ("1/8d", 0.75),
    ("1/4t", 2.0 * THIRD),
    ("1/4", 1.0),
    ("1/4d", 1.5),
    ("1/2", 2.0),
    ("1/2d", 3.0),
    ("1/1", 4.0),
];
pub(crate) const TAPS: i128 = 4;

pub(crate) static MULTITAP: Part = Part {
    name: spec::MULTITAP,
    settings: &[
        Setting {
            key: spec::SYNC,
            label: "",
            control: Control::ByLayout,
            default: Preset::Flag(true),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP1_DIVISION,
            label: "",
            control: Control::ByLayout,
            default: Preset::Text("1/8"),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP2_DIVISION,
            label: "",
            control: Control::ByLayout,
            default: Preset::Text("1/4"),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP3_DIVISION,
            label: "",
            control: Control::ByLayout,
            default: Preset::Text("1/4d"),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP4_DIVISION,
            label: "",
            control: Control::ByLayout,
            default: Preset::Text("1/2"),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP1_MS,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(250),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP2_MS,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(500),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP3_MS,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(750),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP4_MS,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(1000),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP1_LEVEL,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(70),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP2_LEVEL,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(50),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP3_LEVEL,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(35),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP4_LEVEL,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(25),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP1_ON,
            label: "",
            control: Control::ByLayout,
            default: Preset::Flag(true),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP2_ON,
            label: "",
            control: Control::ByLayout,
            default: Preset::Flag(true),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP3_ON,
            label: "",
            control: Control::ByLayout,
            default: Preset::Flag(true),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TAP4_ON,
            label: "",
            control: Control::ByLayout,
            default: Preset::Flag(true),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TIME_CHANGE,
            label: "",
            control: Control::ByLayout,
            default: Preset::Text(spec::FADE),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::FEEDBACK_FROM,
            label: "",
            control: Control::ByLayout,
            default: Preset::Text("4"),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::LOW_CUT,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(80),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::MODE,
            label: "",
            control: Control::ByLayout,
            default: Preset::Text(spec::DIGITAL),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::DARKNESS,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(35),
            read: Read::Fraction,
        },
        Setting {
            key: spec::NOISE,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(15),
            read: Read::Fraction,
        },
        Setting {
            key: spec::DRIVE,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(30),
            read: Read::Fraction,
        },
        Setting {
            key: spec::WOW,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(10),
            read: Read::Fraction,
        },
        Setting {
            key: spec::FLUTTER,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(5),
            read: Read::Fraction,
        },
        Setting {
            key: spec::FEEDBACK,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(25),
            read: Read::AsWritten,
        },
        Setting {
            key: spec::TONE,
            label: "",
            control: Control::ByLayout,
            default: Preset::Whole(6000),
            read: Read::AsWritten,
        },
    ],
    layout: Layout::MultiTap,
    starts_on: &[(spec::MIX, Preset::Whole(STARTING_MIX))],
};
