// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the Guitar: each note a voice on the string its place names, the string vibrating by modal synthesis
//! (`modal.rs`), its hands striking and letting go (`touches.rs`), heard through its mode's pickups and circuit
//! (`electric.rs`, `bass.rs`). A note on a string another voice sounds takes that voice over, so that the string goes
//! on vibrating under the new note, as one string does. A note a glide runs into on the same string is reached by the
//! finger sliding there, unplucked: on frets fret by fret, on a fretless smoothly, where a long stopped note also gains
//! a vibrato. A harmonic sounds above its stopped string by its partial's semitones.

use std::f64::consts::PI;

use llamatron_core::editing::described::HasSettings;

use super::board::BoardFeel;
use super::electric::{CircuitState, PickupCircuit, PickupPlaces};
use super::modal::ModalString;
use super::settings::GuitarOscillators;
use super::strings::StringPhysics;
use super::touches::{
    harmonic_semitones, Bend, GuitarHands, PitchTechniques, TechniqueSlots, BEND,
};
use super::{
    ALWAYS_PALM_MUTE, BEND_AMOUNT, BEND_TIME, FRETLESS, HARDNESS, LET_RING, MWAH, PALM_MUTE_DEPTH,
    PICK_POSITION,
};
use crate::dsp::{CENTS_A_SEMITONE, SECONDS_A_MINUTE};
use crate::synth::oscillators::{OscillatorSample, OscillatorState, SampledNote};
use crate::FULL_PERCENT;

/// Millimeters in a meter, and milliseconds in a second.
const MILLIMETERS: f64 = 1_000.0;
const MILLISECONDS: f64 = 1_000.0;
/// How many samples the string goes on between workings-out of its pitch and its contacts.
const SPAN: u32 = 64;
/// The level the pickups' sum of the partials' velocities, in meters a second, plays at.
const OUTPUT_SCALE: f64 = 0.25;
/// The sixteenths in a quarter note, a fretless slide taking one at the song's tempo (4307 A).
const SIXTEENTHS_A_QUARTER: f64 = 4.0;
/// A fretless's vibrato on a long stopped note: how far it swings each way, in cents, how many times a second, when
/// it starts after the note does and how long it takes to come in, in seconds.
const VIBRATO_CENTS: f64 = 10.0;
const VIBRATO_RATE: f64 = 5.0;
const VIBRATO_FROM: f64 = 0.3;
const VIBRATO_RISE: f64 = 0.3;
/// A raised cosine's middle and swing, by which a slide moves smoothly.
const RAISED_MIDDLE: f64 = 0.5;
const RAISED_SWING: f64 = 0.5;

/// The seconds a sixteenth lasts at a tempo in quarter notes a minute, a tempo below one taken as one.
fn sixteenth_seconds(tempo: f64) -> f64 {
    SECONDS_A_MINUTE / tempo.max(1.0) / SIXTEENTHS_A_QUARTER
}

/// One voice's string: the string it plays, as it vibrates, the pickups' circuit's state, whether its note is bent,
/// the techniques that move its pitch as it sounds, the semitones its note sounds above its stopped string as a
/// harmonic, the fret its note's place names, the semitones a slide into it starts from and the seconds it takes,
/// whether it has been let go, and the samples until its pitch and contacts are worked out again.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GuitarVoice {
    string: ModalString,
    string_index: Option<usize>,
    circuit: CircuitState,
    is_bent: bool,
    pitch_techniques: PitchTechniques,
    above: f64,
    fret: i64,
    slid_from: f64,
    slide_seconds: f64,
    is_released: bool,
    is_silent: bool,
    span_left: u32,
}

/// The Guitar as its settings build it: its hands, its mode's strings and their pickups, and its circuit.
pub struct GuitarSound {
    hands: GuitarHands,
    bend: Bend,
    let_ring: bool,
    is_fretless: bool,
    strings: Vec<StringPhysics>,
    pickups: Vec<PickupPlaces>,
    circuit: PickupCircuit,
    rate: f64,
}

impl GuitarSound {
    pub(crate) fn compiled(settings: &GuitarOscillators, rate: f64) -> GuitarSound {
        let table = settings.table();
        let strings = (table.strung)(settings);
        let count = strings.len();
        let pickups = (0..count).map(|string| (table.pickups)(settings, string, count)).collect();
        let is_fretless = table.can_be_fretless && settings.get(&FRETLESS);
        let mwah = settings.get(&MWAH) as f64 / FULL_PERCENT as f64;
        GuitarSound {
            hands: GuitarHands {
                played_with: settings.get(table.played_with),
                pick_position: settings.get(&PICK_POSITION) as f64 / MILLIMETERS,
                hardness: settings.share_of(&HARDNESS),
                palm_mute_depth: settings.share_of(&PALM_MUTE_DEPTH),
                rate,
                pull: table.pull,
                strings: count,
                fretless: is_fretless.then(|| BoardFeel::from_mwah(mwah)),
                techniques: TechniqueSlots::new(table.techniques),
                always_palm_mute: settings.get(&ALWAYS_PALM_MUTE),
            },
            bend: Bend {
                semitones: settings.get(&BEND_AMOUNT) as f64 / CENTS_A_SEMITONE,
                seconds: settings.get(&BEND_TIME) as f64 / MILLISECONDS,
            },
            let_ring: settings.get(&LET_RING),
            is_fretless,
            strings,
            pickups,
            circuit: (table.circuit)(settings, rate),
            rate,
        }
    }

