// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a note finds and starts its voice: a free voice, the oldest busy one restarted in place, a one-voice instrument's slide, and the drums' cuts.

use std::collections::BinaryHeap;

use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::oscillators::organ::KeysDown;
use llamatron_synthesis::synth::oscillators::ComingNote;

use super::{
    AudioEngine, EngineEvent, MOST_VOICES, OVERLAP_TOLERANCE_SECONDS, TEMPO_TENTHS, VALUE_PART,
};
use crate::constants::wire::event::{
    ALL_OFF, CONTROL, FADE_COARSE, FADE_FINE, NOTE_OFF, NOTE_ON, PLAY_STARTED, PLAY_STOPPED,
    RINGING_STOPPED, SCENE_STARTED, TEMPO_COARSE, TEMPO_FINE,
};
use crate::instrument::patch::voice::{NoteStart, Voice};
use crate::instrument::patch::voice_list::VoiceList;
use crate::instrument::patch::{CompiledSound, Patch};

impl AudioEngine {
    /// Begin an event on its instrument at its own sample: the instrument's voices and modulation played up to it first,
    /// so that whatever the event changes (a note starting or let go, a CC, the tempo, a restart) changes from that
    /// sample on, never before it, whatever the chunk's size.
    pub(super) fn begin(&mut self, event: EngineEvent) {
        let instrument = event.instrument;
        if self.play_up_to(instrument, event.sample).is_none() {
            self.throw_away_hit(event.hit);
            return;
        }
        match event.kind {
            NOTE_ON => self.note_on(event),
            NOTE_OFF if event.details.marks.style.moved => self.cut_moved_note(&event),
            // A speech synth's line ends once it is said whole, whatever its notes do, and the end of a note saying a
            // line is no other instrument's (SYN-37.15).
            NOTE_OFF if !self.says_words(instrument) && event.details.words_line.is_none() => {
                self.release_pitch(instrument, event.pitch, event.sample);
            }
            NOTE_OFF => {}
            ALL_OFF => self.end_every_note(instrument, event.sample),
            RINGING_STOPPED => self.stop_ringing(instrument, event.sample),
            FADE_COARSE => self.instrument_gains[instrument].set_coarse(event.velocity),
            FADE_FINE => self.instrument_gains[instrument].set_fine(event.velocity),
            _ => self.tell_instrument(&event),
        }
    }

    /// Land the hand that plays a note on the voice that sounds the note's lane, or, where none does and the landing is
    /// heard, on a voice of its own, which the note takes over; at the sample it lands at or at the chunk's start where
    /// that is past, for the samples left until the note, which then has no landing to come; nothing where none are left.
    pub(super) fn land(&mut self, event: &mut EngineEvent, start: i64) {
        let moment = event.due().max(start);
        event.lands_before = 0;
        let style = event.details.marks.style;
        let left = u32::try_from(event.sample - moment).unwrap_or(0);
        let Some(place) = style.place.filter(|_| left > 0) else { return };
        let has_room = self.voice_count() < MOST_VOICES;
        self.next_voice += 1;
        let id = self.next_voice;
        let Some(patch) = self.play_up_to(event.instrument, moment) else { return };
        let mut playing = std::mem::take(&mut patch.playing);
        let is_lane_silent = !playing.iter().any(|voice| voice.is_in_lane(place.lane()));
        let can_add = has_room && !playing.is_full();
        if is_lane_silent && can_add && patch.is_heard_landing(&style) {
            // The list is not full, so the voice is never handed back.
            drop(playing.push(landing_voice(event, id, moment)));
        }
        if let Some(voice) = playing.iter_mut().find(|voice| voice.is_in_lane(place.lane())) {
            let velocity = event.velocity / MAX_VELOCITY;
            patch.land(voice, ComingNote { style, velocity, ..ComingNote::default() }, left);
        }
        patch.playing = playing;
    }

    /// An instrument with its voices and modulation played up to a sample; none where its place has none.
    fn play_up_to(&mut self, instrument: usize, sample: i64) -> Option<&mut Patch> {
        let patch = self.instruments.get_mut(instrument).and_then(Option::as_mut)?;
        let mut playing = std::mem::take(&mut patch.playing);
        patch.play_up_to(&mut playing, self.chunk, self.chunk.place_of(sample));
        patch.playing = playing;
        Some(patch)
    }

