// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A compiled instrument and its sounding notes.
//!
//! A voice of parts runs a sample at a time: its envelopes; the matrix, from the envelopes, the LFOs, its velocity, key and a
//! random value; the oscillator, its pitch moved by glide and the matrix; its filter, its cutoff
//! moved by Env2 through the Env amount, key tracking and the matrix; and the amp, Env1
//! times its velocity, moved by the matrix. A filter is each note's own, or the instrument's, shared by every note and moved
//! by the newest, as a paraphonic synth's is.
//!
//! A drum instrument's notes replay hits rendered ahead on the reader thread (drums.rs), cutting the last hit unless they
//! overlap, and choking the others of their group.
//!
//! Everything here is compiled on the reader thread; the audio callback only plays, allocating nothing.

pub(crate) mod compile;
pub(crate) mod drum;
mod ending;
pub(crate) mod kit;
pub(crate) mod modular;
mod note_modulators;
pub(crate) mod pressed_keys;
pub(crate) mod right;
pub(crate) mod shared_filter;
mod sounding;
pub mod voice;
pub(crate) mod voice_list;

use std::ops::Range;

use llamatron_synthesis::drums::HitSamples;
use llamatron_synthesis::dsp::smoother::{EditGlide, SETTLED};
use llamatron_synthesis::dsp::{
    PlaySeed, Random, CENTS_A_SEMITONE, FIRST_TEMPO, MIDDLE_C, MOST_FRAMES, SEMITONES_AN_OCTAVE,
};
use llamatron_synthesis::effects::chain::EffectChain;
use llamatron_synthesis::effects::knobs::UNMOVED;
use llamatron_synthesis::pictures::movement::NoteOnPictures;
use llamatron_synthesis::synth::amp::{AmpLevel, AmpState};
use llamatron_synthesis::synth::envelopes::{
    EnvelopeMemory, NoteTime, ENV1_PLACE, ENV2_PLACE, ENV3_PLACE, ENVELOPE_COUNT,
};
use llamatron_synthesis::synth::filters::FilterModulation;
use llamatron_synthesis::synth::matrix::{DestinationSums, KnobRoute, SourceValues};
use llamatron_synthesis::synth::modulators::controls::ControlBank;
use llamatron_synthesis::synth::modulators::snail::WEIGHTED_COUNT;
use llamatron_synthesis::synth::modulators::{LfoBank, LFO_COUNT};
use llamatron_synthesis::synth::note_details::{NoteStyle, CUT_FADE_SECONDS};
use llamatron_synthesis::synth::oscillators::source::{SourceSpan, SOURCE_SPAN};
use llamatron_synthesis::synth::oscillators::{
    self, ComingNote, LaneEnd, OscillatorModulation, SampledNote, BAND_SPAN, OWN_OSCILLATORS,
};
use llamatron_synthesis::synth::sound::glide::Glide;
use llamatron_synthesis::synth::struck::{NoteSources, StruckShare, StruckValue};

use crate::engine::metering::OutputTap;
use crate::engine::safety::is_runaway;
use crate::instrument::patch::ending::PatchEnding;
use crate::instrument::patch::kit::{Drums, StereoGains};
use crate::instrument::patch::modular::{PartsVoice, SharedFilterMove};
use crate::instrument::patch::note_modulators::{NewestNote, NoteModulators, NoteSample};
use crate::instrument::patch::pressed_keys::PressedKeys;
use crate::instrument::patch::right::RightChannel;
use crate::instrument::patch::shared_filter::ChunkSamples;
use crate::instrument::patch::sounding::{sounding_note, LastRead};
use crate::instrument::patch::voice::Voice;
use crate::instrument::patch::voice_list::VoiceList;
use crate::mixers::{MixerSend, Mixers, SideLevels};

const MOST_AMP: f64 = 2.0;
/// What the random numbers an instrument's notes draw start from, before the instrument's seed moves it.
const NOTES_SEED: u64 = 101;
/// How soon after a note's end the next must start to join it, where an instrument's notes that touch are one held
/// note.
const JOIN_SECONDS: f64 = 0.03;
/// On an instrument that plays in lanes whose sound ends at a later note, how long after a later note's start a note's
/// end is only late, its lane stopped there, rather than the note chosen to sound on.
const LATE_WITHIN: f64 = 0.15;
pub(crate) const LONGEST_RING_SECONDS: f64 = 30.0;
pub(crate) const VELOCITY_STEP: i64 = 8;

/// What an instrument plays: a voice of parts, or drums whose hits stand in for its oscillators in a voice of parts.
pub(crate) enum CompiledSound {
    Modular(Box<PartsVoice>),
    Drums(Drums, Box<PartsVoice>),
}

impl CompiledSound {
    /// The voice of parts its notes or its hits play through.
    pub(crate) fn modular(&self) -> &PartsVoice {
        match self {
            CompiledSound::Modular(modular) | CompiledSound::Drums(_, modular) => modular,
        }
    }

    pub(crate) fn modular_mut(&mut self) -> &mut PartsVoice {
        match self {
            CompiledSound::Modular(modular) | CompiledSound::Drums(_, modular) => modular,
        }
    }
}

/// A compiled instrument.
pub struct Patch {
    pub(crate) sound: CompiledSound,
    /// Its volume, and the submixer and pan it plays into.
    pub placing: MixerSend,
    /// Its level on each side, by its volume and its pan, gliding to an edit's.
    side_levels: SideLevels,
    /// The seed of the play it was put in place for.
    play: PlaySeed,
    pub(crate) voices: usize,
    /// Whether a one-voice instrument slides into a note that overlaps the last, as a glided step does; when off, every
    /// note is struck afresh.
    pub(crate) glides: bool,
    glide: Glide,
    pub(crate) effects: EffectChain,
    pub(crate) knob_routes: Vec<KnobRoute>,
    pub lfos: LfoBank,
    pub buffer: Vec<f32>,
    /// What the other voices have added, while a fading voice is worked out alone.
    set_aside: Vec<f32>,
    pub(crate) right: Option<Box<RightChannel>>,
    pub(crate) used: bool,
    /// Whether it tells its newest note, for the pictures of its parts, and that note as the last chunk ended, none
    /// where it no longer sounds.
    tells_note: bool,
    sounding: Option<NoteOnPictures>,
    /// How many more samples the effects keep sounding after the last voice ended, so that a delay's echoes ring out.
    pub(crate) tail_left: usize,
    /// Each MIDI CC, gliding to its last message's value, which the Mod Matrix's CC sources read.
    pub(crate) controls: ControlBank,
    /// How much of the last edit's move its parts' settings have still to go, which every voice reads.
    pub(crate) edit_glide: EditGlide,
    /// The coarse part of a tempo being sent, waiting for its fine part (engine/mod.rs, TEMPO_COARSE).
    pub(crate) tempo_coarse: f64,
    /// The song's tempo as last sent, in quarter notes a minute, none until one is.
    tempo: Option<f64>,
    /// The instrument's sounding voices, in the order they began, with room made when the patch is built so that the
    /// audio thread never makes more: an instrument is worked out whole, its voices with it.
    pub(crate) playing: VoiceList,
    /// The keys held down on the instrument, whose span an oscillator type may play, as Growl's Duo does.
    pub(crate) pressed_keys: PressedKeys,
    /// The sample at which the last note of the instrument that was down ended, none while a note is down.
    pub(crate) rested_at: Option<i64>,
    /// The hits of drum voices that ended this block, kept for the engine to throw away off the audio thread, since the
    /// instrument may be worked out on another thread.
    pub(crate) spent: Vec<HitSamples>,
    /// What the instrument's last block came to, and how long it took, in seconds.
    pub(crate) worked: BlockOutcome,
    pub(crate) work_seconds: f64,
    /// How it comes to silence once the song no longer plays it.
    ending: PatchEnding,
    /// How far into the chunk being worked out its voices have played, none until the chunk is readied; and how far its
    /// LFOs and Snails have moved on through it.
    played: Option<usize>,
    modulated: usize,
    /// The chunk being worked out.
    chunk: Chunk,
    rate: f64,
}

