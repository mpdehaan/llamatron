// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a note finds and starts its voice: a free voice, the oldest busy one restarted in place, a one-voice instrument's slide, and the drums' cuts.

use std::collections::BinaryHeap;

use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::oscillators::organ::KeysDown;

use super::{
    AudioEngine, EngineEvent, MOST_VOICES, OVERLAP_TOLERANCE_SECONDS, TEMPO_TENTHS, VALUE_PART,
};
use crate::constants::wire::event::{
    ALL_OFF, CONTROL, FADE_COARSE, FADE_FINE, NOTE_OFF, NOTE_ON, PLAY_STARTED, PLAY_STOPPED,
    SCENE_STARTED, TEMPO_COARSE, TEMPO_FINE,
};
use crate::instrument::patch::voice::{NoteStart, Voice};
use crate::instrument::patch::voice_list::VoiceList;
use crate::instrument::patch::{CompiledSound, Patch};

impl AudioEngine {
    pub(super) fn begin(&mut self, event: EngineEvent) {
        let instrument = event.instrument;
        if self.instruments.get(instrument).is_none_or(Option::is_none) {
            self.throw_away_hit(event.hit);
            return;
        }
        match event.kind {
            NOTE_ON => self.note_on(event),
            // A speech synth's line ends once it is said whole, whatever its notes do, and the end of a note saying a
            // line is no other instrument's (SYN-37.15).
            NOTE_OFF if !self.says_words(instrument) && event.words_line.is_none() => {
                self.release_pitch(instrument, event.pitch, event.sample);
            }
            NOTE_OFF => {}
            ALL_OFF => self.end_every_note(instrument, event.sample),
            FADE_COARSE => self.instrument_gains[instrument].set_coarse(event.velocity),
            FADE_FINE => self.instrument_gains[instrument].set_fine(event.velocity),
            _ => self.tell_instrument(&event),
        }
    }

    /// Whether an instrument in its place says lines of Words.
    fn says_words(&self, instrument: usize) -> bool {
        self.instruments[instrument].as_ref().is_some_and(|patch| patch.says_words())
    }

    /// Release an instrument's held notes of a pitch at a sample; a drum's hit rings out on its own.
    fn release_pitch(&mut self, instrument: usize, pitch: f64, sample: i64) {
        for voice in self.voices_of(instrument) {
            if voice.pitch == pitch && voice.release_at.is_none() && voice.hit.is_none() {
                voice.release_at = Some(sample);
            }
        }
    }

    /// End every note of an instrument at a sample: a hit, or a note of a sound that rings out, cut; any other released.
    fn end_every_note(&mut self, instrument: usize, sample: i64) {
        let patch = self.instruments[instrument].as_ref();
        let rings_out = patch.is_some_and(|patch| patch.rings_out());
        for voice in self.voices_of(instrument) {
            if (voice.hit.is_some() || rings_out) && voice.cut_at.is_none() {
                voice.cut_at = Some(sample);
            } else if voice.hit.is_none() && voice.release_at.is_none() {
                voice.release_at = Some(sample);
            }
        }
    }

    /// Hand an instrument an event that changes it rather than a note: a scene or the song starting or stopping, a CC,
    /// or the song's tempo, which the mixers' synced delays follow too.
    fn tell_instrument(&mut self, event: &EngineEvent) {
        let Some(patch) = self.instruments[event.instrument].as_mut() else {
            return;
        };
        match event.kind {
            SCENE_STARTED => patch.lfos.scene_started(),
            CONTROL => patch.set_control(event.pitch as usize, event.velocity),
            PLAY_STARTED => patch.lfos.play_started(),
            PLAY_STOPPED => patch.lfos.play_stopped(),
            TEMPO_COARSE => patch.tempo_coarse = event.velocity,
            TEMPO_FINE => {
                let tenths = patch.tempo_coarse * VALUE_PART + event.velocity;
                let tempo = tenths / TEMPO_TENTHS;
                patch.set_tempo(tempo);
                self.mixers.set_tempo(tempo);
            }
            _ => {}
        }
    }

    pub(super) fn note_on(&mut self, event: EngineEvent) {
        let instrument = event.instrument;
        let Some(mut patch) = self.instruments[instrument].take() else {
            return;
        };
        // The instrument and its voices are taken out together and put back together, so that both can change.
        let mut playing = std::mem::take(&mut patch.playing);
        self.start_note(&mut patch, &mut playing, event);
        patch.playing = playing;
        self.instruments[instrument] = Some(patch);
    }