    /// Whether an instrument in its place says lines of Words.
    fn says_words(&self, instrument: usize) -> bool {
        self.instruments[instrument].as_ref().is_some_and(|patch| patch.says_words())
    }

    /// End an instrument's held notes of a pitch at a sample, or a moment later where its notes that touch are one
    /// held note, so that a note starting meanwhile takes the voice on; a drum's hit rings out on its own. The key
    /// comes up among the instrument's held keys; where its voices play the keys held, none is released while a key
    /// stays held, and every one when the last comes up.
    fn release_pitch(&mut self, instrument: usize, pitch: f64, sample: i64) {
        let Some(patch) = self.instruments[instrument].as_mut() else {
            return;
        };
        patch.pressed_keys.release(pitch);
        let plays_held_keys = patch.plays_held_keys();
        if plays_held_keys && patch.pressed_keys.has_any() {
            return;
        }
        let wait = patch.join_wait();
        let mut playing = std::mem::take(&mut patch.playing);
        for place in 0..playing.len() {
            let voice = &mut playing[place];
            let is_held = voice.is_held() && voice.release_due.is_none();
            let is_its_key = plays_held_keys || voice.pitch == pitch;
            if !is_its_key || !is_held || voice.hit.is_some() {
                continue;
            }
            if wait > 0 {
                voice.release_due = Some(sample + wait);
            } else {
                patch.end_note(&mut playing, place, sample);
            }
        }
        patch.playing = playing;
    }

    /// End a note in the lane that it moves away from, its key coming up among the instrument's held keys until it
    /// starts in its new lane: its voice there fades out, no hand stopping it.
    fn cut_moved_note(&mut self, event: &EngineEvent) {
        let Some(place) = event.details.marks.style.place else { return };
        if let Some(patch) = self.instruments[event.instrument].as_mut() {
            patch.pressed_keys.release(event.pitch);
        }
        let mut voices = self.voices_of(event.instrument);
        let is_moving = |voice: &&mut Voice| {
            voice.is_in_lane(place.lane()) && voice.is_held() && voice.pitch == event.pitch
        };
        if let Some(voice) = voices.find(is_moving) {
            voice.cut_at = Some(event.sample);
        }
    }

    /// Release at a sample every note of an instrument that has ended and still sounds, a note whose key is down left
    /// as it is, as the song's stop does under a key.
    fn stop_ringing(&mut self, instrument: usize, sample: i64) {
        for voice in self.voices_of(instrument).filter(|voice| voice.is_ringing()) {
            voice.release_at = Some(sample);
        }
    }

