// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of MechaDrum's voices, which it has alone on a drum track and as one of a kit's: its settings, and the voice as
//! an object with its rows, written once for both.

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::shown::Visibility;
use llamatron_core::editing::value::ValueAccess;
use llamatron_midi::MAX_CC_VALUE;
use llamatron_strings::synths;

use super::text;
use crate::constants::spec;
use crate::settings::{Flag, Listed, Whole, Written};
use crate::{Control, Preset, Setting};

pub static MACHINE: Setting = Setting::new(
    spec::MACHINE,
    text::MSG_MACHINE,
    Control::choice(
        &[
            spec::CLAP,
            spec::COWBELL,
            spec::HATS,
            spec::KARPLUS,
            spec::KICK,
            spec::RIM,
            spec::SNARE,
            spec::TOM,
        ],
        &text::MSG_DRUM_MACHINE_NAMES,
    ),
    Preset::Text(spec::KICK),
);
pub static KICK_MODEL: Setting = model(
    spec::KICK_MODEL,
    &[spec::SINE, spec::HARD, spec::HELD, spec::MORPH],
    &text::MSG_KICK_MODEL_NAMES,
);
pub static SNARE_MODEL: Setting =
    model(spec::SNARE_MODEL, &[spec::CLASSIC, spec::GATED], &text::MSG_SNARE_MODEL_NAMES);
pub static CLAP_MODEL: Setting =
    model(spec::CLAP_MODEL, &[spec::LOOSE, spec::EVEN], &text::MSG_CLAP_MODEL_NAMES);
pub static RIM_MODEL: Setting =
    model(spec::RIM_MODEL, &[spec::PLAIN, spec::CLIPPED], &text::MSG_RIM_MODEL_NAMES);
pub static TOM_MODEL: Setting =
    model(spec::TOM_MODEL, &[spec::SKIN, spec::TRIANGLE], &text::MSG_TOM_MODEL_NAMES);

/// The Model of a machine, starting on its first.
const fn model(
    key: &'static str,
    models: &'static [&'static str],
    names: &'static [&'static str],
) -> Setting {
    Setting::new(key, text::MSG_MODEL, Control::choice(models, names), Preset::Text(models[0]))
}

pub static CHOKE: Setting = Setting::new(
    spec::CHOKE,
    text::MSG_CHOKE,
    Control::Bounded {
        lowest: 0,
        highest: 16,
        unit: synths::MSG_NUMBER_SHOWN,
        zero: Some(spec::NONE),
    },
    Preset::Whole(0),
);
pub static OVERLAP: Setting = Setting::off(spec::OVERLAP, text::MSG_OVERLAP);

/// The machine's five knobs, each a gauge.
pub static KNOBS: Setting = Setting::new(
    spec::KNOBS,
    text::MSG_KNOBS,
    Control::Gauges { highest: MAX_CC_VALUE, labels: &text::MSG_KNOB_LABELS },
    Preset::List(&[
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
        Preset::Whole(64),
    ]),
);

/// How many machines have a Model: the kick, snare, clap, rim and tom.
const MODELLED_COUNT: usize = 5;

/// The machines that have a Model, each with its Model's setting, in the description's order.
const MODELLED: [(&str, &Setting); MODELLED_COUNT] = [
    (spec::KICK, &KICK_MODEL),
    (spec::SNARE, &SNARE_MODEL),
    (spec::CLAP, &CLAP_MODEL),
    (spec::RIM, &RIM_MODEL),
    (spec::TOM, &TOM_MODEL),
];

/// The machine's knobs as its voice holds them: what the data stores, if anything, the description giving their
/// defaults and highest.
#[derive(Clone, Debug, PartialEq)]
pub struct Knobs {
    own: Option<Vec<i64>>,
}

impl Knobs {
    fn read(data: &Data) -> Knobs {
        let held = data.get(KNOBS.key).and_then(Data::as_list);
        let numbers =
            held.map(|items| items.iter().map(Data::as_i64).collect::<Option<Vec<i64>>>());
        Knobs { own: numbers.flatten() }
    }

    /// Each knob's default, from 0 to the highest.
    fn defaults() -> Vec<i64> {
        let Preset::List(items) = KNOBS.default else {
            return Vec::new();
        };
        items.iter().copied().filter_map(Preset::whole).collect()
    }

    /// Every knob as it plays: what the voice holds, else the defaults.
    pub fn played(&self) -> Vec<i64> {
        self.own.clone().unwrap_or_else(Knobs::defaults)
    }