    /// Start a note on an instrument taken out of its place, with its voices: a one-voice instrument slides or restrikes,
    /// a busy one restarts its oldest voice in place, a drum cuts what it chokes, and otherwise a new voice begins.
    pub(super) fn start_note(
        &mut self,
        patch: &mut Patch,
        playing: &mut VoiceList,
        mut event: EngineEvent,
    ) {
        if patch.drums().is_some() && event.hit.is_none() {
            return;
        }
        // A line of Words starts only a speech synth's voice, which every other note only steers (SYN-37.15).
        match (patch.says_words(), event.words_line) {
            (true, None) => return steer_lines(patch, playing, &event),
            (false, Some(_)) => return,
            _ => {}
        }
        if is_above_lower_note(patch, playing, &event) {
            self.throw_away_hit(event.hit.take());
            return;
        }
        if self.slide_held_voice(patch, playing, &event) {
            return;
        }
        if playing.is_full() || self.voice_count() + playing.len() >= MOST_VOICES {
            self.counts.dropped_notes += 1;
            self.throw_away_hit(event.hit.take());
            return;
        }
        self.next_voice += 1;
        let mut voice = Voice::new(NoteStart {
            id: self.next_voice,
            instrument: event.instrument,
            pitch: event.pitch,
            start: event.sample,
            level: event.velocity / MAX_VELOCITY,
            hit: event.hit.take(),
            words_line: event.words_line.map(|said| said.spoken(patch.tempo)),
        });
        voice.keys_down = keys_down_at(playing, event.sample);
        let Some(mut voice) = take_over_voice(patch, playing, voice) else {
            return;
        };
        if voice.hit.is_some() {
            self.cut_drums(patch, playing, &event);
            patch.lfos.note_on();
        } else {
            patch.begin(&mut voice);
        }
        // The list was not full above, so a voice is never handed back; were it, its hit would go off the audio thread.
        if let Err(refused) = playing.push(voice) {
            self.counts.dropped_notes += 1;
            self.throw_away_hit(refused);
        }
    }

    /// Slide a one-voice instrument with Glide on to a note that starts while its last is still held, at its Glide
    /// time, its envelopes going on, as a monosynth plays legato; whether it slid. A held note that ends as this one
    /// starts is released instead, the note struck afresh.
    fn slide_held_voice(
        &mut self,
        patch: &mut Patch,
        playing: &mut VoiceList,
        event: &EngineEvent,
    ) -> bool {
        if !patch.glides || patch.voices != 1 || patch.drums().is_some() {
            return false;
        }
        let held =
            playing.iter().position(|voice| voice.release_at.is_none() && voice.cut_at.is_none());
        let Some(place) = held else {
            return false;
        };
        if self.end_due_with(event.instrument, playing[place].pitch, event.sample) {
            playing[place].release_at = Some(event.sample);
            return false;
        }
        patch.slide_to(&mut playing[place], event.pitch, event.sample);
        true
    }

    /// Every voice of every instrument, in the order they began, for a test to read.
    #[cfg(test)]
    pub(super) fn voices_in_order(&self) -> Vec<&Voice> {
        let mut voices: Vec<&Voice> =
            self.instruments.iter().flatten().flat_map(|patch| patch.playing.iter()).collect();
        voices.sort_by_key(|voice| voice.id);
        voices
    }

    /// How many voices sound, every instrument's together.
    pub(super) fn voice_count(&self) -> usize {
        self.instruments.iter().flatten().map(|patch| patch.playing.len()).sum()
    }

    /// An instrument's sounding voices, to change; none for a place with no instrument.
    pub(super) fn voices_of(&mut self, instrument: usize) -> impl Iterator<Item = &mut Voice> {
        self.instruments
            .get_mut(instrument)
            .and_then(Option::as_mut)
            .into_iter()
            .flat_map(|patch| patch.playing.iter_mut())
    }

    /// Stop every voice of an instrument at once, a drum's hits thrown away off the audio thread.
    pub(super) fn drop_voices(&mut self, number: usize) {
        loop {
            let Some(hit) =
                self.instruments[number].as_mut().and_then(|patch| patch.playing.remove_newest())
            else {
                return;
            };
            self.throw_away_hit(hit);
        }
    }

    /// The voices still sounding, each its number and pitch, in the order they began: what a test of sliding reads.
    #[cfg(any(test, feature = "testing"))]
    pub fn sounding(&self) -> Vec<(u64, f64)> {
        let mut sounding: Vec<(u64, f64)> = self
            .instruments
            .iter()
            .flatten()
            .flat_map(|patch| patch.playing.iter())
            .filter(|voice| voice.cut_at.is_none())
            .map(|voice| (voice.id, voice.pitch))
            .collect();
        sounding.sort_by_key(|(id, _)| *id);
        sounding
    }

    /// Whether a held note's end is due with a new note's start, within OVERLAP_TOLERANCE_SECONDS after it, and so taken
    /// out of the queue as having come first. Live, each message's moment becomes a sample by the clock of the audio
    /// callback that takes it, so an end and the next start written for one instant can land a few samples apart, the
    /// end after the start; a note gliding into the next overlaps it by far more, a 128th note.
    pub(super) fn end_due_with(&mut self, instrument: usize, pitch: f64, sample: i64) -> bool {
        let latest = sample + (OVERLAP_TOLERANCE_SECONDS * self.rate).round() as i64;
        let is_end = |event: &EngineEvent| {
            event.kind == NOTE_OFF
                && event.instrument == instrument
                && event.pitch == pitch
                && event.sample <= latest
        };
        if !self.events.iter().any(is_end) {
            return false;
        }
        let mut events = std::mem::take(&mut self.events).into_vec();
        if let Some(place) = events.iter().position(is_end) {
            events.swap_remove(place);
        }
        self.events = BinaryHeap::from(events);
        true
    }

