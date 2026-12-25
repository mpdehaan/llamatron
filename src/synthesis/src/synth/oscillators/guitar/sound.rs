// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the Guitar: each note a voice on the string its place names, the string vibrating by modal synthesis
//! (`modal.rs`), its hands striking and letting go (`touches.rs`), heard through the Electric mode's pickups and
//! circuit (`electric.rs`). A note on a string another voice sounds takes that voice over, so that the string goes on
//! vibrating under the new note, as one string does.

use llamatron_core::editing::described::HasSettings;

use super::electric::{CircuitState, PickupCircuit, PickupPlaces};
use super::fingering::GUITAR_STRINGS;
use super::modal::ModalString;
use super::settings::GuitarOscillators;
use super::strings::{strung, StringPhysics};
use super::touches::{Bend, GuitarHands, BEND};
use super::{
    BEND_AMOUNT, BEND_TIME, BODY, HARDNESS, LET_RING, PALM_MUTE_DEPTH, PICKUPS, PICKUP_TYPE,
    PICK_POSITION, PLAYED_WITH, STRINGS, TONE, TUNING,
};
use crate::synth::oscillators::{OscillatorSample, OscillatorState, SampledNote};

/// Millimeters in a meter, and milliseconds in a second.
const MILLIMETERS: f64 = 1_000.0;
const MILLISECONDS: f64 = 1_000.0;
/// How many samples the string goes on between workings-out of its pitch and its contacts.
const SPAN: u32 = 64;
/// The level the pickups' sum of the partials' velocities, in meters a second, plays at.
const OUTPUT_SCALE: f64 = 0.25;

/// One voice's string: the string it plays, as it vibrates, the pickups' circuit's state, whether its note is bent,
/// whether it has been let go, and the samples until its pitch and contacts are worked out again.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GuitarVoice {
    string: ModalString,
    string_index: Option<usize>,
    circuit: CircuitState,
    is_bent: bool,
    is_released: bool,
    is_silent: bool,
    span_left: u32,
}

/// The Guitar as its settings build it: its hands, its six strings and their pickups, and its circuit.
pub struct GuitarSound {
    hands: GuitarHands,
    bend: Bend,
    let_ring: bool,
    strings: [StringPhysics; GUITAR_STRINGS],
    pickups: [PickupPlaces; GUITAR_STRINGS],
    circuit: PickupCircuit,
    rate: f64,
}

impl GuitarSound {
    pub(crate) fn compiled(settings: &GuitarOscillators, rate: f64) -> GuitarSound {
        let (selection, kind) = (settings.get(&PICKUPS), settings.get(&PICKUP_TYPE));
        GuitarSound {
            hands: GuitarHands {
                played_with: settings.get(&PLAYED_WITH),
                pick_position: settings.get(&PICK_POSITION) as f64 / MILLIMETERS,
                hardness: settings.share_of(&HARDNESS),
                palm_mute_depth: settings.share_of(&PALM_MUTE_DEPTH),
                rate,
            },
            bend: Bend {
                semitones: settings.get(&BEND_AMOUNT).semitones(),
                seconds: settings.get(&BEND_TIME) as f64 / MILLISECONDS,
            },
            let_ring: settings.get(&LET_RING),
            strings: strung(settings.get(&STRINGS), settings.get(&BODY), settings.get(&TUNING)),
            pickups: std::array::from_fn(|string| PickupPlaces::new(selection, kind, string)),
            circuit: PickupCircuit::new(kind, selection, settings.share_of(&TONE), rate),
            rate,
        }
    }

    /// The semitones a pitch is from what a string's fret sounds.
    fn moved(&self, string: usize, fret: i64, pitch: f64) -> f64 {
        pitch - (self.strings[string].open_pitch + fret as f64)
    }

    /// Strike a voice's note on its string: the string set up first where the voice has none yet.
    pub(crate) fn strike(&self, state: &mut OscillatorState) {
        let Some(note) = state.placed else {
            return;
        };
        let index = note.place.lane().min(GUITAR_STRINGS - 1);
        let voice = &mut state.guitar;
        if voice.string_index != Some(index) {
            voice.string = ModalString::new(self.strings[index], self.pickups[index], self.rate);
            voice.string_index = Some(index);
            voice.circuit = CircuitState::default();
        }
        voice.string.move_pitch(self.moved(index, note.place.position(), note.pitch));
        self.hands.strike(&mut voice.string, &note);
        voice.is_bent = note.techniques.has(BEND);
        voice.is_released = false;
        voice.is_silent = false;
        voice.span_left = 0;
    }

    /// A voice's string given this Guitar's strings and pickups, as a live edit changes them.
    pub(crate) fn carry(&self, state: &mut OscillatorState) {
        let voice = &mut state.guitar;
        if let Some(index) = voice.string_index {
            voice.string.restring(self.strings[index], self.pickups[index]);
        }
    }

    /// A voice's next sample: its string let go once its note is, unless strings ring, and turned by a sample, through
    /// the pickups' circuit.
    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> OscillatorSample {
        let voice = &mut state.guitar;
        let Some(index) = voice.string_index else {
            return OscillatorSample::ending((0.0, true));
        };
        let is_let_go = note.released.is_some_and(|released| note.seconds >= released);
        if is_let_go && !voice.is_released && !self.let_ring {
            voice.is_released = true;
            self.hands.release(&mut voice.string);
        }
        if voice.span_left == 0 {
            voice.span_left = SPAN;
            voice.string.follow(SPAN);
            let fret = voice.string.fret();
            let bent = if voice.is_bent { self.bend.raised_at(note.seconds) } else { 0.0 };
            voice.string.move_pitch(self.moved(index, fret, note.pitch + note.moves.pitch + bent));
            voice.is_silent = !voice.string.is_sounding();
        }
        voice.span_left -= 1;
        let out = self.circuit.process(&mut voice.circuit, voice.string.next() * OUTPUT_SCALE);
        OscillatorSample::ending((out, voice.is_silent))
    }
}
