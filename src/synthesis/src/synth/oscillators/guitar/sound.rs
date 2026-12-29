// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of the Guitar: each note a voice on the string its place names, the string vibrating by modal synthesis
//! (`modal.rs`), its hands striking and stopping it (`touches.rs`), heard through its mode's pickups and circuit
//! (`electric.rs`, `bass.rs`). A note on a string another voice sounds takes that voice over, so that the string goes
//! on vibrating under the new note, as one string does. A note a glide runs into on the same string is reached by the
//! finger sliding there, unplucked: on frets fret by fret, on a fretless smoothly, where a long stopped note also gains
//! a vibrato. A harmonic sounds above its stopped string by its partial's semitones.

use std::cmp::Ordering;
use std::f64::consts::PI;

use llamatron_core::editing::described::HasSettings;

use super::electric::{CircuitState, PickupCircuit, PickupPlaces};
use super::fingering::is_string_stopped_by;
use super::level::{matching_levels, ByFret};
use super::modal::{ComingStroke, HandContact, ModalString};
use super::resting_hand::resting_ease;
use super::scrape::{PickScrape, ScrapeRun};
use super::settings::GuitarOscillators;
use super::strings::StringPhysics;
use super::touches::{
    drawn, harmonic_semitones, Bend, GuitarHands, HandDraw, PitchTechniques, BEND,
};
use super::{BEND_AMOUNT, BEND_TIME, STRINGS_RING};
use crate::dsp::smoother::Smoother;
use crate::dsp::{decibel_gain, CENTS_A_SEMITONE, MILLISECONDS_A_SECOND, SECONDS_A_MINUTE};
use crate::synth::note_details::{
    LanePlace, NoteStyle, CROSSING_SPREAD, CUT_FADE_SECONDS, FINGER_SPREAD,
};
use crate::synth::oscillators::{
    ComingNote, LaneEnd, OscillatorSample, OscillatorState, PlacedNote, SampledNote,
};

/// How many samples the string goes on between workings-out of its pitch and its contacts.
const SPAN: u32 = 64;
/// The level the pickups' sum of the partials' velocities, in meters a second, plays at.
const OUTPUT_SCALE: f64 = 0.25;
/// How long a note that sounds takes to glide to the level that an edit gives the sound, in seconds.
const LEVEL_GLIDE_SECONDS: f64 = 0.02;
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

/// How long the hand takes to stop a string, easing onto it, in seconds.
const LOOSEN_EASE: f64 = 0.03;

/// How long after a note's end the finger that stopped its string is still on it, in seconds: longer than the notes of a
/// fast line are apart, and shorter than the pause of a hand that has left the string.
const FINGER_LEAVES: f64 = 0.1;

/// How soon after a note another starts that is played with it, as one chord, and never stops its string, in seconds;
/// and how soon a tapped one does, which leaves the notes of a fast tapped line apart.
const CHORD_WITHIN: f64 = 0.08;
const TAPPED_CHORD_WITHIN: f64 = 0.05;
/// How much more or less than `LOOSEN_EASE` a finger takes to stop a string, as a share, at the most.
const LIFT_SPREAD: f64 = 0.3;
/// The draws from a note's random number, each by its place, beside the touch's own (`HandDraw`): how long a hand takes
/// to reach a string of a chord and its finger to follow, and, from this place on, one for the scrape on each string.
const DRAW_CROSSING: usize = 6;
const DRAW_FINGER: usize = 7;
const DRAW_SCRAPE: usize = 8;

/// The seconds a sixteenth lasts at a tempo in quarter notes a minute, a tempo below one taken as one.
fn sixteenth_seconds(tempo: f64) -> f64 {
    SECONDS_A_MINUTE / tempo.max(1.0) / SIXTEENTHS_A_QUARTER
}

/// A hand on its way to a string: the style of the note it is to play, the samples until it lands and the samples it
/// then rests, how much longer the note may wait than that, and the scrape it makes there with the number the scrape's
/// chance is drawn from.
#[derive(Clone, Copy, Debug)]
struct ComingHand {
    style: NoteStyle,
    lands_in: u32,
    rests: u32,
    late: u32,
    scrape: Option<PickScrape>,
    seed: f64,
}

