// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of MechaDrum's voices, which it has alone on a drum track and as one of a kit's: its settings, declared once,
//! and their entries in their one order, which both objects list.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::listed_word::ListedWordKind;
use llamatron_core::editing::kinds::whole_list::WholeListKind;
use llamatron_core::editing::setting::Setting;
use llamatron_midi::MAX_CC_VALUE;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::text;
use crate::constants::spec;
use crate::declared;
use crate::drums::machines::{self, machine, model_names};

/// Every Choke a voice may take, as the file writes it: none, then the groups 1 to 16.
static CHOKE_GROUPS: [i64; 17] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
/// Where each knob starts, in the middle of its range.
const KNOB_START: i64 = 64;
const KNOB_COUNT: usize = text::MSG_KNOB_LABELS.len();

pub static MACHINE: Setting<ListedWordKind> =
    Setting::new(spec::MACHINE, text::MSG_MACHINE, ListedWordKind::built(machines::offered))
        .defaulting_to(spec::KICK);
pub(crate) static KICK_MODEL: Setting<ListedWordKind> =
    model(spec::KICK_MODEL, || model_names(spec::KICK));
pub(crate) static SNARE_MODEL: Setting<ListedWordKind> =
    model(spec::SNARE_MODEL, || model_names(spec::SNARE));
pub(crate) static CLAP_MODEL: Setting<ListedWordKind> =
    model(spec::CLAP_MODEL, || model_names(spec::CLAP));
pub(crate) static RIM_MODEL: Setting<ListedWordKind> =
    model(spec::RIM_MODEL, || model_names(spec::RIM));
pub(crate) static TOM_MODEL: Setting<ListedWordKind> =
    model(spec::TOM_MODEL, || model_names(spec::TOM));

/// The Model of a machine, starting on its first, offering the models its machine registers.
const fn model(
    name: &'static str,
    models: fn() -> &'static [(&'static str, &'static str)],
) -> Setting<ListedWordKind> {
    Setting::new(name, text::MSG_MODEL, ListedWordKind::built(models))
}

/// A Choke as its picker shows it: "none", or its group, such as "group 3".
fn choke_shown(group: i64) -> String {
    if group == 0 {
        return text::MSG_CHOKE_NONE.to_string();
    }
    named(text::MSG_CHOKE_GROUP, &[(fill::NUMBER, group.into())])
}

/// The group whose drums choke it, chosen among none and each group.
pub static CHOKE: Setting<ListedNumberKind> =
    declared::steps(spec::CHOKE, text::MSG_CHOKE, &CHOKE_GROUPS, choke_shown);
pub static OVERLAP: Setting<FlagKind> = Setting::new(spec::OVERLAP, text::MSG_OVERLAP, FlagKind);
/// The machine's knobs, each a gauge.
pub static KNOBS: Setting<WholeListKind> =
    Setting::new(spec::KNOBS, text::MSG_KNOBS, WholeListKind::of(KNOB_COUNT, 0, MAX_CC_VALUE))
        .drawn(ControlKind::GAUGE)
        .defaulting_to(&[KNOB_START; KNOB_COUNT]);

/// The word of a voice's machine's Model; empty for a machine with none.
pub fn model_of(voice: &impl HasSettings) -> &'static str {
    let model = machine(voice.get(&MACHINE)).and_then(|machine| machine.model);
    model.map_or("", |model| voice.get(model))
}

/// The name of a voice's machine's Model, as its picker shows it; empty for a machine with none.
pub fn shown_model_of(voice: &impl HasSettings) -> &'static str {
    let (machine, model) = (voice.get(&MACHINE), model_of(voice));
    let names = model_names(machine);
    names.iter().find(|(word, _)| *word == model).map_or("", |(_, shown)| shown)
}

/// The recipe of a voice's machine and its model, or none for a machine there is not.
pub fn recipe_of(voice: &impl HasSettings) -> &'static str {
    machine(voice.get(&MACHINE)).map_or("", |machine| machine.recipe(model_of(voice)))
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
    let knob = |(place, label)| ObjectSetting::index(&KNOBS, place).labeled(label);
    entries.extend(text::MSG_KNOB_LABELS.into_iter().enumerate().map(knob));
    entries
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::allowed::KindValues;
    use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
    use llamatron_core::editing::kind::ValueKind;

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

    /// Choke is chosen among none and the groups, each written to the file as its number, as before it was a choice.
    #[test]
    fn a_drums_choke_offers_none_then_each_group_written_as_its_number() {
        let KindValues::Listed(offered) = CHOKE.kind().offered() else {
            panic!("Choke offers a list");
        };
        let shown: Vec<&str> = offered.iter().map(|choice| choice.label.as_str()).collect();
        let (first_group, last_group) = ("group 1", "group 16");
        assert_eq!(shown.first(), Some(&text::MSG_CHOKE_NONE));
        assert_eq!(shown.get(1), Some(&first_group));
        assert_eq!(shown.last(), Some(&last_group));
        let third = 3;
        assert_eq!(CHOKE.taken(&Data::whole(third)).ok(), Some(third));
        assert!(CHOKE.taken(&Data::whole(CHOKE_GROUPS.len() as i64)).is_err());
        assert_eq!(CHOKE.default_value(), 0, "none is where a voice starts");
    }

    #[test]
    fn every_setting_of_a_kits_voice_keeps_what_is_set_and_leaves_its_start_out() {
        settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
            spec::KIT,
            &SavedObjectAccess::of::<KitVoiceSettings>(),
        );
    }
}
