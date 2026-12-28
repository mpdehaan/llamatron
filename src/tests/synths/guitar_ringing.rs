// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a string of the Guitar goes on after its note ends, as the keys of a MIDI keyboard and a clip's notes play it:
//! it rings by its own decay until a later note stops it, a chord's strings and a broken chord's ring together, and
//! Strings ring and the song's stop end it as they say.

use std::time::Duration;

use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_model::file::constants::file_format::{ChordSymbol, PatternRowWords};
use llamatron_model::objects::instrument::Instrument;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::keys::{KeyEngine, SoundingKey};
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE, VOLUME};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    NAME, NEXT_NOTE, PLAYED_AGAIN, STRINGS_RING, WRITTEN,
};

use crate::synths::guitar_lines::{
    decibels, line_note, played_line, LineNote, PlayedSamples, SIXTEENTH,
};
use crate::synths::guitar_plucks::{preset_without_pick_noise, PICKED};
use crate::synths::guitar_steps::{
    at_whole_note_a_second, exported, pattern_of_notes, set_of_notes, set_on_every_note,
    WrittenNote,
};
use crate::synths::held_keys::{guitar_set, lead_synth, playback_on, rendered_keys, CHANNELS};
use crate::synths::testing::{
    energy_of, instrument, sound, squared, text, whole, RATE, UNDER_THE_LIMITER,
};

/// The notes the keys play: E1, G1 and A1 on the low strings, E2 on the D string, A2, B2 and C3 on the G and B strings,
/// E3 on the open high E string, and A3 on it.
const LOW_E: u8 = 40;
const LOW_G: u8 = 43;
const LOW_A: u8 = 45;
const E: u8 = 52;
const A: u8 = 57;
const B: u8 = 59;
const C: u8 = 60;
const HIGH_E: u8 = 64;
const HIGH_A: u8 = 69;
/// A broken chord, a string a note.
const BROKEN_CHORD: [u8; 5] = [LOW_A, E, A, C, HIGH_E];
/// How hard a key is struck, and so softly that its string is silent beside the others, its note and its place the same.
const TOUCH: u8 = 100;
const SILENT_TOUCH: u8 = 1;
/// How long after a key its note starts and ends, in seconds: the time a pick rests on its string.
pub(crate) const PICK_RESTS: f64 = 0.008;
/// How long a stretch a string's first partial is read over, in seconds.
pub(crate) const READ_SECONDS: f64 = 0.02;
/// How near its own fall a string that rings is, how far under it a stopped one is, and how much a string may lose in
/// the first moments after it is stopped, in decibels.
const RINGS: f64 = 2.0;
const STOPPED: f64 = 30.0;
const EASES: f64 = 3.0;

/// A key: its note, and when it goes down and comes up, in seconds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimedKey {
    note: u8,
    down: f64,
    up: f64,
    touch: u8,
}

impl TimedKey {
    /// The key struck so softly that its string is silent beside the others.
    pub(crate) fn silent(self) -> TimedKey {
        TimedKey { touch: SILENT_TOUCH, ..self }
    }

    /// Whether it plays a note and has gone down by a time, in seconds.
    pub(crate) fn has_pressed(&self, note: i64, seconds: f64) -> bool {
        i64::from(self.note) == note && self.down <= seconds
    }

    /// The note of a step that starts as the key goes down and ends as it comes up.
    fn written(self) -> WrittenNote {
        let TimedKey { note, down, up, touch } = self;
        WrittenNote { note, start: down, end: up, velocity: touch }
    }
}

/// A key struck at the plain touch.
pub(crate) const fn key(note: u8, down: f64, up: f64) -> TimedKey {
    TimedKey { note, down, up, touch: TOUCH }
}

/// Keys that repeat a note, so many times a second, each down for a share of its time.
fn repeated(note: u8, a_second: f64, share: f64, times: usize) -> Vec<TimedKey> {
    let apart = 1.0 / a_second;
    let down = |number: usize| number as f64 * apart;
    (0..times).map(|number| key(note, down(number), down(number) + share * apart)).collect()
}

/// A chord's keys, down and up together.
pub(crate) fn chord(notes: &[u8], down: f64, up: f64) -> Vec<TimedKey> {
    let rolled = 0.004;
    let one = |(number, note): (usize, &u8)| key(*note, down + number as f64 * rolled, up);
    notes.iter().enumerate().map(one).collect()
}

