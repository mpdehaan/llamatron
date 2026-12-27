// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where llamatron's sound comes out, as the global settings store it: the computer's sound output device, the pair of
//! its outputs that plays, and how many samples it takes at once; each declared once, with the computer's devices that
//! the fields offer.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasSettings as _, ObjectSetting};
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::{errors, fill, labels, named, synths};

use super::GlobalSettings;
use crate::file::constants::file_format::GlobalWords;
use crate::objects::computer_devices::{
    pair_label, shown_sound_device, sound_device_choices, ConnectedSoundDevice, AUDIO_OUTPUTS,
    FIRST_PAIR, HIGHEST_PAIR,
};

/// The sound output device that plays, by its name; the computer's default where it is left out.
pub static AUDIO_OUTPUT: Setting<TypedTextKind> =
    Setting::optional(GlobalWords::AUDIO_OUTPUT, synths::MSG_DEVICE_LABEL, TypedTextKind)
        .error_text(errors::ERR_AUDIO_OUTPUT_NOT_TEXT);
/// The pair of the device's outputs that plays, counted from 1, such as 2 for its outputs 3 and 4.
pub static AUDIO_OUTPUT_PAIR: Setting<WholeKind> = Setting::new(
    GlobalWords::AUDIO_OUTPUT_PAIR,
    labels::MSG_OUTPUTS_LABEL,
    WholeKind::between(FIRST_PAIR, HIGHEST_PAIR),
)
.defaulting_to(FIRST_PAIR)
.error_text(errors::ERR_BAD_AUDIO_OUTPUT_PAIR);
/// The sizes that Buffer offers, in samples, smallest first, and the one it starts at.
pub const BUFFER_SIZES: [i64; 4] = [128, 256, 512, 1024];
const STARTING_BUFFER_SIZE: i64 = 256;
/// How many samples the sound output takes at once: more leave plugins and synths more time to work them out, and are
/// heard later.
pub static AUDIO_OUTPUT_BUFFER: Setting<ListedNumberKind> = Setting::new(
    GlobalWords::AUDIO_OUTPUT_BUFFER,
    labels::MSG_BUFFER_LABEL,
    ListedNumberKind::shown_by(&BUFFER_SIZES, buffer_text),
)
.defaulting_to(STARTING_BUFFER_SIZE)
.error_text(errors::ERR_BAD_AUDIO_OUTPUT_BUFFER);

/// A buffer's size as its field shows it.
fn buffer_text(samples: i64) -> String {
    samples.to_string()
}

/// The sound output a person chose: a device by its name, the computer's default where none is named; the pair of its
/// outputs, counted from 1; and how many samples it takes at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChosenOutput {
    pub device: Option<String>,
    pub pair: i64,
    pub buffer: i64,
}

impl ChosenOutput {
    /// A device's first pair of outputs, by the device's name, with the starting buffer; the computer's default device
    /// where none is named.
    pub const fn first_pair_of(device: Option<String>) -> ChosenOutput {
        ChosenOutput { device, pair: FIRST_PAIR, buffer: STARTING_BUFFER_SIZE }
    }

    /// Its device among those connected, by its name, or the computer's default; none where it is not connected.
    pub fn device_among<'a>(
        &self,
        connected: &'a [ConnectedSoundDevice],
    ) -> Option<&'a ConnectedSoundDevice> {
        match &self.device {
            Some(name) => ConnectedSoundDevice::of_name(name, connected),
            None => connected.iter().find(|output| output.is_default),
        }
    }

    /// Its pair of outputs as a page names it on a device, such as "3 & 4"; a device with one output names it alone.
    pub fn pair_label(&self, device: Option<&ConnectedSoundDevice>) -> String {
        if device.is_some_and(|device| device.channels == 1) && self.pair == FIRST_PAIR {
            return FIRST_PAIR.to_string();
        }
        pair_label(self.pair)
    }
}

/// The Device field's choices: the computer's default, then each of its devices.
fn device_choices(global: &GlobalSettings, _: &()) -> Vec<LabeledChoice> {
    let chosen = global.own(&AUDIO_OUTPUT);
    let connected = AUDIO_OUTPUTS.connected();
    sound_device_choices(labels::MSG_SYSTEM_DEFAULT_OUTPUT, connected, chosen.as_deref())
}

/// The Device field's value: "System default" left out.
fn shown_device(global: &GlobalSettings, _: &()) -> String {
    let chosen = global.own(&AUDIO_OUTPUT);
    let connected = AUDIO_OUTPUTS.connected();
    shown_sound_device(labels::MSG_SYSTEM_DEFAULT_OUTPUT, &connected, chosen.as_deref())
}