/// A chunk of the stream the engine works out: its first sample and how many samples it holds.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Chunk {
    pub(crate) start: i64,
    pub(crate) frames: usize,
}

impl Chunk {
    /// Where a sample of the stream falls in the chunk, held to the chunk.
    pub(crate) fn place_of(self, sample: i64) -> usize {
        (sample - self.start).clamp(0, self.frames as i64) as usize
    }
}

/// What an instrument's block came to: nothing sounded and nothing rang, it ran away and must be recovered, or it
/// sounded and is mixed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum BlockOutcome {
    #[default]
    Silent,
    RanAway,
    Sounded,
}

/// How many voices an instrument has room for at once, its held notes, their releases and a drum's ringing hits; a
/// note past them is dropped, as a note past the engine's own limit is.
pub(crate) const MOST_VOICES_AN_INSTRUMENT: usize = 64;

impl Patch {
    /// Seed what makes the instrument a unit of its own by its number and the play's seed: its filter's parts' spread,
    /// its oscillators' drift and stray, the paths its Snails wander and its LFOs' random steps, its effects' motion and
    /// noise; and the random numbers its notes draw, each note's start phases among them, so that two instruments'
    /// notes starting together start apart.
    pub(crate) fn seed_unit(&mut self, number: usize, play: PlaySeed) {
        self.play = play;
        let seed = play.mixed(number as u64 + 1);
        self.lfos.seed(seed);
        self.effects.seed(seed);
        let modular = self.sound.modular_mut();
        modular.random = Random::new(NOTES_SEED.wrapping_add(seed));
        if let Some(filter) = modular.filter.as_mut() {
            filter.seed_unit(seed);
        }
        modular.oscillator.seed_unit(seed);
    }

    /// Go on from the memory of the sound an edit replaces, which is thrown away after, as its voices go on from
    /// theirs (carry): its effects' motion and how long they still ring, so that a tail or a held sound goes on after
    /// an edit made once the last note has ended; its LFOs and Snails where they stood, at the song's tempo; each CC's
    /// last value; the keys held down, and since when no note is down; and the memory of its parts (modular's carry).
    /// Only the settings are the edit's, and each that moves glides there from where the old sound had it, the edit's
    /// glide starting again; its volume and pan glide in the middle of a play alone, a new play starting at its own at
    /// once.
    pub(crate) fn carry_memory(&mut self, from: &mut Patch) {
        if self.play == from.play {
            self.side_levels.carry(&from.side_levels);
        }
        self.effects.carry(&mut from.effects);
        self.pressed_keys = from.pressed_keys;
        self.rested_at = from.rested_at;
        self.tail_left = from.tail_left;
        self.lfos.carry(&from.lfos);
        if let Some(tempo) = from.tempo {
            self.set_tempo(tempo);
        }
        self.controls.carry(&from.controls);
        self.tempo_coarse = from.tempo_coarse;
        self.sound.modular_mut().carry(from.sound.modular(), from.edit_glide.left());
        self.edit_glide.start();
        if let (Some(channel), Some(old)) = (self.right.as_deref_mut(), from.right.as_deref()) {
            channel.carry(old);
        }
    }

    /// Take a MIDI CC's new value, 0 to 127, for the Mod Matrix's CC sources.
    pub fn set_control(&mut self, number: usize, value: f64) {
        self.controls.set(number, value);
    }

    /// Back to rest after a runaway: filters and effects cleared, so that its next note plays clean.
    pub(crate) fn reset(&mut self) {
        self.effects.reset();
        let modular = self.sound.modular_mut();
        modular.shared.reset();
        modular.whole_amp = AmpState::default();
        modular.right_whole_amp = AmpState::default();
        modular.octaves = StruckValue::default();
        modular.resonance = StruckValue::default();
        if let Some(channel) = self.right.as_deref_mut() {
            channel.reset();
        }
    }

    /// Whether its notes that touch are one held note, a note starting within JOIN_SECONDS of the last's end taking
    /// its voice on at the new pitch.
    pub fn joins_notes(&self) -> bool {
        self.sound.modular().oscillator.joins_notes()
    }

    /// Whether its voices play the keys held down, each going on while any is held (Growl's Duo).
    pub(crate) fn plays_held_keys(&self) -> bool {
        self.sound.modular().oscillator.plays_held_keys()
    }

    /// How many samples a note's release waits for the next note to join it: JOIN_SECONDS where its notes join, else
    /// none.
    pub(crate) fn join_wait(&self) -> i64 {
        if self.joins_notes() {
            (JOIN_SECONDS * self.rate).round() as i64
        } else {
            0
        }
    }

    /// End a voice's note at a sample, as its key comes up or as it is written: the voice released, or, where its lane
    /// goes on sounding, only noted as ended, unless a later note that stops the lane has just started. The instrument
    /// rests from then on where no other note is down.
    pub(crate) fn end_note(&mut self, playing: &mut VoiceList, place: usize, sample: i64) {
        let is_released = self.sound.modular().oscillator.lane_end() == LaneEnd::AtItsEnd
            || self.has_ended_late(playing, &playing[place], sample);
        let voice = &mut playing[place];
        if is_released {
            voice.release_at = Some(sample);
        } else {
            voice.ended_at = Some(sample);
        }
        let is_down = |voice: &Voice| voice.is_held() && voice.cut_at.is_none();
        self.rested_at = (!playing.iter().any(is_down)).then_some(sample);
    }

    /// Whether a note that ends at a sample does so shortly after the start of a later note that stops its lane.
    fn has_ended_late(&self, playing: &VoiceList, voice: &Voice, sample: i64) -> bool {
        let late = (LATE_WITHIN * self.rate).round() as i64;
        playing.iter().any(|later| sample - later.start <= late && self.is_stopped_by(voice, later))
    }

    /// Release every voice that rings past its note's end and whose lane a new note stops, as that note starts.
    pub(crate) fn stop_ringing_for(&self, playing: &mut VoiceList, new: &Voice) {
        for voice in playing.iter_mut() {
            if voice.is_ringing() && self.is_stopped_by(voice, new) {
                voice.release_at = Some(new.start);
            }
        }
    }

