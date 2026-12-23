// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of Speech: its name, its settings' labels and choices, its columns' headings, what it offers the Mod
//! Matrix, and its reading of a line's refusals, each with the place of a character in its line, counted from 1, and
//! what stands there.

use crate::constants::spec;

pub(crate) const MSG_SPEECH_NAME: &str = "Speech";
pub(crate) const MSG_VOICE_HEADING: &str = "VOICE";
pub(crate) const MSG_WORDS_HEADING: &str = "WORDS";
/// Each Mode's name, and the heading of the column of its own settings.
pub(crate) static MSG_MODE_NAMES: &[(&str, &str)] =
    &[(spec::COMPUTER, "Computer"), (spec::TOY, "Toy")];
pub(crate) const MSG_COMPUTER_HEADING: &str = "COMPUTER";
pub(crate) const MSG_TOY_HEADING: &str = "TOY";
pub(crate) const MSG_VOICE: &str = "Voice";
/// Each Voice's name (SYN-37.19).
pub(crate) static MSG_VOICE_NAMES: &[(&str, &str)] =
    &[(spec::PLAIN, "Plain"), (spec::ROBOT_1, "Robot 1")];
pub(crate) const MSG_SOURCE: &str = "Source";
pub(crate) static MSG_SOURCE_NAMES: &[(&str, &str)] =
    &[(spec::GLOTTAL, "Glottal"), (spec::SAW, "Saw"), (spec::PULSE, "Pulse")];
pub(crate) const MSG_FORMANTS: &str = "Formants";
pub(crate) const MSG_WIDTH: &str = "Width";
pub(crate) const MSG_PITCH: &str = "Pitch";
pub(crate) static MSG_PITCH_NAMES: &[(&str, &str)] =
    &[(spec::NOTE, "Note"), (spec::SPOKEN, "Spoken")];
pub(crate) const MSG_SIZE: &str = "Size";
pub(crate) const MSG_GLIDE: &str = "Glide";
pub(crate) const MSG_PACE: &str = "Pace";
pub(crate) const MSG_CONSONANTS: &str = "Consonants";
pub(crate) const MSG_NOTE_TRIGGER: &str = "Note trigger";
pub(crate) const MSG_BUZZ: &str = "Buzz";
pub(crate) const MSG_BREATH: &str = "Breath";
pub(crate) const MSG_GRAIN: &str = "Grain";
pub(crate) static MSG_GRAIN_NAMES: &[(&str, &str)] =
    &[(spec::FOUR_BIT, "4-bit"), (spec::FINE, "Fine")];
pub(crate) const MSG_CLOCK: &str = "Clock";
/// What Speech offers the Mod Matrix to move, as its Moves picker names it.
pub(crate) const MSG_SIZE_OFFER: &str = "Osc / Size";
pub(crate) const MSG_PACE_OFFER: &str = "Osc / Pace";
pub(crate) const MSG_CONSONANTS_OFFER: &str = "Osc / Consonants";
pub(crate) const MSG_BUZZ_OFFER: &str = "Osc / Buzz";
pub(crate) const MSG_BREATH_OFFER: &str = "Osc / Breath";
pub(crate) const MSG_CLOCK_OFFER: &str = "Osc / Clock";
pub(crate) const MSG_WIDTH_OFFER: &str = "Osc / Width";

pub(crate) const MSG_UNKNOWN_SOUND: &str =
    "character {place}: a sound between slashes must be a speech sound's name, got ({value})";
pub(crate) const MSG_UNCLOSED_SLASH: &str =
    "character {place}: sounds between slashes must end with a slash, got the line's end";
pub(crate) const MSG_STRESS_NOT_ON_VOWEL: &str =
    "character {place}: a stress mark must stand before a vowel, got ({value})";

/// The presets' names.
pub(crate) const MSG_COMPUTER_VOICE_PRESET: &str = "Computer voice";
pub(crate) const MSG_TOY_VOICE_PRESET: &str = "Toy voice";
pub(crate) const MSG_ROBOT_VOICE_PRESET: &str = "Robot voice";
pub(crate) const MSG_SPOKEN_VOICE_PRESET: &str = "Spoken voice";
pub(crate) const MSG_LOW_VOICE_PRESET: &str = "Low voice";
/// Why its oscillators are shown as their values.
pub(crate) const MSG_SPEECH_AS_VALUES: &str = "Speech is shown by the values of its settings.";
