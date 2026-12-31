// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The global settings: what applies to every set the program opens and no set's file contains, namely where the sound
//! comes out, what a MIDI keyboard plugged into the computer does, how large the window's type is, whether its legend is
//! shown and the color of its display; their layout on the tabs Audio and MIDI, what they start as, and their file's
//! text; and beside them the computer's MIDI devices.

pub mod audio_output;
pub mod glass_color;
pub mod legend;
pub mod midi_input;
pub mod midi_marks;
pub mod type_size;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::{errors, labels};
use llamatron_synthesis::constants::systems::HAS_EXTERNAL_MIDI;

use self::audio_output::audio_output_entries;
use self::glass_color::glass_color_entry;
use self::legend::legend_entry;
use self::midi_input::{midi_input_entries, AUDITION_VELOCITY, STARTING_AUDITION_VELOCITY};
use self::type_size::type_size_entry;
use crate::constants::tabs;
use crate::file::data::loading::load;
use crate::file::writing::dump_settings;
use crate::objects::midi_devices::MidiDevices;
use crate::objects::setlist::SongFileError;

/// The global settings, as the program has them and as their file saves them, and the computer's MIDI devices, which a
/// file of their own saves.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobalSettings {
    settings: Settings,
    midi_devices: MidiDevices,
}

impl GlobalSettings {
    /// The global settings as they start where no file holds them yet: each at its default, Audition velocity at 100
    /// (3556 A).
    pub fn new() -> GlobalSettings {
        let mut global = GlobalSettings::of(Settings::default());
        // The starting velocity lies within every velocity's range, so Audition velocity never refuses it.
        global.set(&AUDITION_VELOCITY, Some(STARTING_AUDITION_VELOCITY)).ok();
        global
    }

    /// The global settings a file's text holds, each value read as its setting takes it, one that cannot be used taking
    /// the nearest value its setting allows or playing its default; refused where the text is not settings.
    pub fn read_text(text: &str) -> Result<GlobalSettings, SongFileError> {
        GlobalSettings::from_data(&load(text)?)
    }

    /// The global settings some data holds, as `read_text` reads them; an empty file's none holding no setting.
    pub fn from_data(data: &Data) -> Result<GlobalSettings, SongFileError> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(SongFileError::plain(errors::ERR_NOT_GLOBAL_SETTINGS.to_string()));
        }
        Ok(GlobalSettings::of(GlobalSettings::settings_layout().settings_of(&data)))
    }

    /// Their data: each setting written as its data writes it, in the file's order.
    pub fn to_data(&self) -> Data {
        Data::Map(GlobalSettings::settings_layout().written(&self.settings))
    }

    /// The text of their file.
    pub fn to_text(&self) -> String {
        dump_settings(&self.to_data())
    }

    /// The computer's MIDI devices.
    pub fn midi_devices(&self) -> &MidiDevices {
        &self.midi_devices
    }

    /// The computer's MIDI devices, to change.
    pub fn midi_devices_mut(&mut self) -> &mut MidiDevices {
        &mut self.midi_devices
    }

    /// The global settings beside other MIDI devices, as the devices' file lists them.
    pub fn with_midi_devices(self, midi_devices: MidiDevices) -> GlobalSettings {
        GlobalSettings { midi_devices, ..self }
    }
}

impl Default for GlobalSettings {
    fn default() -> GlobalSettings {
        GlobalSettings::new()
    }
}

impl HasSettings for GlobalSettings {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for GlobalSettings {
    fn of(settings: Settings) -> GlobalSettings {
        GlobalSettings { settings, midi_devices: MidiDevices::default() }
    }

    fn layout() -> ObjectLayout<GlobalSettings> {
        layout_on(HAS_EXTERNAL_MIDI)
    }
}

/// The global settings in their file's order, and the tabs of a system that has external MIDI or not: Audio, and MIDI
/// where the system has external MIDI. The type's size, whether the legend is shown and the display's color are on no
/// tab.
fn layout_on(has_external_midi: bool) -> ObjectLayout<GlobalSettings> {
    let groups = [
        (tabs::AUDIO, labels::MSG_AUDIO_OUTPUT_HEADING, audio_output_entries(), true),
        (tabs::MIDI_INPUT, labels::MSG_MIDI_INPUT_HEADING, midi_input_entries(), has_external_midi),
    ];
    let mut filed = Vec::new();
    let mut shown_tabs = Vec::new();
    for (tab, heading, entries, is_shown) in groups {
        if is_shown {
            let settings = entries.iter().map(ObjectSetting::id).collect();
            shown_tabs.push(SettingsTab::new(tab, vec![(heading, settings)]));
        }
        filed.extend(entries);
    }
    filed.extend([type_size_entry(), legend_entry(), glass_color_entry()]);
    shown_tabs.into_iter().fold(ObjectLayout::filed(filed), ObjectLayout::with_tab)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The global settings have the tab MIDI only on a system that has external MIDI, and Audio on each.
    #[test]
    fn the_midi_tab_shows_where_the_system_has_external_midi() {
        let (audio, midi) = (tabs::AUDIO, tabs::MIDI_INPUT);
        for (has_external_midi, shown) in [(true, vec![audio, midi]), (false, vec![audio])] {
            let placed = layout_on(has_external_midi).tab_placements();
            let names: Vec<_> = placed.iter().map(|tab| tab.name).collect();
            assert_eq!(names, shown, "external MIDI: {has_external_midi}");
        }
    }
}
