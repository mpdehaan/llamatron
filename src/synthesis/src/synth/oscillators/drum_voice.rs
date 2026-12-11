// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of MechaDrum's voices, which it has alone on a drum track and as one of a kit's: its settings, declared once,
//! and their entries in their one order, which both objects list.

use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::kinds::whole_list::WholeListKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_midi::MAX_CC_VALUE;
use llamatron_strings::synths;
use llamatron_strings::text::fill;

use super::text;
use crate::constants::spec;
use crate::declared;

/// The highest choke group; and where each knob starts, in the middle of its range.
const MOST_CHOKE: i64 = 16;
const KNOB_START: i64 = 64;
const KNOB_COUNT: usize = text::MSG_KNOB_LABELS.len();

pub static MACHINE: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    spec::MACHINE,
    text::MSG_MACHINE,
    WordListKind::named(text::MSG_DRUM_MACHINE_NAMES),
)
.defaulting_to(spec::KICK);
pub static KICK_MODEL: SettingDeclaration<WordListKind> =
    model(spec::KICK_MODEL, text::MSG_KICK_MODEL_NAMES);
pub static SNARE_MODEL: SettingDeclaration<WordListKind> =
    model(spec::SNARE_MODEL, text::MSG_SNARE_MODEL_NAMES);
pub static CLAP_MODEL: SettingDeclaration<WordListKind> =
    model(spec::CLAP_MODEL, text::MSG_CLAP_MODEL_NAMES);
pub static RIM_MODEL: SettingDeclaration<WordListKind> =
    model(spec::RIM_MODEL, text::MSG_RIM_MODEL_NAMES);
pub static TOM_MODEL: SettingDeclaration<WordListKind> =
    model(spec::TOM_MODEL, text::MSG_TOM_MODEL_NAMES);

/// The Model of a machine, starting on its first.
const fn model(
    name: &'static str,
    models: &'static [(&'static str, &'static str)],
) -> SettingDeclaration<WordListKind> {
    SettingDeclaration::new(name, text::MSG_MODEL, WordListKind::named(models))
}

/// The group whose drums choke it, none shown by its word.
pub static CHOKE: SettingDeclaration<WholeKind> =
    declared::bounded(spec::CHOKE, text::MSG_CHOKE, (0, MOST_CHOKE), synths::MSG_NUMBER_SHOWN)
        .shown_as(
            Format::filled(synths::MSG_NUMBER_SHOWN, fill::NUMBER).with_zero(Some(spec::NONE)),
        );
pub static OVERLAP: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::OVERLAP, text::MSG_OVERLAP, FlagKind);
/// The machine's knobs, each a gauge.
pub static KNOBS: SettingDeclaration<WholeListKind> = SettingDeclaration::new(
    spec::KNOBS,
    text::MSG_KNOBS,
    WholeListKind::of(KNOB_COUNT, 0, MAX_CC_VALUE),
)
.drawn(ControlKind::Gauge(Gauge::even(Strides::ONES)))
.defaulting_to(&[KNOB_START; KNOB_COUNT]);

/// The machines that have a Model, each with its Model's setting.
const MODELLED: [(&str, &SettingDeclaration<WordListKind>); 5] = [
    (spec::KICK, &KICK_MODEL),
    (spec::SNARE, &SNARE_MODEL),
    (spec::CLAP, &CLAP_MODEL),
    (spec::RIM, &RIM_MODEL),
    (spec::TOM, &TOM_MODEL),
];

/// The word of a voice's machine's Model; empty for a machine with none.
pub fn model_of(voice: &impl HasSettings) -> &'static str {
    let machine = voice.get(&MACHINE);
    let modelled = MODELLED.iter().find(|(modelled, _)| *modelled == machine);
    modelled.map_or("", |(_, model)| voice.get(*model))
}

/// A drum voice's entries in its file's order, for a drum track's voice and each of a kit's: its Machine, the Model of
/// each machine with one, shown while that machine is chosen, its Choke, its Overlap, and a gauge for each knob.
pub fn entries<O: HasSettings>() -> Vec<ObjectSetting<O>> {
    let mut entries = vec![
        ObjectSetting::of(&MACHINE),
        ObjectSetting::of(&KICK_MODEL).when(|voice: &O| voice.get(&MACHINE) == spec::KICK),
        ObjectSetting::of(&SNARE_MODEL).when(|voice: &O| voice.get(&MACHINE) == spec::SNARE),
        ObjectSetting::of(&CLAP_MODEL).when(|voice: &O| voice.get(&MACHINE) == spec::CLAP),
        ObjectSetting::of(&RIM_MODEL).when(|voice: &O| voice.get(&MACHINE) == spec::RIM),
        ObjectSetting::of(&TOM_MODEL).when(|voice: &O| voice.get(&MACHINE) == spec::TOM),
        ObjectSetting::of(&CHOKE),
        ObjectSetting::of(&OVERLAP),
    ];
    let knob = |(place, label)| ObjectSetting::place(&KNOBS, place).labeled(label);
    entries.extend(text::MSG_KNOB_LABELS.into_iter().enumerate().map(knob));
    entries
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};

    use super::*;
    use crate::synth::oscillators::drum::DrumOscillators;
    use crate::synth::oscillators::editor;
    use crate::synth::oscillators::kit::KitVoiceSettings;
    use crate::synth::testing::{
        part_of, settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits,
    };

    #[test]
    fn a_drum_voices_model_is_its_machines_own() {
        let snare_gated = [
            (spec::MACHINE, Data::text(spec::SNARE)),
            (spec::SNARE_MODEL, Data::text(spec::GATED)),
        ];
        let snare = DrumOscillators::from_data(&part_of(spec::DRUM, &snare_gated));
        assert_eq!(model_of(&snare), spec::GATED);
        let hats = part_of(spec::DRUM, &[(spec::MACHINE, Data::text(spec::HATS))]);
        assert_eq!(model_of(&DrumOscillators::from_data(&hats)), "", "the hats have no Model");
    }

    #[test]
    fn every_setting_of_a_drum_and_of_a_kits_voice_keeps_what_is_set_and_leaves_its_start_out() {
        let drum = editor(spec::DRUM).expect("the drum's editor");
        settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
            spec::DRUM,
            &drum,
        );
        settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
            spec::KIT,
            &SavedObjectAccess::of::<KitVoiceSettings>(),
        );
    }
}
