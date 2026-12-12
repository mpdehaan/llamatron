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
use crate::drums::machines::{machine, machine_names, model_names};

/// The highest choke group; and where each knob starts, in the middle of its range.
const MOST_CHOKE: i64 = 16;
const KNOB_START: i64 = 64;
const KNOB_COUNT: usize = text::MSG_KNOB_LABELS.len();

pub static MACHINE: SettingDeclaration<WordListKind> =
    SettingDeclaration::new(spec::MACHINE, text::MSG_MACHINE, WordListKind::built(machine_names))
        .defaulting_to(spec::KICK);
pub(crate) static KICK_MODEL: SettingDeclaration<WordListKind> =
    model(spec::KICK_MODEL, || model_names(spec::KICK));
pub(crate) static SNARE_MODEL: SettingDeclaration<WordListKind> =
    model(spec::SNARE_MODEL, || model_names(spec::SNARE));
pub(crate) static CLAP_MODEL: SettingDeclaration<WordListKind> =
    model(spec::CLAP_MODEL, || model_names(spec::CLAP));
pub(crate) static RIM_MODEL: SettingDeclaration<WordListKind> =
    model(spec::RIM_MODEL, || model_names(spec::RIM));
pub(crate) static TOM_MODEL: SettingDeclaration<WordListKind> =
    model(spec::TOM_MODEL, || model_names(spec::TOM));

/// The Model of a machine, starting on its first, offering the models its machine registers.
const fn model(
    name: &'static str,
    models: fn() -> &'static [(&'static str, &'static str)],
) -> SettingDeclaration<WordListKind> {
    SettingDeclaration::new(name, text::MSG_MODEL, WordListKind::built(models))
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

/// The word of a voice's machine's Model; empty for a machine with none.
pub fn model_of(voice: &impl HasSettings) -> &'static str {
    let model = machine(voice.get(&MACHINE)).and_then(|machine| machine.model);
    model.map_or("", |model| voice.get(model))
}

/// A drum voice's entries in its file's order, for a drum track's voice and each of a kit's: its Machine, the Model of
/// each machine with one, shown while that machine is chosen, its Choke, its Overlap, and a gauge for each knob.
pub(crate) fn entries<O: HasSettings>() -> Vec<ObjectSetting<O>> {
    let mut entries = vec![
        ObjectSetting::of(&MACHINE),
        ObjectSetting::of(&KICK_MODEL)
            .not_cleared()
            .when(|voice: &O| voice.get(&MACHINE) == spec::KICK),
        ObjectSetting::of(&SNARE_MODEL)
            .not_cleared()
            .when(|voice: &O| voice.get(&MACHINE) == spec::SNARE),
        ObjectSetting::of(&CLAP_MODEL)
            .not_cleared()
            .when(|voice: &O| voice.get(&MACHINE) == spec::CLAP),
        ObjectSetting::of(&RIM_MODEL)
            .not_cleared()
            .when(|voice: &O| voice.get(&MACHINE) == spec::RIM),
        ObjectSetting::of(&TOM_MODEL)
            .not_cleared()
            .when(|voice: &O| voice.get(&MACHINE) == spec::TOM),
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
    fn every_setting_of_a_kits_voice_keeps_what_is_set_and_leaves_its_start_out() {
        settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
            spec::KIT,
            &SavedObjectAccess::of::<KitVoiceSettings>(),
        );
    }
}
