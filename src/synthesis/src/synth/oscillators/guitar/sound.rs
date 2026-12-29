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

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject as _;
    use llamatron_math::constants::units::PAIR;

    use super::*;
    use crate::constants::spec::OSCILLATORS;
    use crate::dsp::testing::loudness::WeightedSound;
    use crate::dsp::testing::{HALF_SECOND, RATE};
    use crate::dsp::{DECIBELS_A_POWER_DECADE, FIRST_TEMPO};
    use crate::synth::note_details::{NoteMarks, Techniques};
    use crate::synth::oscillators::guitar::constants::{NAME, TONE};
    use crate::synth::oscillators::guitar::{text, GuitarTechnique, TechniqueSlots};
    use crate::synth::oscillators::{frequency_of, placed_together, presets, type_move};

    /// How hard the old note is played, from 0 to 1.
    const TOUCH: f64 = 0.6;
    /// A setting at its highest, as a percentage.
    const FULL: i64 = 100;
    /// A tenth of a second, in samples.
    const TENTH_OF_A_SECOND: usize = HALF_SECOND / 5;

    /// One hand that lands on a sounding string: the preset it plays, whether the note it lands for is popped, the
    /// note's pitch, and how much it damps the string by the time it lets go, at the least, in decibels.
    #[derive(Clone, Copy, Debug)]
    struct RestingHand {
        preset: &'static str,
        technique: Option<GuitarTechnique>,
        pitch: f64,
        least_damped: f64,
    }

    /// The hand that lands for a preset's plain note.
    const fn plain(preset: &'static str, pitch: f64, least_damped: f64) -> RestingHand {
        RestingHand { preset, technique: None, pitch, least_damped }
    }

    /// The hand that lands for a bass's popped note.
    const fn popped(pitch: f64, least_damped: f64) -> RestingHand {
        let preset = text::MSG_ROUND_WOUND_FINGERSTYLE_PRESET;
        RestingHand { preset, technique: Some(GuitarTechnique::Pop), pitch, least_damped }
    }

    /// Every hand that rests on a string before it plucks it, low and high.
    const RESTING_HANDS: [RestingHand; 14] = [
        plain(text::MSG_NECK_SINGLE_COIL_PRESET, 45.0, 3.0),
        plain(text::MSG_NECK_SINGLE_COIL_PRESET, 57.0, 4.0),
        plain(text::MSG_NECK_SINGLE_COIL_PRESET, 72.0, 9.0),
        plain(text::MSG_NECK_FINGERSTYLE_PRESET, 45.0, 9.0),
        plain(text::MSG_NECK_FINGERSTYLE_PRESET, 57.0, 16.0),
        plain(text::MSG_NECK_FINGERSTYLE_PRESET, 72.0, 36.0),
        plain(text::MSG_PLECTRUM_PRESET, 28.0, 1.0),
        plain(text::MSG_PLECTRUM_PRESET, 40.0, 2.0),
        plain(text::MSG_ROUND_WOUND_FINGERSTYLE_PRESET, 28.0, 3.0),
        plain(text::MSG_ROUND_WOUND_FINGERSTYLE_PRESET, 40.0, 5.0),
        plain(text::MSG_MUTED_THUMB_PRESET, 28.0, 3.0),
        plain(text::MSG_MUTED_THUMB_PRESET, 40.0, 6.0),
        popped(28.0, 3.0),
        popped(40.0, 6.0),
    ];

    impl RestingHand {
        /// The settings of its preset's oscillators.
        fn oscillators(self) -> Data {
            let preset = presets(NAME).iter().find(|preset| preset.name() == self.preset);
            preset.expect("the preset").to_data().get(OSCILLATORS).expect("its oscillators").clone()
        }

        /// The style of the note it lands for, placed by the Guitar's own placing.
        fn style(self, guitar: &GuitarOscillators, spec: &Data) -> NoteStyle {
            let slots = TechniqueSlots::new(guitar.table().techniques);
            let techniques = self.technique.map_or(Techniques::default(), |own| slots.marking(own));
            let style = NoteStyle { techniques, ..NoteStyle::NONE };
            let marks = NoteMarks { style, ..NoteMarks::default() };
            placed_together(spec, &[(self.pitch, marks)])[0].style
        }

        /// How much less its string moves after the hand has rested on it than with no hand, in decibels, the note
        /// before played for half a second.
        fn damped(self) -> f64 {
            let spec = self.oscillators();
            let guitar = GuitarOscillators::from_data(&spec);
            let sound = GuitarSound::compiled(&guitar, RATE);
            let style = self.style(&guitar, &spec);
            let play = |state: &mut OscillatorState, samples: usize| {
                for _ in 0..samples {
                    sound.sample(state, SampledNote::unmoved(self.pitch));
                }
            };
            let old_note = PlacedNote {
                place: style.place.expect("the note has a string"),
                velocity: TOUCH,
                pitch: self.pitch,
                tempo: FIRST_TEMPO,
                ..PlacedNote::default()
            };
            let mut free = OscillatorState { placed: Some(old_note), ..OscillatorState::default() };
            sound.strike(&mut free);
            play(&mut free, HALF_SECOND);
            let mut rested = free;
            let rests = (sound.lands_before(&style) * RATE).round() as u32;
            let coming = ComingNote { style, velocity: TOUCH, ..ComingNote::default() };
            sound.land(&mut rested, &coming, rests);
            play(&mut free, rests as usize);
            play(&mut rested, rests as usize);
            let energy = |state: &OscillatorState| state.guitar.string.energy();
            DECIBELS_A_POWER_DECADE * (energy(&free) / energy(&rested)).log10()
        }
    }

    #[test]
    fn a_slide_on_frets_stops_its_string_at_each_fret_it_passes() {
        const B_STRING: usize = 4;
        let (first_fret, second_fret) = (5, 10);
        let [from, to] = [first_fret, second_fret].map(|fret| LanePlace::new(B_STRING, fret));
        let (first_pitch, second_pitch) = (64.0, 69.0);
        let first = PlacedNote {
            place: from,
            velocity: TOUCH,
            pitch: first_pitch,
            tempo: FIRST_TEMPO,
            ..PlacedNote::default()
        };
        let second = PlacedNote { place: to, pitch: second_pitch, slid: true, ..first };
        let sound = guitar_with_tone(FULL);
        let mut state = OscillatorState { placed: Some(first), ..OscillatorState::default() };
        sound.strike(&mut state);
        for _ in 0..HALF_SECOND {
            sound.sample(&mut state, SampledNote::unmoved(first_pitch));
        }
        state.placed = Some(second);
        sound.strike(&mut state);
        let sixteenth = (sixteenth_seconds(FIRST_TEMPO) * RATE) as usize;
        let mut stops: Vec<i64> = (0..sixteenth)
            .map(|sample| {
                let note = SampledNote::unmoved(second_pitch).at(sample as f64 / RATE);
                sound.sample(&mut state, note);
                state.guitar.string.fret()
            })
            .collect();
        stops.dedup();
        assert_eq!(stops, (first_fret..=second_fret).collect::<Vec<i64>>());
    }

    /// A Guitar of the first preset with Tone at a percentage.
    fn guitar_with_tone(percent: i64) -> GuitarSound {
        let mut spec = plain(text::MSG_NECK_SINGLE_COIL_PRESET, 0.0, 0.0).oscillators();
        spec.set(TONE, Data::whole(percent));
        GuitarSound::compiled(&GuitarOscillators::from_data(&spec), RATE)
    }

    /// The string, the fret and the pitch of the note that is struck.
    const STRUCK_STRING: usize = 3;
    const STRUCK_FRET: i64 = 5;
    const STRUCK_PITCH: f64 = 60.0;

    /// A note of a Guitar that has just been struck.
    fn struck(sound: &GuitarSound) -> OscillatorState {
        let place = LanePlace::new(STRUCK_STRING, STRUCK_FRET);
        let pitch = STRUCK_PITCH;
        let note = PlacedNote { place, velocity: TOUCH, pitch, ..PlacedNote::default() };
        let mut state = OscillatorState { placed: Some(note), ..OscillatorState::default() };
        sound.strike(&mut state);
        state
    }

    #[test]
    fn a_note_that_sounds_glides_to_the_level_that_an_edit_of_tone_gives_it() {
        const STEPS: f64 = 960.0;
        const NEAR: f64 = 0.01;
        let low_tone = 20;
        let (bright, dark) = (guitar_with_tone(FULL), guitar_with_tone(low_tone));
        let mut state = struck(&bright);
        bright.sample(&mut state, SampledNote::unmoved(STRUCK_PITCH));
        dark.carry(&mut state);
        let [from, to] = [&bright, &dark].map(|sound| sound.level_at(STRUCK_STRING, STRUCK_FRET));
        let whole = (to - from).abs();
        let mut level = state.guitar.level.value();
        for _ in 0..TENTH_OF_A_SECOND {
            dark.sample(&mut state, SampledNote::unmoved(STRUCK_PITCH));
            let now = state.guitar.level.value();
            assert!((now - level).abs() <= whole / STEPS, "{} of {whole}", (now - level).abs());
            level = now;
        }
        assert!((level - to).abs() < whole * NEAR, "{level}, not {to}");
    }

    #[test]
    fn what_the_mod_matrix_moves_does_not_change_the_level_of_a_note_that_sounds() {
        let sound = guitar_with_tone(FULL);
        let mut state = struck(&sound);
        let mut note = SampledNote::unmoved(STRUCK_PITCH);
        for amount in [1.0, 0.0, -1.0] {
            note.moves.of_type = [amount; type_move::COUNT];
            for _ in 0..HALF_SECOND {
                sound.sample(&mut state, note);
            }
            let level = sound.level_at(STRUCK_STRING, STRUCK_FRET);
            assert_eq!(state.guitar.level.value(), level, "moved by {amount}");
        }
    }

    /// A note that moves, by its pitch, its string and its fret there, and the samples from its pluck to its move, 12 ms.
    const MOVED_PITCH: f64 = 64.0;
    const MOVED_TO: (usize, i64) = (3, 9);
    const PLUCKED_BEFORE: usize = 576;
    /// How many of a moved note's partials are read, from the lowest, and the most by which one may be louder or softer
    /// than that of a note plucked where it moves to, in decibels.
    const PARTIALS_READ: u32 = 10;
    const LOUDER_AT_MOST: f64 = 0.5;

    #[test]
    fn a_note_that_moves_to_a_string_sounds_as_one_plucked_there_from_its_start() {
        let (pitch, before) = (MOVED_PITCH, PLUCKED_BEFORE);
        for preset in [text::MSG_NECK_SINGLE_COIL_PRESET, text::MSG_BRIDGE_TAPPED_PRESET] {
            let spec = plain(preset, pitch, 0.0).oscillators();
            let sound = GuitarSound::compiled(&GuitarOscillators::from_data(&spec), RATE);
            let (string, fret) = MOVED_TO;
            let place = LanePlace::new(string, fret);
            let plucked = PlacedNote { place, velocity: TOUCH, pitch, ..PlacedNote::default() };
            let plucked = PlacedNote { tempo: FIRST_TEMPO, ..plucked };
            let plucked_before = Some(before as f64 / RATE);
            let moved = PlacedNote { moved: true, plucked_before, ..plucked };
            // Both read from a tenth of a second after the moment of the move.
            let partials = [(plucked, before), (moved, 0)].map(|(note, sounded)| {
                let mut state =
                    OscillatorState { placed: Some(note), ..OscillatorState::default() };
                sound.strike(&mut state);
                let mut sample = || sound.sample(&mut state, SampledNote::unmoved(pitch)).left;
                let playing: Vec<f64> = (0..sounded + 2 * TENTH_OF_A_SECOND)
                    .flat_map(|_| [sample(); PAIR])
                    .skip(2 * (sounded + TENTH_OF_A_SECOND))
                    .collect();
                let read = 0.0..TENTH_OF_A_SECOND as f64 / RATE;
                let power_of = |partial: u32| {
                    let first = frequency_of(pitch);
                    let hertz = first * f64::from(partial);
                    let band = hertz - first / 2.0..hertz + first / 2.0;
                    WeightedSound::from_flat_band(&playing, RATE, band).power(&read)
                };
                (1..=PARTIALS_READ).map(power_of).collect::<Vec<f64>>()
            });
            for (partial, (own, moved)) in partials[0].iter().zip(&partials[1]).enumerate() {
                let louder = DECIBELS_A_POWER_DECADE * (moved / own).log10();
                assert!(
                    louder.abs() <= LOUDER_AT_MOST,
                    "{preset}, partial {}: {louder} dB",
                    partial + 1
                );
            }
        }
    }

    #[test]
    fn a_hand_that_rests_on_a_sounding_string_damps_it_by_the_time_it_lets_go() {
        let damped = RESTING_HANDS.map(|hand| (hand, hand.damped()));
        let is_damped = |(hand, by): &(RestingHand, f64)| *by >= hand.least_damped;
        assert!(damped.iter().all(is_damped), "{damped:#?}");
    }
}
