// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of the Guitar: its name, its tabs, its columns, its settings' labels, its choices' names and its presets'
//! names.

use super::constants as words;

pub(crate) const MSG_GUITAR_NAME: &str = "Guitar";
pub(crate) const MSG_HARDWARE_TAB: &str = "Hardware";
pub(crate) const MSG_BODY_HEADING: &str = "BODY";
pub(crate) const MSG_PICKUPS_HEADING: &str = "PICKUPS";
pub(crate) const MSG_STRINGS_HEADING: &str = "STRINGS";
pub(crate) const MSG_STYLE_TAB: &str = "Style";
pub(crate) const MSG_PICKING_HEADING: &str = "PICKING";
pub(crate) const MSG_FRETTING_HEADING: &str = "FRETTING";
pub(crate) const MSG_NOISES_HEADING: &str = "NOISES";
pub(crate) const MSG_ALWAYS_PALM_MUTE: &str = "Always palm mute";
pub(crate) const MSG_PLAYED_WITH: &str = "Played with";
pub(crate) const MSG_PICK_POSITION: &str = "Pick position";
pub(crate) const MSG_HARDNESS: &str = "Hardness";
pub(crate) const MSG_STRUM_CHORDS: &str = "Strum chords";
pub(crate) const MSG_PICK_NOISE: &str = "Pick noise";
pub(crate) const MSG_STRINGS: &str = "Strings";
pub(crate) const MSG_PALM_MUTE_DEPTH: &str = "Palm mute depth";
pub(crate) const MSG_STRINGS_RING: &str = "Strings ring";
pub(crate) const MSG_RING_TIME: &str = "Ring time";
pub(crate) const MSG_BEND_AMOUNT: &str = "Bend amount";
pub(crate) const MSG_BEND_TIME: &str = "Bend time";
/// The Mod Matrix destinations of Bend amount and Bend time.
pub(crate) const MSG_BEND_AMOUNT_OFFER: &str = "Osc / Bend amount";
pub(crate) const MSG_BEND_TIME_OFFER: &str = "Osc / Bend time";
pub(crate) const MSG_PICK_NOISE_OFFER: &str = "Osc / Pick noise";
pub(crate) const MSG_PICKUPS: &str = "Pickups";
pub(crate) const MSG_PICKUP_TYPE: &str = "Pickup type";
pub(crate) const MSG_TONE: &str = "Tone";
pub(crate) const MSG_BODY: &str = "Body";
pub(crate) const MSG_TUNING: &str = "Tuning";
pub(crate) const MSG_POSITION: &str = "Position";
pub(crate) const MSG_STRING_SET: &str = "String set";
pub(crate) const MSG_FRETLESS: &str = "Fretless";
pub(crate) const MSG_MWAH: &str = "Mwah";
/// The names of the Guitar's techniques, as its keyswitch slots show them.
pub(crate) const MSG_PALM_MUTE: &str = "Palm mute";
pub(crate) const MSG_LEGATO: &str = "Legato";
pub(crate) const MSG_BEND: &str = "Bend";
pub(crate) const MSG_VIBRATO: &str = "Vibrato";
pub(crate) const MSG_DEAD_NOTE: &str = "Dead note";
pub(crate) const MSG_HARMONIC: &str = "Harmonic";
pub(crate) const MSG_SQUEAL: &str = "Squeal";
pub(crate) const MSG_TAP: &str = "Tap";
pub(crate) const MSG_BAR_VIBRATO: &str = "Bar vibrato";
pub(crate) const MSG_BAR_DIP: &str = "Bar dip";
pub(crate) const MSG_SLAP_TECHNIQUE: &str = "Slap";
pub(crate) const MSG_POP: &str = "Pop";

pub(crate) static MSG_MODE_NAMES: &[(&str, &str)] =
    &[(words::BASS, "Bass"), (words::ELECTRIC, "Electric")];
pub(crate) static MSG_PLAYED_WITH_NAMES: &[(&str, &str)] =
    &[(words::PLECTRUM, "Plectrum"), (words::FINGERS, "Fingerstyle"), (words::TAPPING, "Tapping")];
pub(crate) static MSG_BASS_PLAYED_WITH_NAMES: &[(&str, &str)] = &[
    (words::FINGERS, "Fingerstyle"),
    (words::PLECTRUM, "Plectrum"),
    (words::SLAP, "Slap"),
    (words::MUTED_THUMB, "Muted thumb"),
];
pub(crate) static MSG_STRINGS_RING_NAMES: &[(&str, &str)] = &[
    (words::NEXT_NOTE, "Until the next note"),
    (words::PLAYED_AGAIN, "Until played again"),
    (words::WRITTEN, "As long as written"),
];
pub(crate) static MSG_BASS_STRINGS_NAMES: &[(&str, &str)] =
    &[(words::ROUND_WOUND, "Round wound"), (words::FLAT_WOUND, "Flat wound")];
