// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a note finds and starts its voice: a free voice, the oldest busy one restarted in place, a one-voice instrument's slide, and the drums' cuts.

use std::collections::BinaryHeap;

use llamatron_names::wire::event::{
    ALL_OFF, CONTROL, NOTE_OFF, NOTE_ON, PLAY_STARTED, PLAY_STOPPED, SCALE_LOWER, SCALE_ROOT,
    SCALE_UPPER, SCENE_STARTED, TEMPO_COARSE, TEMPO_FINE,
};

use super::{
    Engine, Event, Trash, MOST_VOICES, OVERLAP_TOLERANCE_SECONDS, TEMPO_PART, TEMPO_TENTHS,
};
use crate::dsp::MAX_VELOCITY;
use crate::instrument::clip_scale::ClipScale;
use crate::instrument::patch::voice::{Struck, Voice};
use crate::instrument::patch::voice_list::VoiceList;
use crate::instrument::patch::{Patch, Sound};

impl Engine {
    pub(super) fn begin(&mut self, mut event: Event) {
        let instrument = event.instrument;
        if self.instruments.get(instrument).is_none_or(Option::is_none) {
            if let Some(hit) = event.hit.take() {
                self.throw_away(Trash::Hit(hit));
            }
            return;
        }
        self.tell_effects(&event);
        match event.kind {
            NOTE_ON => self.note_on(event),
            NOTE_OFF => {
                for voice in self.voices_of(instrument) {
                    if voice.pitch == event.pitch
                        && voice.release_at.is_none()
                        && voice.hit.is_none()
                    {
                        voice.release_at = Some(event.sample);
                    }
                }
            }
            ALL_OFF => {
                let patch = self.instruments[instrument].as_ref();
                let rings_out = patch.is_some_and(|patch| patch.rings_out());
                for voice in self.voices_of(instrument) {
                    if (voice.hit.is_some() || rings_out) && voice.cut_at.is_none() {
                        voice.cut_at = Some(event.sample);
                    } else if voice.hit.is_none() && voice.release_at.is_none() {
                        voice.release_at = Some(event.sample);
                    }
                }
            }
            SCENE_STARTED => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.lfos.scene_started();
                }
            }
            CONTROL => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.set_control(event.pitch as usize, event.velocity);
                }
            }
            PLAY_STARTED => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.lfos.play_started();
                }
            }
            PLAY_STOPPED => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.lfos.play_stopped();
                }
            }
            TEMPO_COARSE => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    patch.tempo_coarse = event.velocity;
                }
            }
            TEMPO_FINE => {
                if let Some(patch) = self.instruments[instrument].as_mut() {
                    let tenths = patch.tempo_coarse * TEMPO_PART + event.velocity;
                    let tempo = tenths / TEMPO_TENTHS;
                    patch.set_tempo(tempo);
                    // The mixers' synced delays follow the song's tempo, which every instrument is told.
                    self.mixers.set_tempo(tempo);
                }
            }
            _ => {}
        }
    }

    /// Tell an instrument's effects what they follow of an event: the notes struck and let go, and the clip's scale,
    /// which comes in three parts and is set by the last.
    fn tell_effects(&mut self, event: &Event) {
        let Some(patch) = self.instruments[event.instrument].as_mut() else {
            return;
        };
        let part = event.velocity as u8;
        match event.kind {
            NOTE_ON => patch.effects.note_on(event.pitch as i64),
            NOTE_OFF => patch.effects.note_off(event.pitch as i64),
            ALL_OFF => patch.effects.notes_off(),
            SCALE_ROOT => patch.scale_parts[0] = part,
            SCALE_LOWER => patch.scale_parts[1] = part,
            SCALE_UPPER => {
                let [root, lower] = patch.scale_parts;
                patch
                    .effects
                    .set_scale(ClipScale::from_parts(root, lower, part));
            }
            _ => {}
        }
    }

    pub(super) fn note_on(&mut self, event: Event) {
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
        mut event: Event,
    ) {
        let instrument = event.instrument;
        // A one-voice instrument with Glide on slides to a note that starts while its last is still held, at its Glide
        // time, its envelopes going on, as a monosynth plays legato; a note that starts as the last ends is struck afresh.
        // A one-voice instrument given a chord, its notes starting together, plays its lowest, as a monosynth's low-note
        // priority does: a higher note starting with a lower one is let go, a lower one takes the voice.
        if patch.drums().is_some() && event.hit.is_none() {
            return;
        }
        if patch.voices == 1 && patch.drums().is_none() {
            let together = playing.iter().any(|voice| {
                voice.start == event.sample && voice.pitch <= event.pitch && voice.cut_at.is_none()
            });
            if together {
                if let Some(hit) = event.hit.take() {
                    self.throw_away(Trash::Hit(hit));
                }
                return;
            }
        }
        if patch.glides && patch.voices == 1 && patch.drums().is_none() {
            let held = playing
                .iter()
                .position(|voice| voice.release_at.is_none() && voice.cut_at.is_none());
            if let Some(place) = held {
                let pitch = playing[place].pitch;
                if self.end_due_with(instrument, pitch, event.sample) {
                    playing[place].release_at = Some(event.sample);
                } else {
                    patch.slide_to(&mut playing[place], event.pitch, event.sample);
                    return;
                }
            }
        }
        if playing.is_full() || self.voice_count() + playing.len() >= MOST_VOICES {
            self.counts.dropped_notes += 1;
            if let Some(hit) = event.hit.take() {
                self.throw_away(Trash::Hit(hit));
            }
            return;
        }
        self.next_voice += 1;
        let mut voice = Voice::new(Struck {
            id: self.next_voice,
            instrument,
            pitch: event.pitch,
            start: event.sample,
            level: event.velocity / MAX_VELOCITY,
            hit: event.hit.take(),
        });
        // A one-voice instrument struck again while its last note still sounds restrikes in place, from where it was.
        if voice.hit.is_none() && patch.voices == 1 {
            let sounding = playing
                .iter()
                .position(|old| old.cut_at.is_none() && old.hit.is_none());
            if let Some(place) = sounding {
                patch.begin(&mut voice);
                voice.restrike_from(&playing[place]);
                patch.retune(&mut voice);
                playing.replace(place, voice);
                return;
            }
        }
        // An instrument whose every voice is busy takes its oldest and restarts it in place for the new note, as an
        // analog polysynth reassigns a voice: its oscillators and filter carry on and its envelopes rise from where
        // they are, with no second voice fading beside it. The voice moves to the end, the newest, so that the next
        // note takes the next oldest.
        if voice.hit.is_none() {
            if let Some(place) = oldest_busy_voice(playing, patch.voices) {
                patch.begin(&mut voice);
                voice.restrike_from(&playing[place]);
                patch.retune(&mut voice);
                playing.replace_as_newest(place, voice);
                return;
            }
        }
        if voice.hit.is_some() {
            self.cut_drums(patch, playing, &event);
            patch.lfos.note_on();
        } else {
            patch.begin(&mut voice);
        }
        // The list was not full above, so a voice is never handed back; were it, its hit would go off the audio thread.
        if let Err(refused) = playing.push(voice) {
            self.counts.dropped_notes += 1;
            if let Some(hit) = refused {
                self.throw_away(Trash::Hit(hit));
            }
        }
    }

    /// Every voice of every instrument, in the order they began, for a test to read.
    #[cfg(test)]
    pub(super) fn voices_in_order(&self) -> Vec<&Voice> {
        let mut voices: Vec<&Voice> = self
            .instruments
            .iter()
            .flatten()
            .flat_map(|patch| patch.playing.iter())
            .collect();
        voices.sort_by_key(|voice| voice.id);
        voices
    }

    /// How many voices sound, every instrument's together.
    pub(super) fn voice_count(&self) -> usize {
        self.instruments
            .iter()
            .flatten()
            .map(|patch| patch.playing.len())
            .sum()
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
            let Some(hit) = self.instruments[number]
                .as_mut()
                .and_then(|patch| patch.playing.remove_newest())
            else {
                return;
            };
            if let Some(hit) = hit {
                self.throw_away(Trash::Hit(hit));
            }
        }
    }

    /// The voices still sounding, each its number and pitch, in the order they began: what a test of sliding reads.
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
        let is_end = |event: &Event| {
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
    pub(super) fn cut_drums(&mut self, patch: &Patch, playing: &mut VoiceList, event: &Event) {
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
    let Sound::Drums(drums) = &patch.sound else {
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
    let sounding = playing
        .iter()
        .filter(|voice| voice.cut_at.is_none())
        .count();
    if sounding < most {
        return None;
    }
    playing.iter().position(|voice| voice.cut_at.is_none())
}