/// The first Electric sound, its strings ringing as one of the words of Strings ring says.
fn electric(ring: &str) -> Instrument {
    let guitar = sound(&[(TYPE, text(NAME)), (STRINGS_RING, text(ring))]);
    instrument(sound(&[(OSCILLATORS, guitar), (VOLUME, whole(UNDER_THE_LIMITER))]))
}

/// What plays some notes: the keys of a MIDI keyboard, or the steps of a set, exported, each note written to start and
/// end when its key's does.
#[derive(Clone, Copy, Debug)]
pub(crate) enum PlayedFrom {
    Keys,
    Steps,
}

impl PlayedFrom {
    pub(crate) const ALL: [PlayedFrom; 2] = [PlayedFrom::Keys, PlayedFrom::Steps];

    /// What some keys, or the steps written as they play, play on a Guitar, for some seconds.
    pub(crate) fn playing(
        self,
        guitar: &Instrument,
        keys: &[TimedKey],
        seconds: f64,
    ) -> PlayedSamples {
        match self {
            PlayedFrom::Keys => {
                PlayedSamples { samples: pressed_on(guitar, keys, seconds), rate: RATE }
            }
            PlayedFrom::Steps => {
                let notes: Vec<WrittenNote> = keys.iter().map(|key| key.written()).collect();
                let export = exported(&set_of_notes(guitar, &notes, seconds));
                // A key's note starts the pick's rest after it, and a step's on its time.
                let rest = (PICK_RESTS * export.rate).round() as usize;
                let samples = [vec![0.0; rest], export.samples].concat();
                PlayedSamples { samples, ..export }
            }
        }
    }

    /// The string of the first of some keys on the first Electric sound, its strings ringing until the next note.
    fn first_string(self, keys: &[TimedKey], seconds: f64) -> OneString {
        let guitars = [NEXT_NOTE, PLAYED_AGAIN].map(electric);
        self.first_string_on(guitars.each_ref(), keys, seconds)
    }

    /// The string of the first of some keys on a Guitar, and on the same one whose strings ring until they are played
    /// again.
    pub(crate) fn first_string_on(
        self,
        guitars: [&Instrument; PAIR],
        keys: &[TimedKey],
        seconds: f64,
    ) -> OneString {
        let playing = |guitar: &Instrument, keys: &[TimedKey]| self.playing(guitar, keys, seconds);
        OneString::from_playings(playing, guitars, keys, 0)
    }
}

/// Playback after some keys were pressed and let go on a Guitar.
pub(crate) fn playback_of(guitar: &Instrument, keys: &[TimedKey]) -> Playback {
    let document = guitar_set(guitar.clone());
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    let mut moves: Vec<(f64, u8, Option<u8>)> = keys
        .iter()
        .flat_map(|key| [(key.down, key.note, Some(key.touch)), (key.up, key.note, None)])
        .collect();
    moves.sort_by(|one, other| one.0.total_cmp(&other.0).then(one.2.cmp(&other.2)));
    for (at, note, struck) in moves {
        clock.advance(Duration::from_secs_f64((at - clock.seconds()).max(0.0)));
        match struck {
            Some(velocity) => {
                let struck = SoundingKey { note, velocity };
                playback.press_key(&document, &lead_synth(&document), struck).expect("it sounds");
            }
            None => playback.release_key(note),
        }
    }
    playback
}

/// What some keys play on a Guitar, for some seconds.
pub(crate) fn pressed_on(guitar: &Instrument, keys: &[TimedKey], seconds: f64) -> Vec<f32> {
    let playback = playback_of(guitar, keys);
    let samples = rendered_keys(playback.key_transport(KeyEngine::Song), seconds);
    samples.iter().step_by(CHANNELS).copied().collect()
}

/// One key's string of what some keys play: how it moves, and how it would move by its own decay.
pub(crate) struct OneString {
    note: u8,
    played: PlayedSamples,
    ringing: PlayedSamples,
}

impl OneString {
    /// The string of the key at a place in a list of keys on the first Electric sound, its strings ringing as a word of
    /// Strings ring says.
    fn new(ring: &str, keys: &[TimedKey], place: usize, seconds: f64) -> OneString {
        let guitars = [ring, PLAYED_AGAIN].map(electric);
        OneString::from_guitars(guitars.each_ref(), keys, place, seconds)
    }

