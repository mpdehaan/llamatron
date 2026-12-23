// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The types of track, of the patterns a track of each type plays, and of the oscillators its built-in synth takes;
//! and the one setting that names a track's or a pattern's type.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, labels};
use llamatron_synthesis::synth::oscillators::Suitability;

use crate::file::constants::file_format::{TrackTypeWords, TrackWords};
use crate::objects::generators::constants::generators;
use crate::objects::generators::registry::GENERATOR_REGISTRY;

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
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Each type's word and the name a page shows it by.
pub static TRACK_TYPE_NAMES: &[(&str, &str)] = &[
    (TrackTypeWords::NORMAL, labels::MSG_MELODIC_KIND),
    (TrackTypeWords::DRUM, labels::MSG_DRUM_VOICE_KIND),
    (TrackTypeWords::KIT, labels::MSG_DRUM_KIT_KIND),
];

/// Whether a track, or a pattern, plays notes, one drum or a kit; notes where it is left out.
pub static TRACK_TYPE: Setting<ChoiceKind<TrackType>> = Setting::new(
    TrackWords::TRACK_TYPE,
    labels::MSG_KIND_LABEL,
    ChoiceKind::named(TRACK_TYPE_NAMES),
)
.defaulting_to(TrackType::Normal)
.error_text(errors::ERR_BAD_TRACK_TYPE);

/// A track's or a pattern's kind, shown fixed, the kind's name its reason: each keeps the kind it was made with.
pub fn type_lock<O: HasSettings, C>(object: &O, _around: &C) -> Option<&'static str> {
    Some(object.get(&TRACK_TYPE).label())
}

impl TrackType {
    /// The kinds a track added among the drum tracks may be, in the order its question lists them.
    pub const DRUM_KINDS: [TrackType; 2] = [TrackType::Drum, TrackType::Kit];

    /// The tracks the drum tracks' `+`, or the melodic tracks', adds, as a sentence names them: "drum" for both drum
    /// kinds, "melodic".
    pub fn added_at_name(is_drums: bool) -> String {
        match is_drums {
            true => labels::MSG_DRUM_KINDS.to_string(),
            false => TrackType::Normal.name_in_text(),
        }
    }

    /// What a person sees the kind called, such as "Drum voice".
    pub fn label(self) -> &'static str {
        lookup(TRACK_TYPE_NAMES, &self.word()).copied().unwrap_or_default()
    }

    /// The kind's name as a sentence words it, such as "drum voice".
    pub fn name_in_text(self) -> String {
        self.label().to_lowercase()
    }

    pub fn is_drum(self) -> bool {
        self.takes().is_drum()
    }

    /// What the kind is: the picture a list shows it by, as the pattern page's tabs draw it (a piano keyboard, a drum,
    /// a steel drum); and the oscillator types its built-in synth takes (any on a normal track, one drum's on a drum
    /// track, a kit's on a kit track).
    fn traits(self) -> TrackTypeTraits {
        let (icon, takes) = match self {
            TrackType::Normal => (Icon::Keyboard, Suitability::Any),
            TrackType::Drum => (Icon::Drum, Suitability::Drum),
            TrackType::Kit => (Icon::Steelpan, Suitability::Kit),
        };
        TrackTypeTraits { icon, takes }
    }

    /// The picture a list shows the kind by.
    pub fn icon(self) -> Icon {
        self.traits().icon
    }

    /// The oscillator types its built-in synth takes.
    pub fn takes(self) -> Suitability {
        self.traits().takes
    }

    /// The generators built into a track of the kind and its clips, in the order of their tabs.
    pub fn built_in_kinds(self) -> Vec<&'static str> {
        let mut kinds: Vec<(i64, &'static str)> = GENERATOR_REGISTRY
            .iter()
            .filter(|entry| self.suits(entry.name))
            .filter_map(|entry| entry.built_in_place.map(|place| (place, entry.name)))
            .collect();
        kinds.sort();
        kinds.into_iter().map(|(_, name)| name).collect()
    }

    /// Whether a kind of generator is offered on a track of the kind: a drum track, a kit or a single drum, has no
    /// chords, strumming or melodic phrasing for Chords, Accompaniment and Phrasing to work on, and a kit no pitches for
    /// an arp.
    pub fn suits(self, generator: &str) -> bool {
        let melodic = [generators::CHORDS, generators::ACCOMPANIMENT, generators::PHRASING];
        let pitched = [generators::ARP];
        match self {
            TrackType::Normal => true,
            TrackType::Drum => !melodic.contains(&generator),
            TrackType::Kit => !melodic.contains(&generator) && !pitched.contains(&generator),
        }
    }
}

/// What a type of track is: the picture a list shows it by and the oscillator types its synth takes.
struct TrackTypeTraits {
    icon: Icon,
    takes: Suitability,
}