/// One voice's string: the string it plays, as it vibrates, how far that is tuned from the Guitar's own tuning, in half
/// steps, the fret its note was started at, whose level it has, and that level, the pickups' circuit's state, the stroke
/// of a note that has moved from another string, as long as it comes in, the samples until the hand that strums its chord
/// reaches it and the seconds it had to wait for it, below 0 where it was plucked before it came here, how its stroke
/// differs from the last, a pick's scrape on it, whether its note is bent, the techniques that move its pitch as it
/// sounds, the semitones its note sounds above its stopped string as a harmonic, the fret its note's place names, the
/// semitones a slide into it starts from and the seconds it takes, whether it has been let go, how far the hand has eased
/// onto it to stop it and how far it eases, as shares, the samples since it was struck, the hand on its way to it for the
/// next note, and the samples until its pitch and contacts are worked out again.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GuitarVoice {
    string: ModalString,
    string_index: Option<usize>,
    retuned: i64,
    leveled_fret: i64,
    level: Smoother,
    circuit: CircuitState,
    moved_stroke: Option<ComingStroke>,
    plucks_in: u32,
    waited: f64,
    draw: HandDraw,
    scrape: Option<ScrapeRun>,
    is_bent: bool,
    pitch_techniques: PitchTechniques,
    above: f64,
    fret: i64,
    slid_from: f64,
    slide_seconds: f64,
    is_released: bool,
    eased: f64,
    eases_to: f64,
    since_strike: u32,
    coming: Option<ComingHand>,
    is_silent: bool,
    span_left: u32,
}

/// The Guitar as its settings build it: its hands, what ends a note on a string, how long the hand takes to come to rest
/// on the strings once no note is down, in seconds, none where it leaves them to ring, its mode's strings and their
/// pickups, its circuit, the level that makes each note ring as loud as the first preset of its mode makes it, by its
/// string and fret, what each string's notes are multiplied by besides, and the gain its mode plays them at.
pub struct GuitarSound {
    hands: GuitarHands,
    bend: Bend,
    lane_end: LaneEnd,
    comes_to_rest_in: Option<f64>,
    is_fretless: bool,
    strings: Vec<StringPhysics>,
    pickups: Vec<PickupPlaces>,
    circuit: PickupCircuit,
    levels: ByFret,
    string_shares: Vec<f64>,
    gain: f64,
    rate: f64,
}

impl GuitarSound {
    pub(crate) fn compiled(settings: &GuitarOscillators, rate: f64) -> GuitarSound {
        let table = settings.table();
        let strings = (table.strung)(settings);
        let count = strings.len();
        let pickups = (0..count).map(|string| (table.pickups)(settings, string, count)).collect();
        let hands = settings.hands();
        GuitarSound {
            hands,
            bend: Bend {
                semitones: settings.get(&BEND_AMOUNT) as f64 / CENTS_A_SEMITONE,
                seconds: settings.get(&BEND_TIME) as f64 / MILLISECONDS_A_SECOND,
            },
            lane_end: settings.get(&STRINGS_RING).lane_end(),
            comes_to_rest_in: settings.seconds_to_rest(),
            is_fretless: hands.fretless.is_some(),
            strings,
            pickups,
            circuit: (table.circuit)(settings, rate),
            levels: matching_levels(settings),
            string_shares: table.string_shares(hands.played_with, count),
            gain: OUTPUT_SCALE * decibel_gain(table.gain_decibels),
            rate,
        }
    }

    /// A string as it is tuned a number of half steps from the Guitar's own tuning.
    fn tuned_string(&self, string: usize, half_steps: i64) -> StringPhysics {
        self.strings[string].tuned_by(half_steps)
    }

    /// The string a place is on, counted from 0: its lane's, or the last where the Guitar has fewer; none where it has
    /// no strings.
    fn string_at(&self, place: LanePlace) -> Option<usize> {
        let last = self.strings.len().checked_sub(1)?;
        Some(place.lane().min(last))
    }

    /// How long before a note of a style the hand that plays it comes to its string, in seconds, none for a note no hand
    /// rests before.
    pub(crate) fn lands_before(&self, style: &NoteStyle) -> f64 {
        self.hands.rest_of(style).map_or(0.0, |rest| rest.seconds)
    }

    /// Whether the hand that lands for a note of a style is heard before the note.
    pub(crate) fn is_heard_landing(&self, style: &NoteStyle) -> bool {
        let scrape = |place: LanePlace| {
            let string = self.tuned_string(self.string_at(place)?, place.retuned());
            self.hands.scrape(style, 1.0, &string)
        };
        style.place.and_then(scrape).is_some()
    }