    /// The string of the key at a place in a list of keys on a Guitar, and on the same one whose strings ring until they
    /// are played again.
    pub(crate) fn from_guitars(
        guitars: [&Instrument; PAIR],
        keys: &[TimedKey],
        place: usize,
        seconds: f64,
    ) -> OneString {
        let playing = |guitar: &Instrument, keys: &[TimedKey]| {
            PlayedFrom::Keys.playing(guitar, keys, seconds)
        };
        OneString::from_playings(playing, guitars, keys, place)
    }

    /// The string of the key at a place in a list of keys, by what the list plays on each of two Guitars, the second's
    /// strings ringing until they are played again, less what it plays with that key struck silently.
    fn from_playings(
        playing: impl Fn(&Instrument, &[TimedKey]) -> PlayedSamples,
        [guitar, ringing]: [&Instrument; PAIR],
        keys: &[TimedKey],
        place: usize,
    ) -> OneString {
        let mut without = keys.to_vec();
        without[place] = keys[place].silent();
        let alone = |guitar: &Instrument| playing(guitar, keys).less(&playing(guitar, &without));
        OneString { note: keys[place].note, played: alone(guitar), ringing: alone(ringing) }
    }

    /// How far under its own fall its first partial is at a moment, in seconds from the start, in decibels.
    pub(crate) fn under_its_fall(&self, seconds: f64) -> f64 {
        self.partial_under_its_fall(1, seconds)
    }

    /// How far under its own fall one of its partials is at a moment, in seconds from the start, in decibels.
    pub(crate) fn partial_under_its_fall(&self, number: usize, seconds: f64) -> f64 {
        let hertz = number as f64 * frequency_of(f64::from(self.note));
        let half = READ_SECONDS / 2.0;
        let level =
            |playing: &PlayedSamples| playing.power((seconds - half, seconds + half), hertz);
        decibels(level(&self.ringing), level(&self.played))
    }

    /// How long after a moment its first partial is first so many decibels under its own fall, in seconds.
    pub(crate) fn seconds_until_under(&self, fallen: f64, from: f64) -> f64 {
        let (step, most) = (0.001, 800);
        let after = |step_number: usize| step_number as f64 * step;
        let first = (0..most).find(|number| self.under_its_fall(from + after(*number)) >= fallen);
        after(first.unwrap_or(most))
    }
}

/// Assert that a string is within some decibels of its own fall at a moment.
pub(crate) fn assert_rings(string: &OneString, seconds: f64, within: f64, what: &str) {
    let under = string.under_its_fall(seconds);
    assert!(under.abs() <= within, "{what}, key {}: {under} dB under", string.note);
}

/// Assert that a string is stopped at a moment.
fn assert_stopped(string: &OneString, seconds: f64, what: &str) {
    let under = string.under_its_fall(seconds);
    assert!(under >= STOPPED, "{what}, key {}: {under} dB under", string.note);
}

/// The mean power of the samples between two times, in decibels over a full-scale sample's.
fn level_between(playing: &PlayedSamples, from: f64, to: f64) -> f64 {
    let window = playing.between(from, to);
    decibels(energy_of(window) / window.len() as f64, 1.0)
}

#[test]
fn a_string_rings_on_by_its_own_decay_after_its_note_ends_while_another_is_down() {
    let (up, next_down, read_at, seconds) = (0.3, 0.2, 0.8, 1.0);
    let its_fall = 1.0;
    for from in PlayedFrom::ALL {
        let playing = |up: f64| {
            let keys = [key(E, 0.0, up), key(C, next_down, seconds)];
            from.playing(&electric(NEXT_NOTE), &keys, seconds)
        };
        let level = |playing: PlayedSamples| {
            playing.power((read_at, read_at + READ_SECONDS), frequency_of(f64::from(E)))
        };
        let under = decibels(level(playing(seconds)), level(playing(up)));
        assert!(under.abs() <= its_fall, "{from:?}: {under} dB under its fall");
    }
}

/// A repeated key: how many times a second, and how much the string may lose in the pick's rest, in decibels.
#[derive(Clone, Copy, Debug)]
struct Repeats {
    a_second: f64,
    most_lost: f64,
}

const REPEATS: [Repeats; 2] =
    [Repeats { a_second: 8.0, most_lost: 5.0 }, Repeats { a_second: 16.0, most_lost: 3.0 }];