/// The Outputs field's choices: each pair of outputs of the device chosen; the first pair where it is not connected.
fn pair_choices(global: &GlobalSettings, _: &()) -> Vec<LabeledChoice> {
    let connected = AUDIO_OUTPUTS.connected();
    let chosen = global.audio_output();
    let device = chosen.device_among(&connected);
    let pairs = FIRST_PAIR..=device.map_or(FIRST_PAIR, ConnectedSoundDevice::pairs);
    let choice = |pair| {
        let output = ChosenOutput { pair, ..chosen.clone() };
        LabeledChoice::of(PlainValue::Whole(pair), output.pair_label(device))
    };
    pairs.map(choice).collect()
}

/// The Outputs field's value: the pair of outputs, "(not connected)" after a pair that the device chosen does not have.
fn shown_pair(global: &GlobalSettings, _: &()) -> String {
    let connected = AUDIO_OUTPUTS.connected();
    let chosen = global.audio_output();
    let device = chosen.device_among(&connected);
    let label = chosen.pair_label(device);
    match device {
        Some(device) if !device.has_pair(chosen.pair) => {
            named(labels::MSG_OUTPUTS_NOT_CONNECTED, &[(fill::NAME, label.into())])
        }
        _ => label,
    }
}

/// The Audio Output group's rows, in its column's order.
pub(super) fn audio_output_entries() -> Vec<ObjectSetting<GlobalSettings, ()>> {
    vec![
        ObjectSetting::through(&AUDIO_OUTPUT, GlobalSettings::choose_audio_device)
            .offering(device_choices)
            .shown_by(shown_device),
        ObjectSetting::of(&AUDIO_OUTPUT_PAIR).offering(pair_choices).shown_by(shown_pair),
        ObjectSetting::of(&AUDIO_OUTPUT_BUFFER),
    ]
}

impl GlobalSettings {
    /// The sound output chosen.
    pub fn audio_output(&self) -> ChosenOutput {
        ChosenOutput {
            device: self.own(&AUDIO_OUTPUT),
            pair: self.get(&AUDIO_OUTPUT_PAIR),
            buffer: self.get(&AUDIO_OUTPUT_BUFFER),
        }
    }