    /// Whether a later note stops the lane of a voice.
    fn is_stopped_by(&self, voice: &Voice, later: &Voice) -> bool {
        let oscillator = &self.sound.modular().oscillator;
        let placed = |voice: &Voice| oscillator.placed(voice.pitch, voice.marks.style, voice.level);
        let (Some(earlier), Some(new)) = (placed(voice), placed(later)) else {
            return false;
        };
        let apart = (later.start - voice.start) as f64 / self.rate;
        oscillator.is_stopped_by(&earlier, &new, apart)
    }

    /// Whether the instrument says lines of Words, each started by a pass of a pattern, its notes only steering its
    /// pitch (SYN-37.16).
    pub(crate) fn says_words(&self) -> bool {
        match &self.sound {
            CompiledSound::Modular(modular) => modular.oscillator.says_words(),
            CompiledSound::Drums(..) => false,
        }
    }

    /// Whether each note strikes an envelope of its oscillator's own, whatever else closes it.
    pub(crate) fn has_own_envelope(&self) -> bool {
        match &self.sound {
            CompiledSound::Modular(modular) => modular.oscillator.rings_out(),
            CompiledSound::Drums(..) => false,
        }
    }

    /// Whether a note rings past its end, by an envelope of its oscillator's own.
    pub(crate) fn rings_out(&self) -> bool {
        match &self.sound {
            CompiledSound::Modular(modular) => modular.rings_out(),
            CompiledSound::Drums(..) => false,
        }
    }

    pub(crate) fn drums(&self) -> Option<&Drums> {
        match &self.sound {
            CompiledSound::Drums(drums, _) => Some(drums),
            CompiledSound::Modular(_) => None,
        }
    }

    /// Ready the patch for a chunk: its LFOs not yet moved on through it, and its shared filter's movement held where
    /// the newest note left it.
    pub fn ready(&mut self, frames: usize) {
        self.modulated = 0;
        let modular = self.sound.modular_mut();
        let frames = frames.min(MOST_FRAMES);
        modular.shared_octaves[..frames].fill(modular.octaves.last());
        modular.shared_resonance[..frames].fill(modular.resonance.last());
    }

    /// Move the CCs, LFOs and Snails on through the chunk up to a place in it, from where they last stood, so that an
    /// event changing them (a tempo, a CC, a restart) changes them from its own sample on.
    fn modulate_up_to(&mut self, place: usize) {
        if place <= self.modulated {
            return;
        }
        self.controls.advance(self.modulated..place);
        self.edit_glide.advance(self.modulated..place);
        if self.lfos.is_on() {
            let noted = self.sound.modular().noted_weights;
            self.lfos.advance(self.modulated..place, &self.controls, &noted);
        }
        self.modulated = place;
    }

    /// Start a note on a voice made for it.
    pub fn begin(&mut self, voice: &mut Voice) {
        self.strike(voice);
        let (rate, tempo) = (self.rate, self.tempo());
        let modular = self.sound.modular_mut();
        modular.last_pitch = Some(voice.pitch);
        voice.filter.seed(voice.random);
        voice.right_filter.seed(voice.random);
        let words_line = voice.oscillator.words_line;
        voice.oscillator.placed =
            modular.oscillator.placed(voice.pitch, voice.marks.style, voice.level);
        voice.oscillator.placed =
            voice.oscillator.placed.map(|placed| placed.struck_at(tempo, voice.random));
        modular.oscillator.begin(&mut voice.oscillator, voice.pitch, words_line);
        modular.oscillator.free_run(&mut voice.oscillator, voice.random, voice.start as f64 / rate);
        modular.oscillator.begin_among(&mut voice.oscillator, voice.keys_down);
    }

    /// How many samples before a note of a style the hand that plays it lands, as its oscillators say.
    pub(crate) fn lands_before(&self, style: &NoteStyle) -> u32 {
        (self.sound.modular().oscillator.lands_before(style) * self.rate).round() as u32
    }

    /// Whether the hand that lands for a note of a style is heard before the note, also in a lane that nothing sounds.
    pub(crate) fn is_heard_landing(&self, style: &NoteStyle) -> bool {
        self.sound.modular().oscillator.is_heard_landing(style)
    }

    /// Land the hand that plays a coming note, so many samples before the note, on what a voice's oscillators sound;
    /// nothing else of the voice changes. Its random number is the one the next note struck draws, not drawn here, so
    /// that a landing changes no note's own.
    pub(crate) fn land(&self, voice: &mut Voice, coming: ComingNote, samples: u32) {
        let modular = self.sound.modular();
        let random = modular.random.clone().between(-1.0, 1.0);
        let note = ComingNote { random, ..coming };
        modular.oscillator.land(&mut voice.oscillator, &note, samples);
    }

    /// Strike what a drum's hit and a note of the oscillators strike alike: the LFOs each note restarts, the voice's
    /// random value and its envelopes, and the filter the notes share, which the voice moves as the newest note.
    pub(crate) fn strike(&mut self, voice: &mut Voice) {
        self.lfos.note_on();
        self.strike_shared_filter();
        let note = voice.struck_note(self.rate);
        let modular = self.sound.modular_mut();
        voice.random = modular.random.between(-1.0, 1.0);
        for place in 0..ENVELOPE_COUNT {
            voice.envelopes[place] =
                modular.envelopes[place].start(&mut modular.memory[place], note);
        }
        modular.newest = voice.id;
    }

    /// Let a struck note move the filter the notes share: at once, or, while it still rings, from where the last note
    /// left it, so that the filter makes no step under the notes sounding through it.
    fn strike_shared_filter(&mut self) {
        let is_ringing = self.is_shared_filter_ringing();
        let modular = self.sound.modular_mut();
        modular.struck = StruckShare::settled(self.rate);
        if is_ringing {
            modular.struck.start();
            modular.octaves.strike();
            modular.resonance.strike();
        }
    }

    /// Ready a voice carried into this sound from another while it sounds, as a live edit swaps an instrument's sound:
    /// each part of a kind the old sound's was not, its oscillators or an envelope, starts afresh for this one, an
    /// envelope rising from where the old one had reached; a part of the same kind goes on as it was, keeping nothing it
    /// worked out from the old sound's settings (the oscillators' carry), an envelope gliding from the level it gave to
    /// its edited one's. Its LFOs, its
    /// randomness and the instrument's memory are left as they are, since no new note is struck.
    pub(crate) fn carry(&self, voice: &mut Voice, from: &Patch) {
        let (new, old) = (self.sound.modular(), from.sound.modular());
        new.oscillator.carry(&mut voice.oscillator, &old.oscillator, voice.pitch);
        if std::mem::discriminant(&new.oscillator) != std::mem::discriminant(&old.oscillator) {
            let words_line = voice.oscillator.words_line;
            new.oscillator.begin(&mut voice.oscillator, voice.pitch, words_line);
            let began = voice.start as f64 / self.rate;
            new.oscillator.free_run(&mut voice.oscillator, voice.random, began);
        }
        let note = voice.struck_note(self.rate);
        for place in 0..ENVELOPE_COUNT {
            let (part, was) = (&new.envelopes[place], &old.envelopes[place]);
            if std::mem::discriminant(part) == std::mem::discriminant(was) {
                voice.envelopes[place].glide_from_last();
                continue;
            }
            // Started without the instrument's memory, so that carrying a note changes nothing another note hears.
            let mut memory = EnvelopeMemory::default();
            let reached = voice.envelopes[place].last;
            let mut state = part.start(&mut memory, note);
            part.restart_from(&mut state, &mut memory, reached);
            voice.envelopes[place] = state;
        }
    }