    /// What ends the sound of a string once its note has ended.
    pub(crate) fn lane_end(&self) -> LaneEnd {
        self.lane_end
    }

    /// Whether the string of an earlier note, once that has ended, is stopped by a note on another string that starts
    /// so many seconds after it, unless the two are of one chord: by every tapped one, which both hands are busy with;
    /// by any other as a hand in one place stops it.
    pub(crate) fn is_stopped_by(
        &self,
        earlier: &PlacedNote,
        later: &PlacedNote,
        apart: f64,
    ) -> bool {
        self.lane_end == LaneEnd::AtNextNote
            && if self.hands.is_tapped(later.techniques) {
                apart > TAPPED_CHORD_WITHIN
            } else {
                apart > CHORD_WITHIN && is_string_stopped_by(earlier, later)
            }
    }

    /// Send the hand that plucks a note, so many samples before the note, to the string a voice plays, where it is the
    /// note's, or to that string at rest where the voice plays none yet: it lands as long before the pluck as it rests on
    /// a string struck so lately, and scrapes there.
    pub(crate) fn land(&self, state: &mut OscillatorState, note: &ComingNote, samples: u32) {
        let voice = &mut state.guitar;
        let ComingNote { style, velocity, random } = *note;
        let Some(place) = style.place else { return };
        let Some(string) = self.string_at(place) else { return };
        if voice.string_index.is_none() {
            self.give_string(voice, string, place);
            voice.fret = place.position();
            voice.string.change_length(voice.fret);
            voice.since_strike = u32::MAX;
        }
        if voice.string_index != Some(string) {
            return;
        }
        let Some(rest) = self.hands.rest_of(&style) else { return };
        let as_samples = |seconds: f64| (seconds * self.rate).round() as u32;
        let since = f64::from(voice.since_strike.saturating_add(samples)) / self.rate;
        let rests = as_samples(rest.seconds_after(since)).min(samples);
        let waits = style.strum.seconds();
        let latest = style.strum.latest_seconds();
        let tuned = self.tuned_string(string, voice.retuned);
        voice.coming = Some(ComingHand {
            style,
            lands_in: samples + as_samples(waits) - rests,
            rests,
            late: as_samples(latest - waits),
            scrape: self.hands.scrape(&style, velocity, &tuned),
            seed: drawn(random, DRAW_SCRAPE + string),
        });
        self.bring_hand(voice);
    }

    /// Give a voice a string at rest, open, tuned as a note at a place on it needs.
    fn give_string(&self, voice: &mut GuitarVoice, string: usize, place: LanePlace) {
        voice.retuned = place.retuned();
        let tuned = self.tuned_string(string, voice.retuned);
        voice.string = ModalString::new(tuned, self.pickups[string], self.rate);
        voice.string_index = Some(string);
        voice.leveled_fret = place.position();
        voice.level = self.level_smoother(string, voice.leveled_fret);
        voice.circuit = CircuitState::default();
        voice.scrape = None;
    }

    /// Tune a voice's string as the note that starts on it needs, where it is tuned another way, vibrating as it is, with
    /// as many partials as a string of that pitch has.
    fn tune_string(&self, voice: &mut GuitarVoice, string: usize, half_steps: i64) {
        if voice.retuned != half_steps {
            voice.retuned = half_steps;
            let tuned = self.tuned_string(string, half_steps);
            voice.string.restring(tuned, self.pickups[string]);
            voice.string.change_length(voice.string.fret());
        }
    }

    /// The scrape on a voice's string ends, where there is one.
    fn end_scrape(voice: &mut GuitarVoice) {
        if voice.scrape.take().is_some() {
            voice.string.end_drive();
        }
    }

    /// Push a voice's string by the next sample of the scrape on it, where there is one.
    #[inline]
    fn sound_scrape(&self, voice: &mut GuitarVoice, of_type: &[f64]) {
        let Some(run) = voice.scrape.as_mut() else { return };
        match run.next(self.hands.pick_noise_moved_by(of_type), self.rate) {
            Some(force) => voice.string.drive(force),
            None => Self::end_scrape(voice),
        }
    }

