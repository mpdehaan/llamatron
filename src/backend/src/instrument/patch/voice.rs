// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sounding note: the note struck that a voice is made for, and the voice's own memory of its oscillator, its
//! envelopes, its filter and its amp.

use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::synth::amp::AmpState;
use llamatron_synthesis::synth::envelopes::{EnvelopeState, ENVELOPE_COUNT};
use llamatron_synthesis::synth::filters::FilterState;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::oscillators::organ::KeysDown;
use llamatron_synthesis::synth::oscillators::OscillatorState;

/// A note struck, which a voice is made for: the voice's number, its instrument's place, the note's pitch, the sample
/// it starts at, its level from 0 to 1, and a drum's hit where it plays one.
pub struct NoteStart {
    pub id: u64,
    pub instrument: usize,
    pub pitch: f64,
    pub start: i64,
    pub level: f64,
    pub hit: Option<HitSamples>,
}

/// A sounding note.
pub struct Voice {
    pub(crate) id: u64,
    pub(crate) pitch: f64,
    /// The pitch as it glides to the note's.
    pub(super) gliding_pitch: f64,
    pub(crate) start: i64,
    pub(crate) age: usize,
    pub release_at: Option<i64>,
    /// Where an instrument's notes that touch are one held note, the sample a note that has ended is released at unless
    /// the next note starts before it.
    pub(crate) release_due: Option<i64>,
    pub(crate) cut_at: Option<i64>,
    pub(crate) level: f64,
    pub(crate) silent: bool,
    pub(crate) hit: Option<HitSamples>,
    pub(super) oscillator: OscillatorState,
    /// Where each Key LFO is in its cycles on this voice, since each follows the voice's own note.
    pub(super) lfo_cycles: [f64; LFO_COUNT],
    /// The oscillator's last sample, which the Mod Matrix's Osc source reads a sample later.
    pub(super) last_wave: f64,
    /// The most the modulation bent the pitch up over the last chunk, in half steps, from which the next chooses its table.
    pub(super) reach: f64,
    pub(super) envelopes: [EnvelopeState; ENVELOPE_COUNT],
    pub(super) filter: FilterState,
    pub(super) amp: AmpState,
    /// The right channel's filter and amp, in a stereo instrument.
    pub(super) right_filter: FilterState,
    pub(super) right_amp: AmpState,
    pub(super) glide_from: f64,
    pub(super) glide_at: i64,
    pub(super) random: f64,
    /// Whether the voice's release has been told to its instrument's envelope memories.
    pub(super) release_told: bool,
    /// Whether the instrument's other keys were all up as this one went down.
    pub(crate) keys_down: KeysDown,
}

impl Voice {
    /// Where each of its three envelopes started from: 0 for a fresh note, or where a restruck voice's had reached.
    #[cfg(test)]
    #[cfg(test)]
    pub(crate) fn envelope_starts(&self) -> [f64; ENVELOPE_COUNT] {
        std::array::from_fn(|place| self.envelopes[place].start_level)
    }

    /// The pitch as it glides to the note's, which key tracking follows.
    #[cfg(test)]
    #[cfg(test)]
    pub(crate) fn gliding_pitch(&self) -> f64 {
        self.gliding_pitch
    }

    /// Carry on from a voice of the same instrument struck again before it fell silent: its oscillators' phases, its
    /// filter, its Key LFOs and where each envelope had reached, which this voice's envelopes now rise from, so that a
    /// restruck one-voice instrument neither clicks nor restarts its waves.
    pub(crate) fn restrike_from(&mut self, old: &Voice) {
        self.oscillator = old.oscillator;
        self.filter = old.filter;
        self.right_filter = old.right_filter;
        self.amp = old.amp;
        self.right_amp = old.right_amp;
        self.lfo_cycles = old.lfo_cycles;
        self.last_wave = old.last_wave;
        self.reach = old.reach;
        for (envelope, earlier) in self.envelopes.iter_mut().zip(old.envelopes.iter()) {
            envelope.start_level = earlier.last;
        }
    }

    /// Release the note at the sample its release waits for, once that falls before a span's end.
    pub(super) fn release_when_due(&mut self, end: i64) {
        if let Some(due) = self.release_due.filter(|due| *due < end) {
            self.release_due = None;
            self.release_at = self.release_at.or(Some(due));
        }
    }

    pub fn new(struck: NoteStart) -> Voice {
        let NoteStart { id, pitch, start, level, hit, .. } = struck;
        let oscillator = OscillatorState::default();
        Voice {
            id,
            pitch,
            gliding_pitch: pitch,
            start,
            age: 0,
            release_at: None,
            release_due: None,
            cut_at: None,
            level,
            silent: false,
            hit,
            oscillator,
            lfo_cycles: [0.0; LFO_COUNT],
            reach: 0.0,
            last_wave: 0.0,
            envelopes: [EnvelopeState::default(); ENVELOPE_COUNT],
            filter: FilterState::default(),
            right_filter: FilterState::default(),
            amp: AmpState::default(),
            right_amp: AmpState::default(),
            glide_from: pitch,
            glide_at: start,
            random: 0.0,
            release_told: false,
            keys_down: KeysDown::AllUp,
        }
    }
}