    /// Start a voice for a note from where the voice it takes over was: its oscillators and filter carry on and each
    /// envelope restarts from where the old one had reached, by its own type, with no second voice fading beside it.
    pub(crate) fn restrike(&mut self, voice: &mut Voice, old: &Voice) {
        self.begin(voice);
        voice.restrike_from(old, self.rate);
        let modular = self.sound.modular_mut();
        for place in 0..ENVELOPE_COUNT {
            let reached = old.envelopes[place].last;
            let (part, memory) = (&modular.envelopes[place], &mut modular.memory[place]);
            part.restart_from(&mut voice.envelopes[place], memory, reached);
        }
        self.retune(voice);
    }

    /// Tune a restruck voice's oscillators to the note it now plays, where its type holds the pitch (Pocket's period),
    /// strike them again by whether the other keys were up, and start again the LFOs that each note restarts, since the
    /// restrike carried on from the old note's state.
    fn retune(&self, voice: &mut Voice) {
        self.lfos.restart_in(&mut voice.lfo_cycles);
        let oscillator = &self.sound.modular().oscillator;
        oscillator.retune(&mut voice.oscillator, voice.pitch, oscillators::Sweep::Restarts);
        oscillator.begin_among(&mut voice.oscillator, voice.keys_down);
    }

    /// Slide a held note to a new pitch from a sample, legato, its envelopes going on, and the release it was waiting
    /// for, where it joins the next note, called off.
    pub(crate) fn slide_to(&mut self, voice: &mut Voice, pitch: f64, sample: i64) {
        voice.release_due = None;
        let glided = self.glided(voice, sample as f64);
        voice.glide_from = voice.pitch + glided;
        voice.pitch = pitch;
        voice.glide_at = sample;
        let modular = self.sound.modular_mut();
        let goes_on = oscillators::Sweep::GoesOn;
        modular.oscillator.retune(&mut voice.oscillator, pitch, goes_on);
        modular.last_pitch = Some(pitch);
        modular.newest = voice.id;
    }

    fn glided(&self, voice: &Voice, place: f64) -> f64 {
        if !self.glide.takes_time() {
            return 0.0;
        }
        let distance = voice.glide_from - voice.pitch;
        self.glide.remaining(distance, place - voice.glide_at as f64)
    }

    /// Add a voice's part of the chunk starting at a sample to the patch's buffer, the voice alone, and return whether
    /// it still sounds.
    #[cfg(any(test, feature = "testing"))]
    pub fn play(&mut self, voice: &mut Voice, start: i64, frames: usize) -> bool {
        self.chunk = Chunk { start, frames };
        self.modulate_up_to(frames);
        for within in self.spans(0..frames) {
            self.run_source(std::iter::once(voice.pitch), start, &within);
            if !self.play_within(voice, start, within) {
                return false;
            }
        }
        true
    }

    /// The spans of a part of a chunk its voices play through together: the whole part, or, where the oscillators'
    /// type has a shared source, a span of it at a time, the source worked out before each.
    fn spans(&self, part: Range<usize>) -> impl Iterator<Item = Range<usize>> {
        let span = if self.sound.modular().oscillator.has_shared_source() {
            SOURCE_SPAN
        } else {
            part.len().max(1)
        };
        let end = part.end;
        part.step_by(span).map(move |at| at..(at + span).min(end))
    }

    /// Work out the oscillators' shared source through a span of the chunk starting at a sample, for the keys of the
    /// pitches given, bent by the newest note's pitch modulation.
    fn run_source(&mut self, keys: impl Iterator<Item = f64>, start: i64, within: &Range<usize>) {
        let modular = self.sound.modular_mut();
        let span = SourceSpan {
            at: within.start,
            first: start + within.start as i64,
            count: within.len(),
            bend: modular.newest_bend,
        };
        modular.oscillator.run_source(span, keys);
    }

    /// Add a voice's part of a span of the chunk starting at a sample to the patch's buffer, and return whether it still
    /// sounds.
    fn play_within(&mut self, voice: &mut Voice, start: i64, within: Range<usize>) -> bool {
        let offset = voice.start - start;
        if offset >= within.end as i64 {
            return true;
        }
        let offset = offset.max(within.start as i64) as usize;
        let chunk = BlockSpan { first: start + offset as i64, offset, count: within.end - offset };
        voice.release_when_due(chunk.first + chunk.count as i64);
        self.follow_release(voice, start);
        self.used = true;
        let sounds = match voice.cut_at {
            Some(cut) => self.add_faded(voice, chunk, cut),
            None => self.add_voice(voice, chunk),
        };
        sounds && !voice.silent
    }

    /// Tell the sound of a voice's release once, and cut a voice that has rung too long after it.
    fn follow_release(&mut self, voice: &mut Voice, start: i64) {
        let Some(released) = voice.release_at else {
            return;
        };
        let rate = self.rate;
        if !voice.release_told {
            voice.release_told = true;
            let (began, ended) = (voice.start as f64 / rate, released as f64 / rate);
            tell_release(&mut self.sound, began, ended);
        }
        if voice.cut_at.is_none() && (start - released) as f64 > LONGEST_RING_SECONDS * rate {
            voice.cut_at = Some(start);
        }
    }

    /// Add a voice's part of a chunk to the buffer, a drum's hit played through the voice's parts as an oscillator's
    /// wave is, and return whether it goes on; a hit that has played to its end leaves its voice silent.
    fn add_voice(&mut self, voice: &mut Voice, chunk: BlockSpan) -> bool {
        self.sound_voice(voice, chunk);
        voice.age += chunk.count;
        true
    }

    /// How loud a note's hit is on each side of a kit, or none for any other sound.
    fn sides(&self, pitch: f64) -> Option<StereoGains> {
        self.drums()?.sides(pitch)
    }

    /// Add a voice's part of a chunk as it fades out from the sample it was cut at, and return whether it still sounds.
    /// It is worked out apart from the other voices, so that only it fades.
    fn add_faded(&mut self, voice: &mut Voice, chunk: BlockSpan, cut: i64) -> bool {
        let began = voice.age;
        self.swap_buffers();
        let goes_on = self.add_voice(voice, chunk);
        let fade = (CUT_FADE_SECONDS * self.rate) as i64;
        let first = chunk.first - cut;
        for place in 0..chunk.count {
            let gain = (1.0 - (first + place as i64) as f64 / fade as f64).clamp(0.0, 1.0);
            self.buffer[chunk.offset + place] *= gain as f32;
            if let Some(channel) = self.right.as_deref_mut() {
                channel.buffer[chunk.offset + place] *= gain as f32;
            }
        }
        self.add_set_aside(chunk);
        let played = (voice.age - began) as i64;
        goes_on && first + played - 1 < fade
    }

