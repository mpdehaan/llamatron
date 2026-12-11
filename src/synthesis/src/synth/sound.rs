// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a whole sound shares: its defaults, the parts of its voice, and the lookups of a part type's description, its
//! defaults and the editor of its object.

use llamatron_core::editing::edited::SavedObjectAccess;

use crate::constants::file_format::{GlideShape, SoundWords};
use crate::constants::spec::{self, GLIDE_SHAPE, LFOS, OSCILLATORS, VOLUME};
use crate::synth::{amp, envelopes, filters, matrix, modulators, oscillators};
use crate::{effects, Part, Preset};

/// The settings of a sound that no engine's preset gives, at the values a sound plays when it leaves them out.
pub static SOUND_DEFAULTS: Preset = Preset::Map(&[
    (SoundWords::ENGINE, Preset::Text(spec::BASIC)),
    (VOLUME, Preset::Whole(90)),
    (GLIDE_SHAPE, Preset::Text(GlideShape::FIXED_LOG)),
    (LFOS, Preset::List(&[])),
]);

/// The parts of a voice whose types a person chooses, in the Instrument page's order.
pub const VOICE_PARTS: [&str; 6] =
    [OSCILLATORS, spec::AMP, SoundWords::FILTER, spec::ENV1, spec::ENV2, spec::ENV3];

/// The description of a type of a voice's part, from its kind's registry.
pub fn described(kind: &str) -> Option<&'static Part> {
    oscillators::oscillator(kind)
        .or_else(|| filters::filter(kind))
        .or_else(|| amp::amp_type(kind))
        .or_else(|| envelopes::envelope(kind))
}

/// The default of one of a type's settings.
/// The words of the settings a type of a part holds, in its file's order: its object's, where its type is an object on
/// keys, else its description's.
pub fn setting_names(part: &str, kind: &str) -> Vec<&'static str> {
    let listed = match part {
        SoundWords::FILTER => filters::names(kind),
        spec::ENV1 | spec::ENV2 | spec::ENV3 => envelopes::names(kind),
        spec::AMP => amp::names(kind),
        OSCILLATORS => oscillators::names(kind),
        _ => None,
    };
    let described =
        || described(kind).map(|part| part.settings.iter().map(|setting| setting.key).collect());
    listed.or_else(described).unwrap_or_default()
}

pub fn type_default(kind: &str, name: &str) -> Option<Preset> {
    described(kind)?.default_of(name)
}

/// The editor of the object a part of the voice is, by its slot and its type, for the page; None where that type is
/// not yet an object of its own and is edited by its description.
pub fn editor(part: &str, kind: &str) -> Option<SavedObjectAccess> {
    match part {
        OSCILLATORS => oscillators::editor(kind),
        SoundWords::FILTER => filters::editor(kind),
        spec::AMP => amp::editor(kind),
        LFOS => modulators::editor(kind),
        spec::MATRIX => Some(matrix::editor()),
        spec::EFFECTS => effects::editor(kind),
        spec::ENV1 | spec::ENV2 | spec::ENV3 => envelopes::editor(kind),
        _ => None,
    }
}