    /// The knobs as the voice's data writes them, none where it leaves them out. A hit's noise is seeded from the knobs
    /// as written, so a voice that leaves them out is heard apart from one that writes the same values.
    pub fn as_written(&self) -> Vec<i64> {
        self.own.clone().unwrap_or_default()
    }

    /// The knob at a place as it plays; 0 past the last.
    pub fn knob(&self, place: usize) -> i64 {
        self.played().get(place).copied().unwrap_or(0)
    }

    /// Stores a knob, refused past its highest; None puts it back to its default.
    pub fn set(&mut self, place: usize, value: Option<i64>) -> Result<(), Refusal> {
        let mut knobs = self.played();
        let Some(knob) = knobs.get_mut(place) else {
            return Ok(());
        };
        let value = match value {
            Some(value) => KNOBS.checked_whole(value)?,
            None => Knobs::defaults().get(place).copied().unwrap_or(0),
        };
        *knob = value;
        self.own = (knobs != Knobs::defaults()).then_some(knobs);
        Ok(())
    }

    fn write(&self, written: &mut Written) {
        let held = self.own.as_ref().filter(|knobs| **knobs != Knobs::defaults());
        let list = held.map(|knobs| Data::List(knobs.iter().copied().map(Data::whole).collect()));
        written.extend(list.map(|list| (KNOBS.key, list)));
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrumVoiceSettings {
    machine: Listed,
    models: [Listed; MODELLED_COUNT],
    choke: Whole,
    overlap: Flag,
    knobs: Knobs,
}

impl DrumVoiceSettings {
    /// The voice as its data holds it.
    pub fn read(data: &Data) -> DrumVoiceSettings {
        DrumVoiceSettings {
            machine: Listed::read(&MACHINE, data),
            models: MODELLED.map(|(_, setting)| Listed::read(setting, data)),
            choke: Whole::read(&CHOKE, data),
            overlap: Flag::read(&OVERLAP, data),
            knobs: Knobs::read(data),
        }
    }

    /// The word of its Machine.
    pub fn machine(&self) -> &'static str {
        self.machine.played()
    }

    pub fn set_machine(&mut self, machine: Option<&str>) -> Result<(), Refusal> {
        self.machine.set(machine)
    }

    /// The word of its machine's Model; empty for a machine with none.
    pub fn model(&self) -> &'static str {
        let place = MODELLED.iter().position(|(machine, _)| *machine == self.machine());
        place.map_or("", |place| self.models[place].played())
    }

    /// Stores the Model of the machine of a place among those with one.
    fn set_model(&mut self, place: usize, model: Option<&str>) -> Result<(), Refusal> {
        match self.models.get_mut(place) {
            Some(held) => held.set(model),
            None => Ok(()),
        }
    }

    /// The group whose drums choke it; 0 for none.
    pub fn choke(&self) -> i64 {
        self.choke.played()
    }

    pub fn set_choke(&mut self, group: Option<i64>) -> Result<(), Refusal> {
        self.choke.set(group)
    }

    /// Whether its hits overlap rather than cut each other off.
    pub fn overlap(&self) -> bool {
        self.overlap.played()
    }

    pub fn set_overlap(&mut self, overlap: Option<bool>) {
        self.overlap.set(overlap);
    }

    pub fn knobs(&self) -> &Knobs {
        &self.knobs
    }

    pub fn set_knob(&mut self, place: usize, value: Option<i64>) -> Result<(), Refusal> {
        self.knobs.set(place, value)
    }

    /// Adds its settings to a part's data, each one it holds at anything but its default.
    pub fn write(&self, written: &mut Written) {
        self.machine.write(written);
        for model in &self.models {
            model.write(written);
        }
        self.choke.write(written);
        self.overlap.write(written);
        self.knobs.write(written);
    }
}

/// How an object holding a drum voice reaches it, for the voice's rows.
pub struct VoiceAccess<O> {
    pub get: fn(&O) -> &DrumVoiceSettings,
    pub get_mut: fn(&mut O) -> &mut DrumVoiceSettings,
}

impl<O> Clone for VoiceAccess<O> {
    fn clone(&self) -> VoiceAccess<O> {
        *self
    }
}

impl<O> Copy for VoiceAccess<O> {}

/// Rows of a drum voice, held by an object that reaches it through the access given.
pub struct VoiceRows<O> {
    pub machine_and_models: Vec<SettingRow<O, ()>>,
    pub choke: SettingRow<O, ()>,
    pub overlap: SettingRow<O, ()>,
    pub knobs: Vec<SettingRow<O, ()>>,
}