    /// Set aside what the voices before have added, leaving silent buffers for one voice alone.
    fn swap_buffers(&mut self) {
        self.set_aside.fill(0.0);
        std::mem::swap(&mut self.buffer, &mut self.set_aside);
        if let Some(channel) = self.right.as_deref_mut() {
            channel.set_aside.fill(0.0);
            std::mem::swap(&mut channel.buffer, &mut channel.set_aside);
        }
    }

    /// Take back what was set aside, with the one voice's chunk added to it.
    fn add_set_aside(&mut self, chunk: BlockSpan) {
        std::mem::swap(&mut self.buffer, &mut self.set_aside);
        add_chunk(&mut self.buffer, &self.set_aside, chunk);
        if let Some(channel) = self.right.as_deref_mut() {
            std::mem::swap(&mut channel.buffer, &mut channel.set_aside);
            add_chunk(&mut channel.buffer, &channel.set_aside, chunk);
        }
    }

    // Written the plain way, what a chunk keeps the same as one value and a function for each stage of a sample
    // (the modulators, the oscillator's moves, the filter, the amp), a voice with no filter measured 4.9 µs where it
    // takes 4.6 µs, and the acid engine's 26.7 µs where it takes 26.0 µs, whether or not the stages were forced
    // inline; a voice whose filter or oscillator is costly measured the same.
    #[expect(
        clippy::too_many_lines,
        clippy::cognitive_complexity,
        reason = "the audio thread's per-sample loop, whose state stays in locals across the voice's chunk for speed"
    )]
    fn sound_voice(&mut self, voice: &mut Voice, chunk: BlockSpan) {
        let BlockSpan { first, offset, count } = chunk;
        let rate = self.rate;
        let glide = self.glide;
        let keys = self.pressed_keys.span_from(voice.pitch);
        // A drum's hit stands in for the oscillators, on each side of a kit as loud as its drum's place there.
        let hit_sides = self.sides(voice.pitch).unwrap_or(StereoGains { left: 1.0, right: 1.0 });
        let hit = voice.hit.clone();
        let rested_at = self.rested_at;
        let modular = self.sound.modular_mut();
        // A hit rings out on its own past its note's end, as an oscillator with an envelope of its own does.
        let rings_out = modular.rings_out() || hit.is_some();
        let modulators = NoteModulators::new(&self.lfos, &self.controls, voice.pitch);
        let buffer = &mut self.buffer;
        let mut right_channel = self.right.as_deref_mut().filter(|channel| channel.carries_notes());
        let is_newest = voice.id == modular.newest;
        let wants_env2 =
            modular.reads_env2 && (modular.own_filter || is_newest || modular.matrix_reads_env2);
        // What Env 1's level is scaled by to open the Amp: the note's velocity, unless the envelope takes velocity
        // itself.
        let env1_velocity =
            if modular.envelopes[ENV1_PLACE].takes_velocity() { 1.0 } else { voice.level };
        let mut sources = SourceValues::default();
        let note_sources =
            NoteSources { velocity: voice.level, random: voice.random, marks: voice.marks };
        let edits = &self.edit_glide;
        let gliding = glide.takes_time() && voice.glide_from != voice.pitch;
        let mut last_weights = [[0.0; WEIGHTED_COUNT]; LFO_COUNT];
        let mut last_knobs = UNMOVED;
        let mut last_bend = 0.0;
        let mut played = count;
        for place in 0..count {
            let sample = first + place as i64;
            // The table's band is chosen as the note starts and then once a span of the song's samples, from the
            // highest the pitch reached over the span before, so that where a chunk is cut changes nothing.
            if sample == voice.start || sample.rem_euclid(BAND_SPAN) == 0 {
                modular.oscillator.choose_band(&mut voice.oscillator, voice.pitch, voice.reach);
                voice.reach = 0.0;
            }
            let note = NoteTime {
                age: (sample - voice.start) as f64 / rate,
                released: voice.release_at.map(|released| (released - voice.start) as f64 / rate),
            };
            let edit_left = edits.at(offset + place);
            let read = EnvelopeQuery { note, wants_env2, edit_left };
            envelope_levels(modular, voice, read, &mut sources.envelopes);
            // What is left of the move from the note this one was struck over: none on a note that starts a voice.
            let struck_left = voice.struck.as_mut().map_or(SETTLED, StruckShare::next_left);
            sources.oscillator = voice.last_wave;
            sources.oscs = voice.oscillator.sides;
            let at_sample =
                NoteSample { at: offset + place, age: note.age, lfo_cycles: &mut voice.lfo_cycles };
            modulators.read(modular, at_sample, &mut sources);
            let moved = if modular.matrix.routes.is_empty() {
                DestinationSums::default()
            } else {
                voice.sources.move_into(&mut sources, note_sources, struck_left);
                modular.matrix.moved(&sources)
            };
            last_weights = moved.weights;
            last_knobs = moved.knobs;
            // The Mod Matrix's Detune and Fine and the oscillators' own tuning move the pitch, in cents.
            let mut bend =
                moved.pitch + (moved.detune + moved.fine + modular.tuning_cents) / CENTS_A_SEMITONE;
            voice.gliding_pitch = voice.pitch;
            let mut slid = 0.0;
            if gliding {
                let distance = voice.glide_from - voice.pitch;
                slid = glide.remaining(distance, (sample - voice.glide_at) as f64);
                bend += slid;
                voice.gliding_pitch += slid;
            }
            // One oscillator alone, of a type that plays them one by one, its Detune and Fine in cents with its pitch.
            let osc_pitch: [f64; OWN_OSCILLATORS] = std::array::from_fn(|place| {
                moved.osc_pitch[place] + moved.osc_cents[place] / CENTS_A_SEMITONE
            });
            let highest = bend + osc_pitch.iter().fold(0.0, |most: f64, each| most.max(*each));
            voice.reach = voice.reach.max(highest);
            last_bend = bend;
            let moves = OscillatorModulation {
                pitch: bend,
                width: moved.pulse_width,
                interval: moved.interval,
                osc_pitch,
                osc_width: moved.osc_width,
                osc_mix: moved.osc_mix,
                level: moved.level,
                of_type: moved.of_type,
                glide: slid,
                keys,
            };
            let mut wave = 0.0;
            let mut right_wave = 0.0;
            if let Some(hit) = &hit {
                match hit.get((sample - voice.start) as usize) {
                    Some(level) => {
                        wave = f64::from(*level * hit_sides.left);
                        right_wave = f64::from(*level * hit_sides.right);
                    }
                    None => voice.silent = true,
                }
            } else {
                let sampled = SampledNote {
                    pitch: voice.pitch,
                    seconds: note.age,
                    released: note.released,
                    ended: voice.ended_at.map(|ended| (ended - voice.start) as f64 / rate),
                    rested: rested_at.map(|rested| (rested - voice.start) as f64 / rate),
                    moves,
                    rate,
                    at: offset + place,
                    edit_left,
                };
                let out = modular.oscillator.sample(&mut voice.oscillator, sampled);
                wave = out.left;
                right_wave = out.right;
                voice.last_wave = wave.clamp(-1.0, 1.0);
                if out.is_over {
                    voice.silent = true;
                }
            }
            if modular.filter.is_some() {
                let env2 = sources.envelopes[ENV2_PLACE];
                let unfiltered = PreFilterSample {
                    wave,
                    moved: &moved,
                    env2,
                    at: offset + place,
                    is_newest,
                    edit_left,
                    struck_left,
                };
                wave = filter_stage(modular, voice, unfiltered);
            }
            let moved_amp =
                if moved.amp == 0.0 { 1.0 } else { (1.0 + moved.amp).clamp(0.0, MOST_AMP) };
            // Env 1 opens the Amp while To Amp is on; off, the note's gate opens it, as a gate patched into an amp
            // would, its edges rounded so that it never clicks.
            let level = if modular.env1_to_amp {
                sources.envelopes[ENV1_PLACE] * env1_velocity
            } else if modular.oscillator.sets_own_level() {
                1.0
            } else if rings_out {
                voice.level
            } else {
                rounded_gate(note) * voice.level
            };
            let level = voice.opening.moved(level, struck_left);
            let opening = AmpLevel { level, moved: moved_amp, edit_left };
            let out = modular.voice_amp(&mut voice.amp, wave, opening);
            buffer[offset + place] += out as f32;
            if let Some(channel) = right_channel.as_deref_mut() {
                let side = RightSample { wave: right_wave, moved: &moved, opening };
                channel.buffer[offset + place] += right_stage(modular, voice, &side) as f32;
            }
            // A voice whose hit or oscillators end adds nothing after that sample, however the chunk is cut.
            if voice.silent {
                played = place + 1;
                break;
            }
        }
        // The note ends once the Amp has closed for good, since nothing passes it: Env 1 where it opens the Amp, or the
        // note's gate where it opens the Amp in Env 1's place.
        let chunk_end = NoteTime {
            age: (first + count as i64 - voice.start) as f64 / rate,
            released: voice.release_at.map(|released| (released - voice.start) as f64 / rate),
        };
        let closed = if modular.env1_to_amp {
            voice.envelopes[ENV1_PLACE].done
        } else {
            !rings_out && rounded_gate_closed(chunk_end)
        };
        if closed {
            voice.silent = true;
        }
        if is_newest && count > 0 && modular.moves_shared_filter() {
            let sweep = Env2Sweep { env2: sources.envelopes[ENV2_PLACE], edit_left: SETTLED };
            modular.newest_note = NewestNote {
                pitch: voice.pitch,
                start: voice.start,
                lfo_cycles: voice.lfo_cycles,
                sources,
                octaves: cutoff_octaves(modular, voice, sweep),
                played_to: offset + played,
            };
        }
        if is_newest && modular.matrix.moves_weights() {
            modular.noted_weights = last_weights;
        }
        if is_newest && modular.matrix.moves_knobs() {
            modular.noted_knobs = last_knobs;
        }
        if is_newest && count > 0 {
            modular.newest_bend = last_bend;
        }
        if is_newest && count > 0 && self.tells_note {
            let read = LastRead { note: chunk_end, sources: &sources, wants_env2 };
            self.sounding = Some(sounding_note(modular, voice, &modulators, &read));
        }
    }

    /// Have it tell its newest note from the next chunk on, or no longer.
    pub(crate) fn set_tells_note(&mut self, tells_note: bool) {
        self.tells_note = tells_note;
    }

    /// Its newest note as the last chunk ended, where it tells it; none where that note no longer sounds.
    pub(crate) fn sounding_note(&self) -> Option<NoteOnPictures> {
        self.sounding.filter(|_| self.tells_note)
    }

    /// Hear its plugin effects so many spans later than they are given a sound, live, from now on.
    pub(crate) fn set_plugin_reserve(&mut self, spans: usize) {
        self.effects.set_plugin_reserve(spans);
    }

    /// The song's tempo now, in quarter notes a minute, which its LFOs and its effects that follow the tempo take.
    pub(crate) fn set_tempo(&mut self, tempo: f64) {
        self.tempo = Some(tempo);
        self.lfos.set_tempo(tempo);
        self.effects.set_tempo(tempo);
    }

    /// The song's tempo as last sent, in quarter notes a minute, or the first tempo until one is, which a speech
    /// synth's line is fitted to its pass by.
    pub(crate) fn tempo(&self) -> f64 {
        self.tempo.unwrap_or(FIRST_TEMPO)
    }

    /// Move the knobs of the effects that offer the Mod Matrix some, by the newest note's routes and by the whole
    /// instrument's.
    fn move_knobs(&mut self) {
        let modular = self.sound.modular();
        let moves = !self.knob_routes.is_empty() || modular.matrix.moves_knobs();
        let mut knobs = modular.noted_knobs;
        if !moves {
            return;
        }
        for knob in &self.knob_routes {
            knobs[knob.block()][knob.knob().index()] +=
                self.lfos.moved_by(knob.route(), &self.controls);
        }
        self.effects.move_knobs(&knobs);
    }

    /// Finish the chunk's buffer: the shared filter, then the effects in order.
    pub fn finish(&mut self, frames: usize) {
        self.modulate_up_to(frames);
        self.move_knobs();
        let modular = self.sound.modular_mut();
        let stereo_notes = self.right.as_deref_mut().filter(|channel| channel.carries_notes());
        if let Some(channel) = stereo_notes {
            let left =
                ChunkSamples { samples: &mut self.buffer[..frames], first: self.chunk.start };
            channel.finish(modular, left, &self.edit_glide);
            let mut right_amp = modular.right_whole_amp;
            modular.amp_whole(&mut right_amp, &mut channel.buffer[..frames], &self.edit_glide);
            modular.right_whole_amp = right_amp;
        }
        let mut shared = modular.shared;
        let left = ChunkSamples { samples: &mut self.buffer[..frames], first: self.chunk.start };
        modular.filter_shared(&mut shared, left, &self.edit_glide);
        modular.shared = shared;
        let mut whole_amp = modular.whole_amp;
        modular.amp_whole(&mut whole_amp, &mut self.buffer[..frames], &self.edit_glide);
        modular.whole_amp = whole_amp;
        let left = &mut self.buffer[..frames];
        match self.right.as_deref_mut() {
            Some(channel) => {
                let right = &mut channel.buffer[..frames];
                self.effects.apply_stereo(left, right, channel.input);
            }
            None => self.effects.apply_mono(left),
        }
        // A chunk a voice played, one a shared filter rang through or one an effect holds its sound through, while the
        // song plays the instrument, starts the effects' tail afresh; a chunk of their tail alone counts it down.
        let holds = self.effects.is_holding() && self.ending == PatchEnding::Played;
        if self.used || self.is_shared_filter_ringing() || holds {
            let chorus_tail = self.right.as_ref().map_or(0, |right| right.tail_samples());
            self.tail_left = self.effects.tail_samples() + chorus_tail;
        } else {
            self.tail_left = self.tail_left.saturating_sub(frames);
        }
    }

    /// Whether it has work this block: a voice sounding, or its effects still ringing.
    pub(crate) fn is_busy(&self) -> bool {
        !self.playing.is_empty() || self.rings()
    }

    /// Whether the shared filter or the effects are still sounding after the last voice ended, and so must still run.
    pub(crate) fn rings(&self) -> bool {
        self.tail_left > 0 || self.is_shared_filter_ringing()
    }

    /// Whether the filter the notes share, on either side, still rings.
    fn is_shared_filter_ringing(&self) -> bool {
        self.sound.modular().shared.rings()
            || self.right.as_ref().is_some_and(|channel| channel.shared_rings())
    }

    /// Work out the instrument's whole block from a sample: its voices, the shared filter and its effects, each
    /// voice that ended taken out, a drum's spent hit kept for the engine; what the block came to is kept in worked.
    /// It touches nothing but the instrument, so that each instrument can be worked out on a thread of its own.
    pub(crate) fn work_out(&mut self, start: i64, frames: usize) {
        let began = std::time::Instant::now();
        self.work_out_untimed(start, frames);
        self.work_seconds = began.elapsed().as_secs_f64();
    }

    /// Work out the instrument's whole block, as work_out does, untimed.
    fn work_out_untimed(&mut self, start: i64, frames: usize) {
        let mut playing = std::mem::take(&mut self.playing);
        self.play_up_to(&mut playing, Chunk { start, frames }, frames);
        self.playing = playing;
        self.played = None;
        if let PatchEnding::FadesOut(last) = self.ending {
            self.fade_out(last, frames);
            self.worked = BlockOutcome::Sounded;
            return;
        }
        // An instrument with no voice playing still runs while its effects ring, so that a delay's echoes are heard.
        self.worked = if !self.used && !self.rings() {
            BlockOutcome::Silent
        } else if self.is_runaway(frames) {
            BlockOutcome::RanAway
        } else {
            self.finish(frames);
            if self.is_runaway(frames) {
                BlockOutcome::RanAway
            } else {
                BlockOutcome::Sounded
            }
        };
    }

    fn is_runaway(&self, frames: usize) -> bool {
        let right = self.right.as_deref().map(|channel| &channel.buffer[..frames]);
        is_runaway(&self.buffer[..frames]) || right.is_some_and(is_runaway)
    }

    /// Add a block's sides into the submixer it plays into, each turned to its level, a mono instrument's right side its
    /// left one again.
    pub(crate) fn mix_into(&mut self, mixers: &mut Mixers, frames: usize) {
        let right = self.right.as_deref().map_or(&self.buffer, |channel| &channel.buffer);
        let sides = (&self.buffer[..frames], &right[..frames]);
        mixers.add(sides, self.placing.submixer, &mut self.side_levels);
    }

    /// Copy a block's sides to a meter's tap at the levels they are now at.
    pub(crate) fn copy_to(&self, tap: &mut OutputTap, frames: usize) {
        let right = self.right.as_deref().map_or(&self.buffer, |channel| &channel.buffer);
        tap.copy((&self.buffer[..frames], &right[..frames]), self.side_levels.current());
    }

    /// Take the instrument to have been silent through a block, so that an edit's volume and pan are taken at once.
    pub(crate) fn rest_levels(&mut self) {
        self.side_levels.rest();
    }

    /// A block's sides to change in place: the left, and the right where the instrument has one of its own.
    pub(crate) fn sides_mut(&mut self, frames: usize) -> (&mut [f32], Option<&mut [f32]>) {
        let right = self.right.as_mut().map(|channel| &mut channel.buffer[..frames]);
        (&mut self.buffer[..frames], right)
    }

    /// Play the voices through the chunk up to a place in it, on from where they last stood, the chunk readied at its
    /// first play: so that a note starting there changes the voices only from its own sample, and a voice it restrikes
    /// or takes over sounds up to it and goes on from its state there.
    pub(crate) fn play_up_to(&mut self, playing: &mut VoiceList, chunk: Chunk, place: usize) {
        let played = self.played.unwrap_or_else(|| {
            self.open_chunk(chunk);
            0
        });
        let place = place.min(chunk.frames).max(played);
        self.modulate_up_to(place);
        if place > played {
            self.play_voices(playing, chunk.start, played..place);
        }
        self.played = Some(place);
    }

    /// Whether the filter the notes share still sounds, by its own ringing or the voices that play, once its newest
    /// note no longer does.
    fn outlives_newest_note(&self, playing: &VoiceList) -> bool {
        let modular = self.sound.modular();
        let is_newest = |voice: &Voice| voice.id == modular.newest;
        modular.moves_shared_filter()
            && !playing.iter().any(is_newest)
            && (!playing.is_empty() || self.is_shared_filter_ringing())
    }

    /// Move the filter the notes share through a span of the chunk starting at a sample in which its newest note no
    /// longer sounds: the Mod Matrix's routes go on by the LFOs, the Snails and the CCs, all that was the note's own
    /// standing where the note left it.
    fn move_shared_filter(&mut self, start: i64, within: Range<usize>) {
        let modular = self.sound.modular_mut();
        let mut note = modular.newest_note;
        let modulators = NoteModulators::new(&self.lfos, &self.controls, note.pitch);
        for at in within {
            let age = (start + at as i64 - note.start) as f64 / self.rate;
            let at_sample = NoteSample { at, age, lfo_cycles: &mut note.lfo_cycles };
            modulators.read(modular, at_sample, &mut note.sources);
            let moved = modular.matrix.moved(&note.sources);
            let octaves = moved.cutoff + note.octaves;
            modular.move_shared(at, SharedFilterMove { octaves, resonance: moved.resonance });
        }
        modular.newest_note = note;
    }

    /// Ready the instrument for a chunk before its voices play it: its buffers silent, nothing yet played.
    fn open_chunk(&mut self, chunk: Chunk) {
        let frames = chunk.frames;
        self.chunk = chunk;
        self.used = false;
        self.sounding = None;
        self.buffer[..frames].fill(0.0);
        if let Some(channel) = self.right.as_deref_mut() {
            channel.buffer[..frames].fill(0.0);
        }
        self.ready(frames);
    }

    /// Play each voice through a part of the chunk starting at a sample, a span at a time, in the order they began,
    /// taking out each that ended.
    fn play_voices(&mut self, playing: &mut VoiceList, start: i64, part: Range<usize>) {
        for within in self.spans(part) {
            self.run_source(playing.iter().map(|voice| voice.pitch), start, &within);
            let outlived = self.outlives_newest_note(playing);
            if outlived {
                self.move_shared_filter(start, within.clone());
            }
            let mut place = 0;
            while place < playing.len() {
                if self.play_within(&mut playing[place], start, within.clone()) {
                    place += 1;
                    continue;
                }
                // Order matters for taking the oldest, so the voices after it move up.
                let hit = playing.remove(place);
                // The room for spent hits is as large as the room for voices, so a hit always fits.
                if let (Some(hit), true) = (hit, self.spent.len() < self.spent.capacity()) {
                    self.spent.push(hit);
                }
            }
            if !outlived && self.outlives_newest_note(playing) {
                self.move_shared_filter_after_newest(start, within);
            }
        }
    }

    /// Move the filter the notes share through the rest of a span in which its newest note ended, from the sample after
    /// the note's last, so that it moves at the same samples however the chunk is cut.
    fn move_shared_filter_after_newest(&mut self, start: i64, within: Range<usize>) {
        let ended = self.sound.modular().newest_note.played_to;
        let from = ended.clamp(within.start, within.end);
        if from < within.end {
            self.move_shared_filter(start, from..within.end);
        }
    }
}