pub(crate) static MSG_STRINGS_NAMES: &[(&str, &str)] = &[
    (words::LIGHT, "Light"),
    (words::REGULAR, "Regular"),
    (words::HEAVY, "Heavy"),
    (words::FLAT_WOUND, "Flat-wound"),
];
pub(crate) static MSG_PICKUPS_NAMES: &[(&str, &str)] = &[
    (words::NECK, "Neck"),
    (words::NECK_MIDDLE, "Neck + Middle"),
    (words::MIDDLE, "Middle"),
    (words::MIDDLE_BRIDGE, "Middle + Bridge"),
    (words::BRIDGE, "Bridge"),
    (words::NECK_BRIDGE, "Neck + Bridge"),
];
pub(crate) static MSG_PICKUP_TYPE_NAMES: &[(&str, &str)] = &[
    (words::SINGLE_COIL, "Single coil"),
    (words::WIDE_SINGLE_COIL, "Wide single coil"),
    (words::TWO_COILS, "Two coils"),
    (words::SPLIT, "Split"),
];
pub(crate) static MSG_BODY_NAMES: &[(&str, &str)] =
    &[(words::SOLID, "Solid"), (words::SEMI_HOLLOW, "Semi-hollow"), (words::HOLLOW, "Hollow")];
/// The tunings that open strings may be in, a guitar's first and then a bass's, each by the name a page shows it by, for
/// the Accompaniment's Tuning.
pub const MSG_EVERY_TUNING_NAME: &[(&str, &str)] = &[
    (words::STANDARD, "standard"),
    (words::DROP_D, "drop D"),
    (words::OPEN_G, "open G"),
    (words::OPEN_D, "open D"),
    (words::DADGAD, "DADGAD"),
    (words::HALF_STEP_DOWN, "half step down"),
    (words::WHOLE_STEP_DOWN, "whole step down"),
    (words::DROP_C_SHARP, "drop C sharp"),
    (words::DROP_C, "drop C"),
    (words::OPEN_E, "open E"),
    (words::FOUR_STRING, "4-string (E A D G)"),
    (words::FOUR_STRING_DROP_D, "4-string drop D (D A D G)"),
    (words::FOUR_STRING_HALF_STEP_DOWN, "4-string half step down (Eb Ab Db Gb)"),
    (words::FIVE_STRING, "5-string (B E A D G)"),
];
/// How many of them are a guitar's.
const GUITAR_TUNINGS: usize = 10;
/// The names of a guitar's tunings, for the Guitar's Tuning, and of a bass's, for the Bass's.
pub static MSG_TUNING_NAMES: &[(&str, &str)] = MSG_EVERY_TUNING_NAME.split_at(GUITAR_TUNINGS).0;
pub(crate) static MSG_BASS_TUNING_NAMES: &[(&str, &str)] =
    MSG_EVERY_TUNING_NAME.split_at(GUITAR_TUNINGS).1;

/// The presets' names, each its setup, an electric guitar's starting "Electric: " and a bass's "Bass: ".
pub(crate) const MSG_NECK_SINGLE_COIL_PRESET: &str = "Electric: Neck single coil";
pub(crate) const MSG_NECK_MIDDLE_PRESET: &str = "Electric: Neck + middle single coils";
pub(crate) const MSG_BRIDGE_HARD_PICK_PRESET: &str = "Electric: Bridge single coil, hard pick";
pub(crate) const MSG_NECK_TWO_COILS_PRESET: &str = "Electric: Neck two coils, tone 70%";
pub(crate) const MSG_HOLLOW_FLAT_WOUND_PRESET: &str = "Electric: Hollow body, flat-wound";
pub(crate) const MSG_MIDDLE_FINGERSTYLE_PRESET: &str = "Electric: Middle single coil, fingerstyle";
pub(crate) const MSG_BRIDGE_TAPPED_PRESET: &str = "Electric: Bridge two coils, tapped";
pub(crate) const MSG_MIDDLE_BRIDGE_PRESET: &str = "Electric: Middle + bridge single coils";
pub(crate) const MSG_NECK_TONE_DOWN_PRESET: &str = "Electric: Neck two coils, tone 20%";
pub(crate) const MSG_BRIDGE_DEEP_MUTE_PRESET: &str = "Electric: Bridge two coils, deep mute";
pub(crate) const MSG_BRIDGE_LIGHT_STRINGS_PRESET: &str = "Electric: Bridge, light strings";
pub(crate) const MSG_WIDE_COIL_HEAVY_STRINGS_PRESET: &str = "Electric: Wide coil, heavy strings";
pub(crate) const MSG_NECK_FINGERSTYLE_PRESET: &str = "Electric: Neck single coil, fingerstyle";
pub(crate) const MSG_ROUND_WOUND_FINGERSTYLE_PRESET: &str = "Bass: Round wound fingerstyle";
pub(crate) const MSG_FLAT_WOUND_FINGERSTYLE_PRESET: &str = "Bass: Flat wound fingerstyle";
pub(crate) const MSG_PLECTRUM_PRESET: &str = "Bass: Plectrum";
pub(crate) const MSG_PLECTRUM_PALM_MUTED_PRESET: &str = "Bass: Plectrum palm muted";
pub(crate) const MSG_SLAP_PRESET: &str = "Bass: Slap";
pub(crate) const MSG_MUTED_THUMB_PRESET: &str = "Bass: Muted thumb";
pub(crate) const MSG_FRETLESS_PRESET: &str = "Bass: Fretless";
pub(crate) const MSG_FRETLESS_SINGING_PRESET: &str = "Bass: Fretless, singing";
pub(crate) const MSG_FIVE_STRING_FINGERSTYLE_PRESET: &str = "Bass: 5-string fingerstyle";