/// A drum voice's rows, written once for a drum track's voice and for each of a kit's: its Machine, the Model of each
/// machine with one, shown while that machine is chosen, its Choke, its Overlap, and a gauge for each knob.
pub fn voice_rows<O: 'static>(voice: &DrumVoiceSettings, access: VoiceAccess<O>) -> VoiceRows<O> {
    let VoiceAccess { get, get_mut } = access;
    let mut machine_and_models = vec![voice
        .machine
        .row(move |o: &O| &get(o).machine, move |o, v| get_mut(o).set_machine(v))];
    for (place, (machine, _)) in MODELLED.iter().enumerate() {
        let mut row = voice.models[place]
            .row(move |o: &O| &get(o).models[place], move |o, v| get_mut(o).set_model(place, v));
        let machine = *machine;
        row.shown = Visibility::when(move |o: &O| get(o).machine() == machine);
        machine_and_models.push(row);
    }
    let choke = voice.choke.row(move |o: &O| &get(o).choke, move |o, v| get_mut(o).set_choke(v));
    let overlap =
        voice.overlap.row(move |o: &O| &get(o).overlap, move |o, v| get_mut(o).set_overlap(v));
    let Control::Gauges { labels, .. } = KNOBS.control else {
        return VoiceRows { machine_and_models, choke, overlap, knobs: Vec::new() };
    };
    let knobs =
        labels.iter().enumerate().map(|(place, label)| knob_row(access, place, label)).collect();
    VoiceRows { machine_and_models, choke, overlap, knobs }
}

/// The row of one knob, labeled as its gauge is.
fn knob_row<O: 'static>(
    access: VoiceAccess<O>,
    place: usize,
    label: &'static str,
) -> SettingRow<O, ()> {
    let VoiceAccess { get, get_mut } = access;
    let value = ValueAccess::of(
        move |o: &O| get(o).knobs.own.as_ref().and_then(|knobs| knobs.get(place).copied()),
        move |o: &mut O, knob: Option<i64>| get_mut(o).set_knob(place, knob),
        move |o: &O| get(o).knobs.knob(place),
    );
    let mut row = KNOBS.row(value);
    row.label = label;
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drum_voices_knobs_store_only_what_differs_from_their_defaults() {
        let mut voice = DrumVoiceSettings::read(&Data::Map(Vec::new()));
        let (place, turned, past_the_top) = (2, 100, 128);
        assert!(voice.set_knob(place, Some(turned)).is_ok());
        assert!(voice.set_knob(place, Some(past_the_top)).is_err());
        assert_eq!(voice.knobs().knob(place), turned);
        let mut written = Written::new();
        voice.write(&mut written);
        assert_eq!(written.len(), 1, "{written:?}");
        assert!(voice.set_knob(place, None).is_ok());
        let mut cleared = Written::new();
        voice.write(&mut cleared);
        assert!(cleared.is_empty(), "{cleared:?}");
    }

    /// A voice that leaves its knobs out plays them at their defaults, yet writes none, from which a hit seeds its
    /// noise apart from a voice that writes the same values.
    #[test]
    fn a_drum_voice_that_leaves_its_knobs_out_writes_none_and_plays_their_defaults() {
        let left_out = DrumVoiceSettings::read(&Data::Map(Vec::new()));
        assert!(left_out.knobs().as_written().is_empty());
        assert_eq!(left_out.knobs().played(), Knobs::defaults());
        let written = DrumVoiceSettings::read(&Data::Map(vec![(
            Data::text(spec::KNOBS),
            Data::List(Knobs::defaults().into_iter().map(Data::whole).collect()),
        )]));
        assert_eq!(written.knobs().as_written(), Knobs::defaults());
    }

    #[test]
    fn a_drum_voices_model_is_its_machines_own() {
        let snare = DrumVoiceSettings::read(&Data::Map(vec![
            (Data::text(spec::MACHINE), Data::text(spec::SNARE)),
            (Data::text(spec::SNARE_MODEL), Data::text(spec::GATED)),
        ]));
        assert_eq!(snare.model(), spec::GATED);
        let hats = DrumVoiceSettings::read(&Data::Map(vec![(
            Data::text(spec::MACHINE),
            Data::text(spec::HATS),
        )]));
        assert_eq!(hats.model(), "", "the hats have no Model");
    }
}