/// How long the note's gate takes to open the Amp, and to shut it after the release, where it opens the Amp in Env 1's
/// place: a few milliseconds, rounded as a raised cosine, quick enough to sound square and slow enough never to click.
const ROUNDED_EDGE_SECONDS: f64 = 0.003;

/// A raised cosine's middle and its swing about it, by which it runs from 0 to 1.
const RAISED_MIDDLE: f64 = 0.5;
const RAISED_SWING: f64 = 0.5;

/// The note's gate as it opens the Amp: rising over a rounded edge as the note starts, held while the key is, and
/// falling over a rounded edge after its release.
fn rounded_gate(note: NoteTime) -> f64 {
    let edge = |seconds: f64| {
        let along = (seconds / ROUNDED_EDGE_SECONDS).clamp(0.0, 1.0);
        RAISED_MIDDLE - RAISED_SWING * (std::f64::consts::PI * along).cos()
    };
    let falling = note.released.map_or(1.0, |released| 1.0 - edge(note.age - released));
    edge(note.age) * falling
}

/// Whether the note's gate has shut the Amp for good: its rounded edge after the release has ended.
fn rounded_gate_closed(note: NoteTime) -> bool {
    note.released.is_some_and(|released| note.age - released >= ROUNDED_EDGE_SECONDS)
}

