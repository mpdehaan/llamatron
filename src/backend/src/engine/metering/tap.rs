// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The copy the audio callback makes of one output, an instrument's with its newest note and its audio input's peaks or
//! a mixer's, into queues made before: it waits for nothing and asks for no memory, and where a queue is full what does
//! not fit is left out.

use llamatron_synthesis::mixers::MixerPlace;
use llamatron_synthesis::pictures::movement::NoteOnPictures;

use crate::constants::audio::STEREO;
use crate::mixers::OutsideSound;

/// How many samples the queue takes: a third of a second at 48 kHz, many times what comes between two looks of the
/// thread that reads it.
const QUEUED_SAMPLES: usize = 16_384;
/// How many notes the queue takes, one a block: many times what comes between two looks.
const QUEUED_NOTES: usize = 128;
/// How many spans' peaks of an audio input the queue takes: many times what comes between two looks.
const QUEUED_PEAKS: usize = 512;

/// The output a meter reads: a built-in instrument's, by its number, an outside sound's (a FluidSynth channel, a plugin
/// or an audio input), or what one of the song's mixers sends out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MeteredOutput {
    Instrument(usize),
    Outside(OutsideSound),
    Mixer(MixerPlace),
}

/// The callback's ends of the queues, the output it copies, and whether it last told that a note sounds.
pub struct OutputTap {
    output: MeteredOutput,
    samples: rtrb::Producer<[f32; STEREO]>,
    notes: rtrb::Producer<Option<NoteOnPictures>>,
    input_peaks: rtrb::Producer<[f32; STEREO]>,
    has_told_note: bool,
}

/// The ends of a tap's queues that its samples, its notes and the peaks of its audio input come out of.
pub(crate) struct TappedOutput {
    pub(crate) samples: rtrb::Consumer<[f32; STEREO]>,
    pub(crate) notes: rtrb::Consumer<Option<NoteOnPictures>>,
    pub(crate) input_peaks: rtrb::Consumer<[f32; STEREO]>,
}

impl OutputTap {
    /// A tap on an output, and what comes out of it.
    pub(crate) fn new(output: MeteredOutput) -> (OutputTap, TappedOutput) {
        let (samples, taken) = rtrb::RingBuffer::new(QUEUED_SAMPLES);
        let (notes, told) = rtrb::RingBuffer::new(QUEUED_NOTES);
        let (input_peaks, read) = rtrb::RingBuffer::new(QUEUED_PEAKS);
        let tap = OutputTap { output, samples, notes, input_peaks, has_told_note: false };
        (tap, TappedOutput { samples: taken, notes: told, input_peaks: read })
    }

    /// Whether it copies an output.
    pub(crate) fn is_on(&self, output: MeteredOutput) -> bool {
        self.output == output
    }

    /// The mixer it copies what is sent out of; none where it is on another output.
    pub(crate) fn mixer(&self) -> Option<MixerPlace> {
        match self.output {
            MeteredOutput::Mixer(mixer) => Some(mixer),
            MeteredOutput::Instrument(_) | MeteredOutput::Outside(_) => None,
        }
    }

    /// Copy a block's two sides, each at its gain.
    pub(crate) fn copy(&mut self, (left, right): (&[f32], &[f32]), gains: (f32, f32)) {
        let count = left.len().min(self.samples.slots());
        let Ok(room) = self.samples.write_chunk_uninit(count) else { return };
        let turned = left.iter().zip(right).map(|(left, right)| [left * gains.0, right * gains.1]);
        room.fill_from_iter(turned);
    }

    /// Tell the loudest sample of each side of the output's audio input in a span.
    pub(crate) fn tell_input_peaks(&mut self, peaks: [f32; STEREO]) {
        // A full queue leaves them out, as it does samples.
        let _ = self.input_peaks.push(peaks);
    }

    /// Tell the output's newest note as a block ended, or once that none sounds any more.
    pub(crate) fn tell_note(&mut self, note: Option<NoteOnPictures>) {
        let is_news = note.is_some() || self.has_told_note;
        if is_news && self.notes.push(note).is_ok() {
            self.has_told_note = note.is_some();
        }
    }
}