#[test]
fn a_repeated_note_sounds_until_the_pick_that_plays_it_again() {
    let (times, share, its_fall) = (12, 0.55, 1.5);
    // Where in a note its level is read, as a share of the time to the next, and from when until when before the next
    // note starts, and how long the pick's rest is read, in seconds.
    let (into_note, before_next, in_rest) = (0.4, (0.032, 0.012), 0.003);
    for (from, Repeats { a_second, most_lost }) in from_keys_and_steps(&REPEATS) {
        let apart = 1.0 / a_second;
        let keys = repeated(A, a_second, share, times);
        let seconds = times as f64 * apart;
        let playing = from.playing(&electric(NEXT_NOTE), &keys, seconds);
        for number in 1..times {
            let start = number as f64 * apart + PICK_RESTS;
            let earlier = start - apart;
            let half = READ_SECONDS / 2.0;
            let into = earlier + into_note * apart;
            let hertz = frequency_of(f64::from(A));
            let (first, last) = before_next;
            let fallen = decibels(
                playing.power((into - half, into + half), hertz),
                playing.power((start - first, start - last), hertz),
            );
            assert!(
                fallen <= its_fall,
                "{from:?}, {a_second} a second, before {start}: {fallen} dB"
            );
            let not_again = from.playing(&electric(NEXT_NOTE), &keys[..number], seconds);
            let last = |playing: &PlayedSamples| level_between(playing, start - in_rest, start);
            let lost = last(&not_again) - last(&playing);
            assert!(
                lost <= most_lost,
                "{from:?}, {a_second} a second, in the rest before {start}: {lost} dB"
            );
        }
    }
}

/// Each row of a table played by the keys, and then by the steps of a set.
fn from_keys_and_steps<Row: Copy>(rows: &[Row]) -> Vec<(PlayedFrom, Row)> {
    PlayedFrom::ALL.iter().flat_map(|from| rows.iter().map(|row| (*from, *row))).collect()
}

#[test]
fn no_two_starts_of_a_repeated_note_are_the_same() {
    let (times, a_second, share) = (12, 8.0, 0.55);
    let (seconds, read) = (2.0, 0.015);
    for from in PlayedFrom::ALL {
        let keys = repeated(A, a_second, share, times);
        let playing = from.playing(&electric(NEXT_NOTE), &keys, seconds);
        let start = |number: usize| {
            let starts = number as f64 / a_second + PICK_RESTS;
            playing.between(starts, starts + read)
        };
        let least_apart = -40.0;
        for one in 0..times {
            for other in one + 1..times {
                let (first, second) = (start(one), start(other));
                let difference: f64 =
                    first.iter().zip(second).map(|(a, b)| squared(f64::from(a - b))).sum();
                let apart = decibels(difference, energy_of(first));
                assert!(apart >= least_apart, "{from:?}, notes {one} and {other}: {apart} dB");
            }
        }
    }
}

/// When the first of two keys comes up, when the second goes down and when that comes up, in seconds.
const FIRST_UP: f64 = 0.42;
const NEXT_DOWN: f64 = 0.5;
const NEXT_UP: f64 = 1.2;
/// How long after the note that stops a string starts it is read as stopped, in seconds.
const STOPPED_AFTER: f64 = 0.15;

#[test]
fn a_string_whose_note_has_ended_is_stopped_by_a_note_a_step_away() {
    let keys = [key(A, 0.0, FIRST_UP), key(B, NEXT_DOWN, NEXT_UP)];
    for from in PlayedFrom::ALL {
        let string = from.first_string(&keys, NEXT_UP);
        let starts = NEXT_DOWN + PICK_RESTS;
        let before = starts - READ_SECONDS / 2.0;
        assert_rings(&string, before, RINGS, &format!("{from:?}, before the next note"));
        let after = starts + READ_SECONDS / 2.0;
        assert_rings(&string, after, EASES, &format!("{from:?}, as the finger eases off"));
        let what = format!("{from:?}, after the next note");
        assert_stopped(&string, starts + STOPPED_AFTER, &what);
    }
}

/// A low note under a tune of two notes, and when it is read, in seconds.
const UNDER_A_TUNE: [TimedKey; 3] = [key(LOW_A, 0.0, 2.0), key(B, 0.3, 0.6), key(B, 0.9, 1.2)];
const UNDER_IT: [f64; 4] = [0.2, 0.7, 1.3, 1.8];