/// The part of a block a voice sounds: the song's sample its first sample is, where in the instrument's buffer it
/// starts, and how many samples it lasts.
#[derive(Clone, Copy)]
struct BlockSpan {
    first: i64,
    offset: usize,
    count: usize,
}

fn add_chunk(to: &mut [f32], from: &[f32], chunk: BlockSpan) {
    let span = chunk.offset..chunk.offset + chunk.count;
    for (out, sample) in to[span.clone()].iter_mut().zip(&from[span]) {
        *out += sample;
    }
}

/// What a sample asks of a voice's envelopes: the note's time, whether anything reads Env 2, and how much of an edit's
/// move their settings have still to go.
#[derive(Clone, Copy)]
struct EnvelopeQuery {
    note: NoteTime,
    wants_env2: bool,
    edit_left: f64,
}

/// A sample on its way into the filter: the wave, what the Mod Matrix moves, Env 2's level, the sample's place in the
/// instrument's buffer, whether the voice is the instrument's newest, which a shared filter follows, and how much of
/// an edit's move the filter's settings have still to go, and of the move from the note this one was struck over.
#[derive(Clone, Copy)]
struct PreFilterSample<'m> {
    wave: f64,
    moved: &'m DestinationSums,
    env2: f64,
    at: usize,
    is_newest: bool,
    edit_left: f64,
    struck_left: f64,
}