    /// Bring the hand on its way to a voice's string a sample nearer, and land it where it has arrived, its scrape
    /// starting where no other goes on.
    #[inline]
    fn bring_hand(&self, voice: &mut GuitarVoice) {
        let Some(coming) = voice.coming.as_mut() else { return };
        if coming.lands_in > 0 {
            coming.lands_in -= 1;
            return;
        }
        let ComingHand { style, rests, late, scrape, seed, .. } = *coming;
        voice.coming = None;
        // The string counts a contact off a span at a time: a span more than the note is away, so that the hand rests
        // until the pluck takes it off.
        self.hands.land(&mut voice.string, &style, rests + late + SPAN);
        if let Some(scrape) = scrape.filter(|_| voice.scrape.is_none()) {
            voice.scrape = Some(ScrapeRun::new(scrape, rests, seed));
            voice.string.drive_at(self.hands.pick_position);
        }
    }

    /// Ease the hand onto a voice's string or off it by a span's part, as far as it eases, as slowly as its stroke's
    /// draw says.
    fn ease_hand(&self, voice: &mut GuitarVoice) {
        let seconds = LOOSEN_EASE * (1.0 + LIFT_SPREAD * voice.draw.lift);
        let step = f64::from(SPAN) / (seconds * self.rate);
        voice.eased = match voice.eased.total_cmp(&voice.eases_to) {
            Ordering::Less => (voice.eased + step).min(voice.eases_to),
            Ordering::Equal => return,
            Ordering::Greater => (voice.eased - step).max(voice.eases_to),
        };
        voice.string.ease(HandContact::stopping(voice.string.fret(), voice.eased));
    }

    /// How far the hand eases onto the string of a note that has ended at a moment of it: from when the instrument's
    /// last note that was down ended, as it comes to rest there; until then not at all, the finger staying down. The
    /// string dies away by its own losses with the hand's on it: nothing here turns its sound down.
    fn ease_after_end(&self, note: &SampledNote) -> f64 {
        let resting = self.comes_to_rest_in.zip(note.rested);
        resting.map_or(0.0, |(rests_in, rested)| resting_ease(note.seconds - rested, rests_in))
    }

    /// How far the hand eases onto a voice's string at a moment of its note: all the way once the note is let go, and
    /// as far as the hand has come to rest once it has ended.
    fn follow_end(&self, voice: &mut GuitarVoice, note: &SampledNote) {
        let is_past = |moment: Option<f64>| moment.is_some_and(|moment| note.seconds >= moment);
        if voice.is_released {
            return;
        }
        if is_past(note.released) {
            voice.is_released = true;
            voice.eases_to = 1.0;
            voice.string.lift_fingertip();
        } else if is_past(note.ended) {
            voice.eases_to = self.ease_after_end(note);
        }
    }

    /// The finger that stops a voice's string leaves it `FINGER_LEAVES` after its note has ended.
    fn follow_finger(voice: &mut GuitarVoice, note: &SampledNote) {
        let end = note.ended.into_iter().chain(note.released).reduce(f64::min);
        if end.is_some_and(|end| note.seconds - end >= FINGER_LEAVES) {
            voice.string.take_finger_away();
        }
    }

    /// Strike a voice's note on its string, the string set up first where the voice has none yet: at once, or, for a
    /// note of a strummed chord, once the hand has crossed the strings before it; one that was plucked on the string it
    /// comes from, at once, as far into its sound as it is.
    pub(crate) fn strike(&self, state: &mut OscillatorState) {
        let Some(note) = state.placed else {
            return;
        };
        let Some(index) = self.string_at(note.place) else {
            return;
        };
        let voice = &mut state.guitar;
        if voice.string_index != Some(index) {
            self.give_string(voice, index, note.place);
            voice.coming = None;
        }
        voice.waited =
            note.plucked_before.map_or_else(|| self.strum_wait(&note), |seconds| -seconds);
        voice.plucks_in = (voice.waited.max(0.0) * self.rate).round() as u32;
        voice.is_silent = false;
        if voice.plucks_in == 0 {
            self.play(voice, &note, index);
        }
    }

    /// How long after its chord starts a note's string is reached by the hand that strums it, in seconds, no two strums
    /// alike.
    fn strum_wait(&self, note: &PlacedNote) -> f64 {
        let crossing = CROSSING_SPREAD * drawn(note.random, DRAW_CROSSING);
        let finger = FINGER_SPREAD * drawn(note.random, DRAW_FINGER);
        note.strum.seconds_moved(crossing, finger)
    }