#[test]
fn a_string_whose_note_has_not_ended_rings_under_every_other_note() {
    let its_fall = 1.0;
    for from in PlayedFrom::ALL {
        let string = from.first_string(&UNDER_A_TUNE, UNDER_A_TUNE[0].up);
        for seconds in UNDER_IT {
            assert_rings(&string, seconds, its_fall, &format!("{from:?}, under the tune"));
        }
    }
}

#[test]
fn a_finger_that_is_late_stops_its_string() {
    let (next, late) = (0.3, 0.36);
    let keys = [key(A, 0.0, late), key(B, next, 1.0)];
    for from in PlayedFrom::ALL {
        let string = from.first_string(&keys, 1.0);
        let after = late + PICK_RESTS + STOPPED_AFTER;
        assert_stopped(&string, after, &format!("{from:?}, a late finger"));
    }
}

/// A note whose finger waits past the start of the next, and the note after that.
const WAITS_PAST_NEXT: [TimedKey; 3] = [key(A, 0.0, 0.6), key(B, 0.3, 0.94), key(B, 1.0, 1.4)];

#[test]
fn a_finger_that_waits_past_a_note_lets_its_string_ring_until_the_one_after() {
    let [_, _, last] = WAITS_PAST_NEXT;
    for from in PlayedFrom::ALL {
        let string = from.first_string(&WAITS_PAST_NEXT, last.up);
        let what = format!("{from:?}, until the next note starts");
        assert_rings(&string, last.down - READ_SECONDS, RINGS, &what);
        let after = last.down + PICK_RESTS + STOPPED_AFTER;
        assert_stopped(&string, after, &format!("{from:?}, after it"));
    }
}

/// When a chord is let go, when it is played again and when that is let go, in seconds.
const CHORD_UP: f64 = 0.4;
const CHORD_AGAIN: f64 = 0.5;
const CHORD_ENDS: f64 = 0.8;

/// The keys of a chord of four strings, let go, and played again.
fn chord_played_twice() -> Vec<TimedKey> {
    let notes = [LOW_A, E, A, C];
    [chord(&notes, 0.0, CHORD_UP), chord(&notes, CHORD_AGAIN, CHORD_ENDS)].concat()
}

#[test]
fn a_chords_strings_ring_until_the_chord_is_played_again() {
    let keys = chord_played_twice();
    for place in 0..keys.len() / 2 {
        let string = OneString::new(NEXT_NOTE, &keys, place, CHORD_ENDS);
        assert_rings(&string, CHORD_AGAIN - READ_SECONDS, RINGS, "just before the second chord");
    }
}

#[test]
fn a_written_chords_strings_ring_until_the_chord_is_played_again() {
    // C1 E1 G1 B1, no note of which is near a partial of another.
    let notes = [48, 52, 55, 59];
    let read = (0.42, 0.49);
    let playing = |ring: &str| {
        let again_up = 0.7;
        let roots = [key(notes[0], 0.0, CHORD_UP), key(notes[0], CHORD_AGAIN, again_up)];
        let mut pattern = pattern_of_notes(&roots.map(TimedKey::written), CHORD_ENDS);
        let major_seventh = Data::text(ChordSymbol::MAJOR7);
        set_on_every_note(&mut pattern, PatternRowWords::CHORD, &major_seventh);
        exported(&at_whole_note_a_second(&electric(ring), pattern))
    };
    let (stopped_by_notes, ringing) = (playing(NEXT_NOTE), playing(PLAYED_AGAIN));
    for note in notes {
        let level = |playing: &PlayedSamples| playing.power(read, frequency_of(f64::from(note)));
        let under = decibels(level(&ringing), level(&stopped_by_notes));
        assert!(under.abs() <= RINGS, "note {note}: {under} dB under");
    }
}