/// Env 2's level at a sample, and how much of an edit's move the filter's Env amount has still to go.
#[derive(Clone, Copy)]
struct Env2Sweep {
    env2: f64,
    edit_left: f64,
}

/// The envelopes' levels a sample: Env 1 always, Env 2 where something reads it, and Env 3 where the matrix reads it.
/// Inlined into the voice's per-sample loop.
#[inline]
fn envelope_levels(
    modular: &PartsVoice,
    voice: &mut Voice,
    read: EnvelopeQuery,
    levels: &mut [f64; ENVELOPE_COUNT],
) {
    let EnvelopeQuery { note, wants_env2, edit_left } = read;
    let mut level_of =
        |place: usize| modular.envelopes[place].level(&mut voice.envelopes[place], note, edit_left);
    levels[ENV1_PLACE] = level_of(ENV1_PLACE);
    if wants_env2 {
        levels[ENV2_PLACE] = level_of(ENV2_PLACE);
    }
    if modular.reads_env3 {
        levels[ENV3_PLACE] = level_of(ENV3_PLACE);
    }
}

/// A sample through the filter: its cutoff, in octaves, moved by the matrix, Env 2 through the filter's amount, and key
/// tracking; filtered by the voice's own filter, or, for a filter the voices share, its cutoff
/// and resonance kept by the newest voice for the shared filter to read. Inlined into the voice's per-sample loop.
#[inline]
fn filter_stage(
    modular: &mut PartsVoice,
    voice: &mut Voice,
    unfiltered: PreFilterSample<'_>,
) -> f64 {
    let PreFilterSample { wave, moved, env2, at, is_newest, edit_left, struck_left } = unfiltered;
    let Some(filter) = &modular.filter else {
        return wave;
    };
    let octaves = moved.cutoff + cutoff_octaves(modular, voice, Env2Sweep { env2, edit_left });
    if modular.own_filter {
        let octaves = voice.octaves.moved(octaves, struck_left);
        let moves = FilterModulation { octaves, resonance: moved.resonance, edit_left };
        return filter.process(&mut voice.filter, wave, moves);
    }
    if is_newest {
        modular.move_shared(at, SharedFilterMove { octaves, resonance: moved.resonance });
    }
    wave
}

/// How far Env 2 and the note's key move a filter's cutoff, in octaves.
#[inline]
fn cutoff_octaves(modular: &PartsVoice, voice: &Voice, sweep: Env2Sweep) -> f64 {
    let Some(filter) = &modular.filter else {
        return 0.0;
    };
    let mut octaves = 0.0;
    if modular.env2_to_filter {
        octaves += filter.swept_octaves(sweep.env2, sweep.edit_left);
    }
    if filter.tracks_key() {
        let key_track = filter.key_track(sweep.edit_left);
        octaves += key_track * (voice.gliding_pitch - MIDDLE_C) / SEMITONES_AN_OCTAVE;
    }
    octaves
}

/// A sample of a stereo instrument's right channel, and what the left one worked out that it shares.
struct RightSample<'m> {
    wave: f64,
    moved: &'m DestinationSums,
    opening: AmpLevel,
}

/// The right channel through a filter and an amp like the left's, with memories of their own.
fn right_stage(modular: &PartsVoice, voice: &mut Voice, side: &RightSample<'_>) -> f64 {
    let mut wave = side.wave;
    if let (Some(filter), true) = (&modular.filter, modular.own_filter) {
        let edit_left = side.opening.edit_left;
        let octaves = voice.octaves.last();
        let moves = FilterModulation { octaves, resonance: side.moved.resonance, edit_left };
        wave = filter.process(&mut voice.right_filter, wave, moves);
    }
    modular.voice_amp(&mut voice.right_amp, wave, side.opening)
}

/// Tell a sound's modulators that keep a memory of the notes when a note began and was released, in seconds.
fn tell_release(sound: &mut CompiledSound, began: f64, ended: f64) {
    for memory in sound.modular_mut().memory.iter_mut() {
        memory.note_released(began, ended);
    }
}