    /// Choose the sound output device, by its name, or the computer's default; another device plays its first pair of
    /// outputs.
    fn choose_audio_device(&mut self, device: Option<String>) -> Result<(), ValueError> {
        if device != self.own(&AUDIO_OUTPUT) {
            self.unset(&AUDIO_OUTPUT_PAIR);
        }
        self.set(&AUDIO_OUTPUT, device)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_math::constants::units::PAIR;

    use super::*;

    const SPEAKERS: &str = "Speakers";
    const INTERFACE: &str = "Interface";
    /// A device that is not connected.
    const UNPLUGGED: &str = "Headphones";
    /// The interface's outputs, its pairs' labels, and a pair past its last, by its number and its label.
    const INTERFACE_OUTPUTS: usize = 6;
    const INTERFACE_PAIRS: [&str; 3] = ["1 & 2", "3 & 4", "5 & 6"];
    const ABSENT_PAIR: (i64, &str) = (4, "7 & 8 (not connected)");

    /// A device that is not the default, by the name it is shown by and its own, with so many outputs.
    fn output_named(name: &str, own_name: &str, outputs: usize) -> ConnectedSoundDevice {
        ConnectedSoundDevice {
            id: name.to_string(),
            name: name.to_string(),
            own_name: own_name.to_string(),
            channels: outputs,
            is_default: false,
        }
    }

    /// The computer's outputs as these tests list them: its speakers, the default, and an interface.
    fn stand_in_outputs() -> Vec<ConnectedSoundDevice> {
        let speakers = output_named(SPEAKERS, SPEAKERS, PAIR);
        vec![
            ConnectedSoundDevice { is_default: true, ..speakers },
            output_named(INTERFACE, INTERFACE, INTERFACE_OUTPUTS),
        ]
    }

    /// Global settings with a device chosen, by its name, the computer's outputs listed.
    fn with_device(device: Option<&str>) -> GlobalSettings {
        AUDIO_OUTPUTS.list_with(stand_in_outputs);
        let mut global = GlobalSettings::new();
        global.choose_audio_device(device.map(str::to_string)).expect("a device's name");
        global
    }

    fn labels_of(choices: Vec<LabeledChoice>) -> Vec<String> {
        choices.into_iter().map(|choice| choice.label).collect()
    }

    /// Device offers the computer's default first, then each device by name, and shows the one chosen.
    #[test]
    fn device_offers_the_computers_outputs_and_is_the_default_until_one_is_chosen() {
        let global = with_device(None);
        let offered = labels_of(device_choices(&global, &()));
        assert_eq!(offered, [labels::MSG_SYSTEM_DEFAULT_OUTPUT, INTERFACE, SPEAKERS]);
        assert_eq!(shown_device(&global, &()), labels::MSG_SYSTEM_DEFAULT_OUTPUT);
        assert_eq!(shown_device(&with_device(Some(INTERFACE)), &()), INTERFACE);
        let missing = with_device(Some(UNPLUGGED));
        assert_eq!(shown_device(&missing, &()), labels::MSG_NOT_CONNECTED);
    }

    /// Of two devices that share a name, each is chosen by its number and the first also by the name alone; a number that
    /// none has now is not connected; and a device whose own name ends in a number is chosen by that name.
    #[test]
    fn a_device_is_chosen_by_its_number_or_its_own_name() {
        let (first, second) = ("Interface (1)", "Interface (2)");
        let both = [output_named(first, INTERFACE, PAIR), output_named(second, INTERFACE, PAIR)];
        let found = |name: &str, connected: &[ConnectedSoundDevice]| {
            let chosen = ChosenOutput::first_pair_of(Some(name.to_string()));
            chosen.device_among(connected).map(|output| output.id.clone())
        };
        assert_eq!(found(first, &both).as_deref(), Some(first));
        assert_eq!(found(second, &both).as_deref(), Some(second));
        assert_eq!(found(INTERFACE, &both).as_deref(), Some(first));
        assert_eq!(found(second, &stand_in_outputs()), None, "one interface is left");
        let numbered_itself = [output_named(second, second, PAIR)];
        assert_eq!(found(second, &numbered_itself).as_deref(), Some(second));
    }

    /// Outputs offers each pair of the device chosen, the default's where none is, and starts at the first.
    #[test]
    fn outputs_offers_each_pair_of_the_device_chosen() {
        let global = with_device(Some(INTERFACE));
        assert_eq!(labels_of(pair_choices(&global, &())), INTERFACE_PAIRS);
        assert_eq!(shown_pair(&global, &()), INTERFACE_PAIRS[0]);
        let on_default = with_device(None);
        assert_eq!(labels_of(pair_choices(&on_default, &())), INTERFACE_PAIRS[..1]);
        let missing = with_device(Some(UNPLUGGED));
        assert_eq!(labels_of(pair_choices(&missing, &())), INTERFACE_PAIRS[..1]);
    }

    /// Buffer offers four sizes, starts at 256, and refuses any other.
    #[test]
    fn buffer_offers_its_sizes_and_refuses_any_other() {
        let (starting, offered, refused) = (256, [128, 256, 512, 1024], 300);
        let mut global = GlobalSettings::new();
        assert_eq!(global.audio_output().buffer, starting);
        for size in offered {
            global.set(&AUDIO_OUTPUT_BUFFER, Some(size)).expect("a size offered");
            assert_eq!(global.audio_output().buffer, size);
        }
        assert!(global.set(&AUDIO_OUTPUT_BUFFER, Some(refused)).is_err());
    }

    /// A pair that the device chosen does not have shows as not connected, and stays chosen.
    #[test]
    fn a_pair_that_the_device_lacks_shows_as_not_connected() {
        let (pair, label) = ABSENT_PAIR;
        let mut global = with_device(Some(INTERFACE));
        global.set(&AUDIO_OUTPUT_PAIR, Some(pair)).expect("a pair");
        assert_eq!(shown_pair(&global, &()), label);
        assert_eq!(global.audio_output().pair, pair);
    }

    /// Another device plays its first pair of outputs; the same device chosen again stays on its pair.
    #[test]
    fn another_device_starts_at_its_first_pair() {
        let mut global = with_device(Some(INTERFACE));
        let second = FIRST_PAIR + 1;
        global.set(&AUDIO_OUTPUT_PAIR, Some(second)).expect("a pair");
        global.choose_audio_device(Some(INTERFACE.to_string())).expect("the same device");
        assert_eq!(global.audio_output().pair, second);
        global.choose_audio_device(Some(SPEAKERS.to_string())).expect("another device");
        assert_eq!(global.audio_output(), ChosenOutput::first_pair_of(Some(SPEAKERS.to_string())));
    }

    /// A device with one output has one pair, named by that output; an odd output after the last pair is not offered.
    #[test]
    fn a_device_with_one_output_names_it_alone() {
        let device = |outputs| output_named(INTERFACE, INTERFACE, outputs);
        let chosen = ChosenOutput::first_pair_of(Some(INTERFACE.to_string()));
        let (one, three) = (device(1), device(PAIR + 1));
        assert_eq!(chosen.pair_label(Some(&one)), FIRST_PAIR.to_string());
        assert_eq!(chosen.pair_label(Some(&three)), INTERFACE_PAIRS[0]);
        assert_eq!((one.pairs(), three.pairs()), (FIRST_PAIR, FIRST_PAIR));
    }
}