#[test]
fn a_chord_strummed_again_while_it_rings_starts_as_loud_as_at_first() {
    let keys = chord_played_twice();
    let guitar = preset_without_pick_noise(PICKED);
    let playing = |keys: &[TimedKey]| PlayedFrom::Keys.playing(&guitar, keys, CHORD_ENDS);
    let whole = playing(&keys);
    let strings = keys.len() / 2;
    let first_moments = 0.015;
    for place in 0..strings {
        let mut without_both = keys.clone();
        let again = place + strings;
        without_both[again] = keys[again].silent();
        let second = whole.less(&playing(&without_both));
        without_both[place] = keys[place].silent();
        let string = whole.less(&playing(&without_both));
        let level = |plucked: Option<f64>| {
            let from = plucked.expect("the string is plucked");
            level_between(&string, from, from + first_moments)
        };
        let louder = level(second.first_sound()) - level(string.first_sound());
        let nearly = 3.0;
        assert!(louder.abs() <= nearly, "key {}: {louder} dB louder", keys[place].note);
    }
}

/// A string stopped by a note: the keys, its place among them, when the note that stops it goes down, and when it is
/// 20 dB down after it, in seconds, at the soonest and at the latest.
struct StringStop {
    keys: [TimedKey; PAIR],
    soonest: f64,
    latest: f64,
}

/// A thin and a thick fretted string, and an open one.
const STRING_STOPS: [StringStop; 3] = [
    StringStop {
        keys: [key(HIGH_A, 0.0, FIRST_UP), key(B, NEXT_DOWN, NEXT_UP)],
        soonest: 0.025,
        latest: 0.045,
    },
    StringStop {
        keys: [key(LOW_G, 0.0, FIRST_UP), key(A, NEXT_DOWN, NEXT_UP)],
        soonest: 0.075,
        latest: 0.11,
    },
    StringStop {
        keys: [key(LOW_A, 0.0, FIRST_UP), key(B, NEXT_DOWN, NEXT_UP)],
        soonest: 0.0,
        latest: 0.15,
    },
];

/// How far under its own fall a string is as it is read to be stopped, in decibels.
const NEARLY_STOPPED: f64 = 20.0;

#[test]
fn a_thin_string_is_stopped_sooner_than_a_thick_one() {
    for StringStop { keys, soonest, latest } in STRING_STOPS {
        let string = OneString::new(NEXT_NOTE, &keys, 0, NEXT_UP);
        let after = string.seconds_until_under(NEARLY_STOPPED, keys[1].down + PICK_RESTS);
        assert!((soonest..=latest).contains(&after), "key {}: {after} s", string.note);
    }
}

#[test]
fn a_strings_highs_are_stopped_before_its_first_partial() {
    let (seconds, soon, later) = (1.0, 0.02, 0.08);
    let keys = [key(LOW_G, 0.0, FIRST_UP), key(A, NEXT_DOWN, seconds)];
    let string = OneString::new(NEXT_NOTE, &keys, 0, seconds);
    let starts = NEXT_DOWN + PICK_RESTS;
    let first = frequency_of(f64::from(LOW_G));
    let (from, to) = (starts + soon, starts + later);
    let (lowest, highest) = (1_500.0, 4_000.0);
    let partials = (1..).map(|number| f64::from(number) * first);
    let high: Vec<f64> =
        partials.skip_while(|hertz| *hertz < lowest).take_while(|hertz| *hertz < highest).collect();
    let power = |at: f64, hertz: &[f64]| -> f64 {
        let half = READ_SECONDS / 2.0;
        hertz.iter().map(|one| string.played.power((at - half, at + half), *one)).sum()
    };
    let fall = |hertz: &[f64]| decibels(power(from, hertz), power(to, hertz));
    let (highs, lows) = (fall(&high), fall(&[first]));
    let times_faster = 1.5;
    assert!(highs >= times_faster * lows, "the highs fall {highs} dB, the first partial {lows}");
}

/// How long after the next note goes down a string that rings on is read, in seconds.
const RINGS_AFTER: f64 = 0.5;

#[test]
fn strings_ring_until_played_again_or_as_long_as_written_where_it_says_so() {
    let keys = [key(A, 0.0, FIRST_UP), key(B, NEXT_DOWN, NEXT_UP)];
    let string = OneString::new(PLAYED_AGAIN, &keys, 0, NEXT_UP);
    assert_rings(&string, NEXT_DOWN + RINGS_AFTER, RINGS, "Until played again");
    let (seconds, soonest, latest) = (0.8, 0.04, 0.07);
    let string = OneString::new(WRITTEN, &[key(A, 0.0, FIRST_UP)], 0, seconds);
    let after = string.seconds_until_under(NEARLY_STOPPED, FIRST_UP + PICK_RESTS);
    assert!((soonest..=latest).contains(&after), "As long as written: {after} s");
}