    /// Cut the struck drum's own last hit, unless its hits overlap, and every hit of its choke group, each fading out.
    pub(super) fn cut_drums(
        &mut self,
        patch: &Patch,
        playing: &mut VoiceList,
        event: &EngineEvent,
    ) {
        let Some(drums) = patch.drums() else { return };
        let Some(drum) = drums.drum(event.pitch) else {
            return;
        };
        for voice in playing.iter_mut() {
            let is_cut = if drums.is_same_drum(event.pitch, voice.pitch) {
                !drum.overlap
            } else {
                drum.choke.is_some() && drums.choke(voice.pitch) == drum.choke
            };
            if is_cut {
                cut_hit(voice, event.sample);
            }
        }
        let Some(choke) = drum.choke else { return };
        // Every other drum of the choke group, the instrument itself taken out of its place while it starts a note.
        for other in self.instruments.iter_mut().flatten() {
            choke_hits(other, choke, event.sample);
        }
    }
}

fn cut_hit(voice: &mut Voice, sample: i64) {
    if voice.cut_at.is_none() && voice.hit.is_some() {
        voice.cut_at = Some(sample);
    }
}

/// Cut every hit of an instrument that plays a drum of a choke group.
fn choke_hits(patch: &mut Patch, choke: i64, sample: i64) {
    let CompiledSound::Drums(drums, _) = &patch.sound else {
        return;
    };
    for voice in patch.playing.iter_mut() {
        if drums.choke(voice.pitch) == Some(choke) {
            cut_hit(voice, sample);
        }
    }
}

/// Whether an instrument has work this block: a voice sounding, or its effects still ringing.
pub(super) fn is_busy(patch: &Patch) -> bool {
    !patch.playing.is_empty() || patch.rings()
}

/// The place of an instrument's oldest sounding voice, where it already sounds as many voices as it may, or None
/// where it has a voice to spare.
pub(super) fn oldest_busy_voice(playing: &VoiceList, most: usize) -> Option<usize> {
    let sounding = playing.iter().filter(|voice| voice.cut_at.is_none()).count();
    if sounding < most {
        return None;
    }
    playing.iter().position(|voice| voice.cut_at.is_none())
}

/// Whether a one-voice instrument given a chord, its notes starting together, lets this note go: as a monosynth's
/// low-note priority does, a higher note starting with a lower one is let go, a lower one takes the voice.
fn is_above_lower_note(patch: &Patch, playing: &VoiceList, event: &EngineEvent) -> bool {
    patch.voices == 1
        && patch.drums().is_none()
        && playing.iter().any(|voice| {
            voice.start == event.sample && voice.pitch <= event.pitch && voice.cut_at.is_none()
        })
}

/// Steer a speech synth's lines being said to a note's pitch, at the instrument's Glide time, mid-word where it falls
/// there: its notes say nothing of their own (SYN-37.15).
fn steer_lines(patch: &mut Patch, playing: &mut VoiceList, event: &EngineEvent) {
    for voice in playing.iter_mut().filter(|voice| voice.cut_at.is_none()) {
        patch.slide_to(voice, event.pitch, event.sample);
    }
}

/// A tone restruck in a voice it takes over: a one-voice instrument's sounding voice in place, or, where every voice
/// is busy, the oldest, which moves to the end, the newest, so that the next note takes the next oldest, as an analog
/// polysynth reassigns a voice. The voice handed back where it takes none over: a drum's hit, or a voice to spare.
fn take_over_voice(patch: &mut Patch, playing: &mut VoiceList, mut voice: Voice) -> Option<Voice> {
    if voice.hit.is_some() {
        return Some(voice);
    }
    let sounding = (patch.voices == 1)
        .then(|| playing.iter().position(|old| old.cut_at.is_none() && old.hit.is_none()))
        .flatten();
    if let Some(place) = sounding {
        restrike(patch, &mut voice, &playing[place]);
        playing.replace(place, voice);
        return None;
    }
    let Some(place) = oldest_busy_voice(playing, patch.voices) else {
        return Some(voice);
    };
    restrike(patch, &mut voice, &playing[place]);
    playing.replace_as_newest(place, voice);
    None
}

/// Start a voice for a note from where the voice it takes over was: its oscillators and filter carry on and its
/// envelopes rise from where they are, with no second voice fading beside it.
fn restrike(patch: &mut Patch, voice: &mut Voice, old: &Voice) {
    patch.begin(voice);
    voice.restrike_from(old);
    patch.retune(voice);
}

/// Whether an instrument's other keys are all up at a sample: none of its voices still held, as the Organ's percussion
/// asks of a key going down.
fn keys_down_at(playing: &VoiceList, sample: i64) -> KeysDown {
    let held = |voice: &Voice| {
        voice.hit.is_none()
            && voice.cut_at.is_none()
            && voice.release_at.is_none_or(|released| released > sample)
    };
    if playing.iter().any(held) {
        KeysDown::OthersHeld
    } else {
        KeysDown::AllUp
    }
}
