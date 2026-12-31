// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a test of a sound plays: a built-in sound with the submixer and the pan beside it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_synthesis::instrument_spec::{InstrumentSpec, SetGiven, PAN};
use llamatron_synthesis::synth::sound::SynthSound;

/// The MIDI note that every test's drums play at their own pitch on.
const DRUMS_FROM: i64 = 36;

#[derive(Clone, Debug)]
pub struct PlayedInstrument {
    sound: SynthSound,
    placing: InstrumentSpec,
}

impl PlayedInstrument {
    /// A sound in the first submixer and the middle, as an instrument starts.
    pub fn new(sound: &Data) -> PlayedInstrument {
        let placing = InstrumentSpec::from_data(&Data::map_of(Vec::new()));
        PlayedInstrument { sound: SynthSound::from_data(sound), placing }
    }

    /// The sound of an object that has a submixer and a pan of its own, such as the model's instrument.
    pub fn from_instrument(sound: SynthSound, instrument: &impl HasSettings) -> PlayedInstrument {
        let placing = InstrumentSpec::from_data(&instrument.settings().to_data());
        PlayedInstrument { sound, placing }
    }

    pub fn sound(&self) -> &SynthSound {
        &self.sound
    }

    pub fn with_sound(&self, sound: &Data) -> PlayedInstrument {
        PlayedInstrument { sound: SynthSound::from_data(sound), placing: self.placing.clone() }
    }

    pub fn with_part_value(&self, part: &str, name: &str, value: Data) -> PlayedInstrument {
        let mut sound = self.sound.clone();
        sound.set_part_value(part, name, value);
        self.with_sound(&sound.to_data())
    }

    pub fn with_pan(&self, percent: i64) -> PlayedInstrument {
        let mut panned = self.clone();
        panned.placing.set(&PAN, Some(percent)).expect("a pan it takes");
        panned
    }

    /// What the backend compiles the instrument from, in a set that has the lines given.
    pub fn spec(&self, lines: &[&str]) -> Data {
        let words = lines.iter().map(|line| line.to_string()).collect();
        let given = SetGiven { drums_from: DRUMS_FROM, words, effect_blocks: None };
        InstrumentSpec::written(&self.sound, &self.placing, given)
            .expect("a test's drums sound from a MIDI note")
    }
}