/// An eighth at 100 quarter notes a minute and nine tenths of one, in seconds, a broken chord's step and how long its
/// keys are down.
const STEP: f64 = 2.0 * SIXTEENTH;
const STEP_DOWN: f64 = 0.9 * STEP;
/// A bar of eight such steps, in seconds.
const BAR: f64 = 8.0 * STEP;

/// The keys of a broken chord and then those of another note, a step each, the last down until the bar's end.
fn broken_chord_then(notes: &[u8], next: Option<u8>) -> Vec<TimedKey> {
    let one = |(number, note): (usize, &u8)| {
        let down = number as f64 * STEP;
        key(*note, down, down + STEP_DOWN)
    };
    let mut keys: Vec<TimedKey> = notes.iter().chain(&next).enumerate().map(one).collect();
    if let Some(last) = keys.last_mut() {
        last.up = BAR;
    }
    keys
}

#[test]
fn a_broken_chords_strings_ring_together() {
    let keys = broken_chord_then(&BROKEN_CHORD, None);
    for place in 0..keys.len() {
        let string = OneString::new(NEXT_NOTE, &keys, place, BAR);
        assert_rings(&string, BAR - READ_SECONDS, RINGS, "at the bar's end");
    }
}

#[test]
fn the_next_chord_stops_the_strings_it_clashes_with_and_leaves_the_others() {
    let keys = broken_chord_then(&BROKEN_CHORD, Some(LOW_G));
    let (read_after, heard_after) = (0.25, 0.1);
    let after = BROKEN_CHORD.len() as f64 * STEP + PICK_RESTS + read_after;
    for (place, note) in BROKEN_CHORD.into_iter().enumerate() {
        let string = OneString::new(NEXT_NOTE, &keys, place, after + heard_after);
        if [LOW_A, A].contains(&note) {
            assert_stopped(&string, after, "a step from the next chord's note");
        } else {
            assert_rings(&string, after, RINGS, "no step from it");
        }
    }
}

#[test]
fn an_open_string_rings_on_as_the_hand_moves_up_the_neck() {
    let next_up = 1.4;
    let keys = [key(LOW_E, 0.0, FIRST_UP), key(HIGH_A, NEXT_DOWN, next_up)];
    let string = OneString::new(NEXT_NOTE, &keys, 0, next_up);
    assert_rings(&string, NEXT_DOWN + RINGS_AFTER, RINGS, "an open string");
}

#[test]
fn a_fretted_string_is_stopped_as_the_hand_moves_out_of_its_reach() {
    let (second_fret, eighth_fret) = (A, 72);
    let keys = [key(second_fret, 0.0, FIRST_UP), key(eighth_fret, NEXT_DOWN, NEXT_UP)];
    let string = OneString::new(NEXT_NOTE, &keys, 0, NEXT_UP);
    assert_stopped(&string, NEXT_DOWN + PICK_RESTS + STOPPED_AFTER, "a fretted string");
}

/// A broken chord as a clip plays it: an eighth a note, each written to the next and the last to the bar's end.
fn written_broken_chord() -> Vec<LineNote> {
    let (an_eighth, a_bar) = (2, 16);
    let one = |(number, note): (usize, &u8)| {
        let start = an_eighth * number as i128;
        let is_last = number + 1 == BROKEN_CHORD.len();
        line_note(f64::from(*note), start, if is_last { a_bar } else { start + an_eighth })
    };
    BROKEN_CHORD.iter().enumerate().map(one).collect()
}

#[test]
fn a_clips_broken_chord_rings_as_one_whose_strings_nothing_stops() {
    let line = written_broken_chord();
    let read = 0.1;
    let playing = |ring: &str| PlayedSamples {
        samples: played_line(&electric(ring), &line, BAR),
        rate: RATE,
    };
    assert_eq!(playing(NEXT_NOTE).samples, playing(PLAYED_AGAIN).samples);
    let first_string = |ring: &str| {
        playing(ring).power((BAR - read, BAR), frequency_of(f64::from(BROKEN_CHORD[0])))
    };
    let under = decibels(first_string(NEXT_NOTE), first_string(WRITTEN));
    assert!(under >= STOPPED, "one as long as written is only {under} dB under");
}