    /// Play a note on the string of a voice, as its hand reaches it: a note slid into on a sounding string reached by the
    /// finger sliding from the note before, unplucked; a harmonic's string stopped below its pitch by its partial's
    /// semitones.
    fn play(&self, voice: &mut GuitarVoice, note: &PlacedNote, index: usize) {
        Self::end_scrape(voice);
        voice.moved_stroke = None;
        voice.draw = HandDraw::of(note.random);
        let fret = voice.string.fret();
        let is_slide = note.slid && voice.string.is_sounding();
        voice.slid_from = if is_slide { voice.string.sounded_pitch() - note.pitch } else { 0.0 };
        voice.slide_seconds = sixteenth_seconds(note.tempo);
        voice.fret = note.place.position();
        self.tune_string(voice, index, note.place.retuned());
        let stopped_pitch = voice.string.pitch_at(voice.fret) as i64;
        let harmonic = (!is_slide).then(|| self.hands.harmonic(note, stopped_pitch)).flatten();
        voice.above = harmonic.map_or(0.0, |partial| harmonic_semitones(partial) as f64);
        if is_slide {
            voice.string.untouch(|_| true);
            if self.is_fretless {
                voice.string.lower_fingertip();
            }
            let slid_from = note.pitch + voice.slid_from;
            voice.string.move_pitch(slid_from - voice.string.pitch_at(fret));
        } else {
            let stopped = note.pitch - voice.above;
            voice.string.move_pitch(stopped - voice.string.pitch_at(voice.fret));
            if self.hands.moves_string(note, &voice.string) {
                voice.leveled_fret = note.place.position();
                voice.level = self.level_smoother(index, voice.leveled_fret);
                let rise = self.hands.rise(note, &voice.string);
                voice.string.set_note_level(rise * self.string_shares[index]);
            }
            self.strike_string(voice, note, harmonic);
        }
        voice.string.put_finger();
        voice.is_bent = note.techniques.has(BEND);
        voice.pitch_techniques = self.hands.pitch_techniques(note);
        voice.is_released = false;
        (voice.eased, voice.eases_to) = (0.0, 0.0);
        voice.since_strike = (note.plucked_before.unwrap_or(0.0) * self.rate).round() as u32;
        voice.coming = None;
        voice.span_left = 0;
    }

    /// Make the stroke that starts a note on a voice's string; where the note was plucked on the string it comes from,
    /// the stroke comes in as the note there falls, as far into its sound as it is by then, over what rings already.
    fn strike_string(&self, voice: &mut GuitarVoice, note: &PlacedNote, harmonic: Option<usize>) {
        let unstruck = note.plucked_before.map(|seconds| (voice.string, seconds));
        self.hands.strike(&mut voice.string, note, voice.draw);
        if let Some(partial) = harmonic {
            GuitarHands::touch_node(&mut voice.string, partial);
        }
        voice.moved_stroke = unstruck.map(|(mut ringing, seconds)| {
            self.hands.prepare(&mut ringing, note.place.position());
            let parts = (CUT_FADE_SECONDS * self.rate) as u32;
            voice.string.take_stroke(&ringing, seconds, parts)
        });
    }

    /// Add the next part of the stroke of a note that has moved to a voice's string, as long as it comes in.
    #[inline]
    fn add_moved_stroke(voice: &mut GuitarVoice) {
        let Some(stroke) = voice.moved_stroke.as_mut() else { return };
        voice.string.add_part(stroke);
        if stroke.has_come() {
            voice.moved_stroke = None;
        }
    }

    /// The level that makes a note at a fret of a string as loud as the first preset of its mode makes it, a fret past
    /// the last as the last.
    fn level_at(&self, index: usize, fret: i64) -> f64 {
        let levels = self.levels.get(index).map_or(&[][..], Vec::as_slice);
        let fret = usize::try_from(fret).unwrap_or_default();
        levels.get(fret).or(levels.last()).copied().unwrap_or(1.0)
    }

    /// The level of a note at a fret of a string, as it starts.
    fn level_smoother(&self, index: usize, fret: i64) -> Smoother {
        Smoother::at(self.level_at(index, fret), LEVEL_GLIDE_SECONDS, self.rate)
    }

