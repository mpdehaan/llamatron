// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sounding note: the note struck that a voice is made for, and the voice's own memory of its oscillator, its
//! envelopes, its filter and its amp.

use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::synth::amp::AmpState;
use llamatron_synthesis::synth::envelopes::{EnvelopeState, StruckNote, ENVELOPE_COUNT};
use llamatron_synthesis::synth::filters::FilterState;
use llamatron_synthesis::synth::modulators::LFO_COUNT;
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks};
use llamatron_synthesis::synth::oscillators::organ::KeysDown;
use llamatron_synthesis::synth::oscillators::speech::SpokenLine;
use llamatron_synthesis::synth::oscillators::OscillatorState;
use llamatron_synthesis::synth::struck::{StruckShare, StruckSources, StruckValue};

/// A note struck, which a voice is made for: the voice's number, its instrument's place, the note's pitch, the sample
/// it starts at, its level from 0 to 1, a drum's hit where it plays one, the line of its pattern's Words it says, and its
/// marks.
pub struct NoteStart {
    pub id: u64,
    pub instrument: usize,
    pub pitch: f64,
    pub start: i64,
    pub level: f64,
    pub hit: Option<HitSamples>,
    pub words_line: Option<SpokenLine>,
    pub marks: NoteMarks,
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
    /// The sample its note ended at, where its sound goes on past that until a later note or its lane's next one.
    pub(crate) ended_at: Option<i64>,
    /// Where an instrument's notes that touch are one held note, the sample a note that has ended is released at unless
    /// the next note starts before it.
    pub(crate) release_due: Option<i64>,
    pub(crate) cut_at: Option<i64>,
    pub(crate) level: f64,
    /// The marks of the note it started with, which a note it slides to leaves as they are, as its level.
    pub(crate) marks: NoteMarks,
    /// How much of the move from the note it was struck over has still to go, None on a note that starts a voice, and
    /// what moves so: what the Mod Matrix reads of the note, how far the Amp opens, and the filter's cutoff in octaves.
    pub(super) struck: Option<StruckShare>,
    pub(super) sources: StruckSources,
    pub(super) opening: StruckValue,
    pub(super) octaves: StruckValue,
    pub(crate) silent: bool,
    pub(crate) hit: Option<HitSamples>,
    pub(super) oscillator: OscillatorState,
    /// Where each Key LFO is in its cycles on this voice, since each follows the voice's own note.
    pub(super) lfo_cycles: [f64; LFO_COUNT],
    /// The oscillator's last sample, which the Mod Matrix's Osc source reads a sample later.
    pub(super) last_wave: f64,
    /// The most the modulation has bent the pitch up since the table's band was last chosen, in half steps, from which
    /// the next band is chosen.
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

    /// Carry on from a voice of the same instrument struck again before it fell silent, at a sample rate: its
    /// oscillators' phases, its filter and its Key LFOs go on, and what the new note changes at once moves from where the
    /// old one left it, so that a restruck voice neither clicks nor restarts its waves; its envelopes restart from where
    /// the old one's had reached by their own types (Patch::restrike).
    pub(crate) fn restrike_from(&mut self, old: &Voice, rate: f64) {
        // The note says its own line and is played where it is, never as the voice it takes over was.
        let (words_line, placed) = (self.oscillator.words_line, self.oscillator.placed);
        self.oscillator = old.oscillator;
        self.oscillator.words_line = words_line;
        self.oscillator.placed = placed;
        self.filter = old.filter;
        self.right_filter = old.right_filter;
        self.amp = old.amp;
        self.right_amp = old.right_amp;
        self.lfo_cycles = old.lfo_cycles;
        let mut struck = StruckShare::settled(rate);
        struck.start();
        self.struck = Some(struck);
        (self.sources, self.opening, self.octaves) = (old.sources, old.opening, old.octaves);
        self.sources.strike();
        self.opening.strike();
        self.octaves.strike();
        self.last_wave = old.last_wave;
        self.reach = old.reach;
    }

    /// The place in a lane its note is played at, as it was placed before it was played; none on an engine that plays
    /// in no lanes.
    pub(crate) fn place(&self) -> Option<LanePlace> {
        self.marks.style.place
    }

    /// Whether its note is still held: neither ended nor released.
    pub(crate) fn is_held(&self) -> bool {
        self.release_at.is_none() && self.ended_at.is_none()
    }

    /// Whether its note has ended and its sound goes on, not released.
    pub(crate) fn is_ringing(&self) -> bool {
        self.ended_at.is_some() && self.release_at.is_none()
    }

    /// Whether it sounds a lane of an engine that plays in lanes, not cut.
    pub(crate) fn is_in_lane(&self, lane: usize) -> bool {
        self.cut_at.is_none() && self.place().map(LanePlace::lane) == Some(lane)
    }

    /// The note as its envelopes hear it struck, at a sample rate.
    pub(super) fn struck_note(&self, rate: f64) -> StruckNote {
        let seconds = self.start as f64 / rate;
        StruckNote { velocity: self.level, accent: self.marks.accent, seconds }
    }

    /// Release the note at the sample its release waits for, once that falls before a span's end.
    pub(super) fn release_when_due(&mut self, end: i64) {
        if let Some(due) = self.release_due.filter(|due| *due < end) {
            self.release_due = None;
            self.release_at = self.release_at.or(Some(due));
        }
    }

    pub fn new(struck: NoteStart) -> Voice {
        let NoteStart { id, pitch, start, level, hit, words_line, marks, .. } = struck;
        let mut oscillator = OscillatorState::default();
        oscillator.words_line = words_line;
        Voice {
            id,
            pitch,
            gliding_pitch: pitch,
            start,
            age: 0,
            release_at: None,
            ended_at: None,
            release_due: None,
            cut_at: None,
            level,
            marks,
            struck: None,
            sources: StruckSources::default(),
            opening: StruckValue::default(),
            octaves: StruckValue::default(),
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
