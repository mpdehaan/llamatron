// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts the instrument page shows for the synth as a whole: its parts' names and headings, its glide shapes
//! and its filter sharings, each by its word in the file; and the labels several of its kinds' settings share.

use crate::constants::file_format;
use crate::constants::spec::OSCILLATORS;

pub(crate) static MSG_FILTER_SHARING_NAMES: &[(&str, &str)] = &[
    (file_format::FilterSharingWords::PER_NOTE, "Per note"),
    (file_format::FilterSharingWords::SHARED, "Shared"),
];
pub(crate) static MSG_GLIDE_SHAPE_NAMES: &[(&str, &str)] = &[
    (file_format::GlideShapeWords::FIXED_LOG, "fixed log"),
    (file_format::GlideShapeWords::FIXED_LINEAR, "fixed linear"),
    (file_format::GlideShapeWords::LINEAR, "linear"),
];
/// The picture of a glide: its heading, what its pitch is measured from, and what is written at its foot.
pub(crate) const MSG_GLIDE_PICTURE: &str = "Glide";
pub(crate) const MSG_PITCH_FROM_NOTE: &str = "Pitch from the note's";
pub(crate) const MSG_GLIDE_TIME: &str = "Glide {value}";
/// A ratio to the note, its two numbers either side of a colon, such as 3:2.
pub(crate) const MSG_RATIO_SHOWN: &str = "{numerator}:{denominator}";
pub static MSG_PART_NAMES: &[(&str, &str)] = &[
    (OSCILLATORS, "Osc"),
    (file_format::SoundPart::ENV1, "Env 1"),
    (file_format::SoundPart::ENV2, "Env 2"),
    (file_format::SoundPart::ENV3, "Env 3"),
    (file_format::SoundWords::FILTER, "Filter"),
    (file_format::MatrixDestination::AMP, "Amp"),
];
pub(crate) static MSG_PART_HEADINGS: &[(&str, &str)] = &[
    (OSCILLATORS, MSG_OSCILLATORS_HEADING),
    (file_format::SoundPart::ENV1, "Env 1 (amp)"),
    (file_format::SoundPart::ENV2, "Env 2 (filter)"),
    (file_format::SoundPart::ENV3, "Env 3"),
    (file_format::SoundWords::FILTER, "Filter"),
    (file_format::MatrixDestination::AMP, "Amp"),
];
/// The heading of the oscillators' part, and of a column of a type's own that shows the part's other settings.
pub(crate) const MSG_OSCILLATORS_HEADING: &str = "Oscillators";
pub(crate) const MSG_AGE: &str = "Age";
pub(crate) const MSG_ATTACK: &str = "Attack";
pub(crate) const MSG_CIRCUIT: &str = "Circuit";
pub const MSG_DECAY: &str = "Decay";
pub const MSG_DRIVE: &str = "Drive";
pub(crate) const MSG_HOLD: &str = "Hold";
pub(crate) const MSG_KEY_TRACK: &str = "Key track";
pub(crate) const MSG_MEMORY: &str = "Memory";
pub(crate) const MSG_MODE: &str = "Mode";
pub(crate) const MSG_PACE: &str = "Pace";
pub(crate) const MSG_RESONANCE: &str = "Resonance";
pub(crate) const MSG_RESPONSE: &str = "Response";
pub(crate) const MSG_SHORT_ON: &str = "On";
pub(crate) const MSG_SHORT_RATE: &str = "Rate";
pub(crate) const MSG_SHORT_SHAPE: &str = "Shape";
pub(crate) const MSG_SHORT_SPEED: &str = "Speed";
pub(crate) const MSG_SPREAD: &str = "Spread";
pub(crate) const MSG_STABILITY: &str = "Stability";
pub(crate) const MSG_TRIGGER_TIME: &str = "Trigger time";
pub(crate) const MSG_TRIGGER: &str = "Trigger";