    /// A voice's string given this Guitar's strings and pickups, as a live edit changes them, its level gliding to the
    /// one its note has on this Guitar.
    pub(crate) fn carry(&self, state: &mut OscillatorState) {
        let voice = &mut state.guitar;
        let Some(index) = voice.string_index else {
            return;
        };
        voice.level.set_target(self.level_at(index, voice.leveled_fret));
        match (self.strings.get(index), self.pickups.get(index)) {
            (Some(physics), Some(pickups)) => {
                voice.string.restring(physics.tuned_by(voice.retuned), *pickups);
            }
            _ => voice.string_index = None,
        }
    }

    /// The semitones a voice's slide has still to go a time after its note starts, gone by a raised cosine: on a
    /// fretless all of them, the fingertip gliding; on frets the whole frets the finger has still to pass, so that the
    /// note steps into its pitch fret by fret.
    fn slide_left(&self, voice: &GuitarVoice, seconds: f64) -> f64 {
        if voice.slid_from == 0.0 {
            return 0.0;
        }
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

    /// Move the pitch of a voice's string, and the fret it is stopped at, to where its note's slide, bend and vibratos
    /// have them now.
    fn follow_pitch(&self, voice: &mut GuitarVoice, note: &SampledNote) {
        let seconds = note.seconds - voice.waited;
        let slide = self.slide_left(voice, seconds);
        let fretless = self.fretless_vibrato(voice, seconds);
        let bend = self.bend.moved_by(&note.moves.of_type);
        let passed = voice.fret + slide as i64;
        if !self.is_fretless && voice.string.fret() != passed {
            voice.string.change_length(passed);
        }
        let fret = voice.string.fret();
        let bent = if voice.is_bent { bend.raised_at(seconds) } else { 0.0 };
        let vibrato = voice.pitch_techniques.moved_at(seconds);
        let moves = note.moves.pitch + bent + slide + fretless + vibrato;
        let pitch = note.pitch - voice.above + moves;
        voice.string.move_pitch(pitch - voice.string.pitch_at(fret));
    }

    /// Whether a voice's string is silent for good: at rest, and nothing about to sound it.
    fn is_at_rest(voice: &GuitarVoice) -> bool {
        let is_scraped = voice.coming.is_some_and(|coming| coming.scrape.is_some());
        let is_silent = !voice.string.is_sounding() && voice.moved_stroke.is_none();
        is_silent && voice.plucks_in == 0 && voice.scrape.is_none() && !is_scraped
    }

    /// Go on with a voice's note by a sample: its string played as the hand that strums its chord reaches it, and until
    /// then sounding what it sounded before; after that let go as the note ends.
    #[inline]
    fn follow_note(&self, state: &mut OscillatorState, note: &SampledNote, index: usize) {
        let voice = &mut state.guitar;
        if voice.plucks_in == 0 {
            return self.follow_end(voice, note);
        }
        voice.plucks_in -= 1;
        if let Some(placed) = state.placed.filter(|_| voice.plucks_in == 0) {
            self.play(voice, &placed, index);
        }
    }

    /// A voice's next sample: its string stopped once its note is let go, and turned by a sample, through the pickups'
    /// circuit.
    #[inline]
    pub(crate) fn sample(
        &self,
        state: &mut OscillatorState,
        note: SampledNote,
    ) -> OscillatorSample {
        let Some(index) = state.guitar.string_index else {
            return OscillatorSample::ending((0.0, true));
        };
        self.follow_note(state, &note, index);
        let voice = &mut state.guitar;
        self.bring_hand(voice);
        self.sound_scrape(voice, &note.moves.of_type);
        if voice.span_left == 0 {
            voice.span_left = SPAN;
            voice.since_strike = voice.since_strike.saturating_add(SPAN);
            voice.string.follow(SPAN);
            self.ease_hand(voice);
            if voice.plucks_in == 0 {
                self.follow_pitch(voice, &note);
                Self::follow_finger(voice, &note);
            }
            voice.is_silent = Self::is_at_rest(voice);
        }
        voice.span_left -= 1;
        let heard = voice.string.next() * voice.level.next_value() * self.gain;
        Self::add_moved_stroke(voice);
        let out = self.circuit.process(&mut voice.circuit, heard);
        OscillatorSample::ending((out, voice.is_silent))
    }
}