    /// End every note of an instrument at a sample: a hit, or a note of a sound that rings out, cut; any other released;
    /// every held key up.
    fn end_every_note(&mut self, instrument: usize, sample: i64) {
        let Some(patch) = self.instruments[instrument].as_mut() else {
            return;
        };
        patch.pressed_keys.clear();
        let rings_out = patch.rings_out();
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
                self.tempo = tempo;
            }
            _ => {}
        }
    }

    pub(super) fn note_on(&mut self, event: EngineEvent) {
        let instrument = event.instrument;
        let Some(mut patch) = self.instruments[instrument].take() else {
            return;
        };
        // The instrument and its voices are taken out together and put back together, so that both can change; they
        // have played up to the note's sample (begin).
        let mut playing = std::mem::take(&mut patch.playing);
        let key = event.hit.is_none().then_some(event.pitch);
        self.start_note(&mut patch, &mut playing, event);
        // The key goes down after the note starts, so that a last note's end it takes out of the queue lets its key up
        // first, even where the two are one key.
        if let Some(pitch) = key {
            patch.pressed_keys.press(pitch);
        }
        patch.playing = playing;
        self.instruments[instrument] = Some(patch);
    }

    /// Start a note on an instrument taken out of its place, with its voices: a one-voice instrument slides or restrikes,
    /// a busy one restarts its oldest voice in place, a drum cuts what it chokes, and otherwise a new voice begins, one
    /// it steals fading out where its oscillators strike an envelope of their own.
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
        match (patch.says_words(), event.details.words_line) {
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
            words_line: event.details.words_line.map(|said| said.spoken(patch.tempo())),
            marks: event.details.marks,
        });
        voice.keys_down = keys_down_at(playing, event.sample);
        patch.rested_at = None;
        patch.stop_ringing_for(playing, &voice);
        let Some(mut voice) = take_over_voice(patch, playing, voice) else {
            return;
        };
        if voice.hit.is_some() {
            self.cut_drums(patch, playing, &event);
            patch.strike(&mut voice);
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
    /// starts lets its key up and is released instead, the note struck afresh. Where its notes that touch are one held note, a note
    /// starting before the last's release has come, or as it ends, takes the voice on instead, its release called off.
    fn slide_held_voice(
        &mut self,
        patch: &mut Patch,
        playing: &mut VoiceList,
        event: &EngineEvent,
    ) -> bool {
        let joins = patch.joins_notes();
        if !(patch.glides || joins) || patch.voices != 1 || patch.drums().is_some() {
            return false;
        }
        let is_held = |voice: &Voice| {
            voice.cut_at.is_none()
                && voice.is_held()
                && voice.release_due.is_none_or(|due| due >= event.sample)
        };
        let Some(place) = playing.iter().position(is_held) else {
            return false;
        };
        let last_key = playing[place].pitch;
        if self.end_due_with(event.instrument, last_key, event.sample) {
            patch.pressed_keys.release(last_key);
            if !joins {
                playing[place].release_at = Some(event.sample);
                return false;
            }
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

/// The voice, of a number, that sounds what the hand of a note does before the note, from the moment it lands: no note
/// of its own is struck or held on it, and the note takes it over.
fn landing_voice(event: &EngineEvent, id: u64, moment: i64) -> Voice {
    let mut voice = Voice::new(NoteStart {
        id,
        instrument: event.instrument,
        pitch: event.pitch,
        start: moment,
        level: event.velocity / MAX_VELOCITY,
        hit: None,
        words_line: None,
        marks: event.details.marks,
    });
    voice.ended_at = Some(moment);
    voice
}

/// A tone restruck in a voice it takes over: a one-voice instrument's sounding voice in place, or, where every voice
/// is busy, the oldest, which moves to the end, the newest, so that the next note takes the next oldest, as an analog
/// polysynth reassigns a voice. The voice handed back where it takes none over: a drum's hit, a voice to spare, or a
/// note whose oscillators strike an envelope of their own, the voice it steals fading out beside it.
fn take_over_voice(patch: &mut Patch, playing: &mut VoiceList, mut voice: Voice) -> Option<Voice> {
    if voice.hit.is_some() {
        return Some(voice);
    }
    if let Some(place) = voice.place() {
        return take_over_lane(patch, playing, voice, place.lane());
    }
    let sounding = (patch.voices == 1)
        .then(|| playing.iter().position(|old| old.cut_at.is_none() && old.hit.is_none()))
        .flatten();
    let Some(place) = sounding.or_else(|| oldest_busy_voice(playing, patch.voices)) else {
        return Some(voice);
    };
    let has_sounded = playing[place].start < voice.start;
    if has_sounded && patch.has_own_envelope() {
        playing[place].cut_at = Some(voice.start);
        return Some(voice);
    }
    patch.restrike(&mut voice, &playing[place]);
    if sounding.is_some() {
        playing.replace(place, voice);
    } else {
        playing.replace_as_newest(place, voice);
    }
    None
}

/// A note of an engine that plays in lanes restruck in the voice that sounds its lane, so that the lane's sound goes on
/// under it; the voice handed back where no voice sounds the lane.
fn take_over_lane(
    patch: &mut Patch,
    playing: &mut VoiceList,
    mut voice: Voice,
    lane: usize,
) -> Option<Voice> {
    let Some(place) = playing.iter().position(|old| old.is_in_lane(lane)) else {
        return Some(voice);
    };
    patch.restrike(&mut voice, &playing[place]);
    playing.replace(place, voice);
    None
}

/// Whether an instrument's other keys are all up at a sample: none of its voices still held, as the Organ's percussion
/// asks of a key going down.
fn keys_down_at(playing: &VoiceList, sample: i64) -> KeysDown {
    let held = |voice: &Voice| {
        voice.hit.is_none()
            && voice.cut_at.is_none()
            && voice.ended_at.is_none()
            && voice.release_at.is_none_or(|released| released > sample)
    };
    if playing.iter().any(held) {
        KeysDown::OthersHeld
    } else {
        KeysDown::AllUp
    }
}