    /// The semitones a pitch is from what a string's fret sounds.
    fn moved(&self, string: usize, fret: i64, pitch: f64) -> f64 {
        pitch - (self.strings[string].open_pitch + fret as f64)
    }

    /// Strike a voice's note on its string: the string set up first where the voice has none yet; a note slid into on
    /// a sounding string reached by the finger sliding from the note before, unplucked; a harmonic's string stopped
    /// below its pitch by its partial's semitones.
    pub(crate) fn strike(&self, state: &mut OscillatorState) {
        let Some(note) = state.placed else {
            return;
        };
        let Some(last) = self.strings.len().checked_sub(1) else {
            return;
        };
        let index = note.place.lane().min(last);
        let voice = &mut state.guitar;
        if voice.string_index != Some(index) {
            voice.string = ModalString::new(self.strings[index], self.pickups[index], self.rate);
            voice.string_index = Some(index);
            voice.circuit = CircuitState::default();
        }
        let fret = voice.string.fret();
        let is_slide = note.slid && voice.string.is_sounding();
        voice.slid_from = if is_slide { voice.string.sounded_pitch() - note.pitch } else { 0.0 };
        voice.slide_seconds = sixteenth_seconds(note.tempo);
        voice.fret = note.place.position();
        let stopped_pitch = self.strings[index].open_pitch as i64 + note.place.position();
        let harmonic = (!is_slide).then(|| self.hands.harmonic(&note, stopped_pitch)).flatten();
        voice.above = harmonic.map_or(0.0, |partial| harmonic_semitones(partial) as f64);
        if is_slide {
            voice.string.untouch(|_| true);
            if self.is_fretless {
                voice.string.lower_fingertip();
            }
            voice.string.move_pitch(self.moved(index, fret, note.pitch + voice.slid_from));
        } else {
            let stopped = note.pitch - voice.above;
            voice.string.move_pitch(self.moved(index, note.place.position(), stopped));
            self.hands.strike(&mut voice.string, &note, harmonic);
        }
        voice.is_bent = note.techniques.has(BEND);
        voice.pitch_techniques = self.hands.pitch_techniques(&note);
        voice.is_released = false;
        voice.is_silent = false;
        voice.span_left = 0;
    }

    /// A voice's string given this Guitar's strings and pickups, as a live edit changes them.
    pub(crate) fn carry(&self, state: &mut OscillatorState) {
        let voice = &mut state.guitar;
        let Some(index) = voice.string_index else {
            return;
        };
        match (self.strings.get(index), self.pickups.get(index)) {
            (Some(physics), Some(pickups)) => voice.string.restring(*physics, *pickups),
            _ => voice.string_index = None,
        }
    }

    /// The semitones a voice's slide has still to go a time after its note starts, gone by a raised cosine: on a
    /// fretless all of them, the fingertip gliding; on frets the whole frets the finger has still to pass, so that the
    /// note steps into its pitch fret by fret.
    fn slide_left(&self, voice: &GuitarVoice, seconds: f64) -> f64 {
        let along = (seconds / voice.slide_seconds).clamp(0.0, 1.0);
        let left = voice.slid_from * (RAISED_MIDDLE + RAISED_SWING * (PI * along).cos());
        if self.is_fretless {
            left
        } else {
            left.round()
        }
    }

    /// The semitones a fretless's vibrato moves a voice's note by a time after it starts: on a stopped string from its
    /// start, coming in; none on frets.
    fn fretless_vibrato(&self, voice: &GuitarVoice, seconds: f64) -> f64 {
        let since = seconds - VIBRATO_FROM;
        if !self.is_fretless || since <= 0.0 || voice.string.fret() == 0 {
            return 0.0;
        }
        let depth = VIBRATO_CENTS / CENTS_A_SEMITONE * (since / VIBRATO_RISE).min(1.0);
        depth * (2.0 * PI * VIBRATO_RATE * since).sin()
    }

    /// A voice's next sample: its string let go once its note is, unless strings ring, and turned by a sample, through
    /// the pickups' circuit.
    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> OscillatorSample {
        let Some(index) = state.guitar.string_index else {
            return OscillatorSample::ending((0.0, true));
        };
        let is_let_go = note.released.is_some_and(|released| note.seconds >= released);
        if is_let_go && !state.guitar.is_released && !self.let_ring {
            state.guitar.is_released = true;
            self.hands.release(&mut state.guitar.string);
        }
        if state.guitar.span_left == 0 {
            let slide = self.slide_left(&state.guitar, note.seconds);
            let fretless = self.fretless_vibrato(&state.guitar, note.seconds);
            let bend = self.bend.moved_by(&note.moves.of_type);
            let voice = &mut state.guitar;
            voice.span_left = SPAN;
            voice.string.follow(SPAN);
            let passed = voice.fret + slide as i64;
            if !self.is_fretless && voice.string.fret() != passed {
                voice.string.change_length(passed);
            }
            let fret = voice.string.fret();
            let bent = if voice.is_bent { bend.raised_at(note.seconds) } else { 0.0 };
            let vibrato = voice.pitch_techniques.moved_at(note.seconds);
            let moves = note.moves.pitch + bent + slide + fretless + vibrato;
            let pitch = note.pitch - voice.above + moves;
            voice.string.move_pitch(self.moved(index, fret, pitch));
            voice.is_silent = !voice.string.is_sounding();
        }
        let voice = &mut state.guitar;
        voice.span_left -= 1;
        let out = self.circuit.process(&mut voice.circuit, voice.string.next() * OUTPUT_SCALE);
        OscillatorSample::ending((out, voice.is_silent))
    }
}
