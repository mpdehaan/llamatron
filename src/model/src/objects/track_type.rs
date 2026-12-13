// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The types of track, of the patterns a track of each type plays, and of the oscillators its built-in synth takes;
//! and the one setting that names a track's or a pattern's type.

use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, labels};
use llamatron_synthesis::synth::oscillators::Suitability;

use crate::file::constants::file_format::{TrackTypeWords, TrackWords};

/// Notes, one drum that a pattern's notes tune, or a kit of drums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackType {
    Normal,
    Drum,
    Kit,
}

impl ClosedSet for TrackType {
    const ALL: &'static [TrackType] = &[TrackType::Normal, TrackType::Drum, TrackType::Kit];
    const WORDS: &'static [&'static str] =
        &[TrackTypeWords::NORMAL, TrackTypeWords::DRUM, TrackTypeWords::KIT];
}

/// Each type's word and the name a page shows it by.
pub static TRACK_TYPE_NAMES: &[(&str, &str)] = &[
    (TrackTypeWords::NORMAL, labels::MSG_NORMAL_KIND),
    (TrackTypeWords::DRUM, labels::MSG_DRUM_KIND),
    (TrackTypeWords::KIT, labels::MSG_KIT_KIND),
];

/// Whether a track, or a pattern, plays notes, one drum or a kit; notes where it is left out.
pub static TRACK_TYPE: Setting<ChoiceKind<TrackType>> = Setting::new(
    TrackWords::TRACK_TYPE,
    labels::MSG_KIND_LABEL,
    ChoiceKind::named(TRACK_TYPE_NAMES),
)
.defaulting_to(TrackType::Normal)
.error_text(errors::ERR_BAD_TRACK_TYPE);

impl TrackType {
    /// What a person sees the kind called, such as "drum".
    pub fn label(self) -> &'static str {
        lookup(TRACK_TYPE_NAMES, &self.word()).copied().unwrap_or_default()
    }

    pub fn is_drum(self) -> bool {
        self.takes().is_drum()
    }

    /// The oscillator types its built-in synth takes: one drum's on a drum track, a kit's on a kit track, and any other
    /// on a normal track.
    pub fn takes(self) -> Suitability {
        match self {
            TrackType::Normal => Suitability::Any,
            TrackType::Drum => Suitability::Drum,
            TrackType::Kit => Suitability::Kit,
        }
    }
}
