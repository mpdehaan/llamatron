// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The newest note told of the instrument whose output is shown, beside what is heard of it.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::dsp::testing::RATE;
use llamatron_synthesis::pictures::movement::NoteOnPictures;
use llamatron_synthesis::synth::note_details::NoteDetails;

use super::{MeteredOutput, OutputTap, TappedOutput};
use crate::constants::wire::event::{NOTE_OFF, NOTE_ON};
use crate::engine::{AudioEngine, EngineEvent};
use crate::instrument::patch::Patch;

/// A block the engine renders, a note so high that several of its cycles are in each, and how hard it is struck.
const BLOCK: usize = 256;
/// The last samples of a block, a few cycles of the note, whose loudest is its level as the block ends.
const LAST_SAMPLES: usize = 48;
const HIGH_NOTE: f64 = 96.0;
const VELOCITY: f64 = 100.0;
/// The times of the note's envelope as a set saves them, in milliseconds, and the level it stays at, in percent.
const ATTACK: i64 = 60;
const DECAY: i64 = 120;
const SUSTAIN: i64 = 40;
const RELEASE: i64 = 400;
/// The block that the note's key goes up in, and how many are rendered: past the end of its release.
const KEY_UP: usize = 80;
const BLOCKS: usize = 500;
/// How far the heard level may be from the told one, as a share of it, and the lowest level compared, under which a
/// block's own rise or fall is most of it.
const LEVELS_APART: f64 = 0.12;
const LEAST_COMPARED: f64 = 0.1;

/// What the engine renders in one block, and the notes told as it did.
type RenderedBlock = (Vec<f32>, Vec<Option<NoteOnPictures>>);

/// A sine through an ADSR that a route of the Mod Matrix reads too.
fn sine() -> Data {
    let oscillator = Data::map_of(vec![(spec::WAVEFORM, Data::text(spec::SINE))]);
    let envelope = Data::map_of(vec![
        (spec::TYPE, Data::text(spec::ADSR)),
        (spec::ATTACK, ATTACK.into()),
        (spec::DECAY, DECAY.into()),
        (spec::SUSTAIN, SUSTAIN.into()),
        (spec::RELEASE, RELEASE.into()),
    ]);
    let oscillators = Data::map_of(vec![
        (spec::TYPE, Data::text(spec::BASIC)),
        (spec::OSCILLATORS, Data::List(vec![oscillator])),
    ]);
    let route = Data::map_of(vec![
        (spec::SOURCE, Data::text(spec::ENV1)),
        (spec::VIA, Data::text(spec::NONE)),
        (spec::DESTINATION, Data::text(spec::PITCH)),
        (spec::AMOUNT, 1.into()),
    ]);
    Data::map_of(vec![
        (spec::OSCILLATORS, oscillators),
        (spec::ENVELOPES, Data::List(vec![envelope.clone(), envelope.clone(), envelope])),
        (spec::MATRIX, Data::List(vec![route])),
    ])
}

fn event(block: usize, kind: i64) -> EngineEvent {
    EngineEvent {
        sample: (block * BLOCK) as i64,
        order: 0,
        kind,
        instrument: 0,
        pitch: HIGH_NOTE,
        velocity: VELOCITY,
        hit: None,
        lands_before: 0,
        details: NoteDetails::default(),
    }
}

/// The blocks of one note of the sine, an instrument by its number told of as if its output were shown.
fn rendered(shown: usize) -> Vec<RenderedBlock> {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&sine(), RATE)));
    let (tap, TappedOutput { mut notes, .. }) = OutputTap::new(MeteredOutput::Instrument(shown));
    engine.set_tap(Some(Box::new(tap)));
    engine.schedule(event(0, NOTE_ON));
    engine.schedule(event(KEY_UP, NOTE_OFF));
    let render = |block: usize| {
        let (mut left, mut right) = (vec![0.0; BLOCK], vec![0.0; BLOCK]);
        engine.render((block * BLOCK) as i64, &mut left, &mut right);
        (left, std::iter::from_fn(|| notes.pop().ok()).collect())
    };
    (0..BLOCKS).map(render).collect()
}

/// The loudest sample at the end of a block over the level of Env 1 told with it, where that level is compared.
fn heard_over_told((samples, notes): &RenderedBlock) -> Option<f64> {
    let [Some(told), ..] = notes.last().copied().flatten()?.envelopes else { return None };
    let last = &samples[BLOCK - LAST_SAMPLES..];
    let heard = last.iter().fold(0.0_f32, |loudest, sample| loudest.max(sample.abs()));
    (told > LEAST_COMPARED).then(|| f64::from(heard) / told)
}

/// The level told of Env 1 rises, falls and dies away with the sound, block by block; the route that reads it moves as
/// far; and a note whose voice has ended is told once to sound no more.
#[test]
fn the_level_told_of_a_note_is_the_level_heard() {
    let blocks = rendered(0);
    let shares: Vec<f64> = blocks.iter().filter_map(heard_over_told).collect();
    assert!(shares.len() > KEY_UP, "{} blocks are compared", shares.len());
    let steady = shares[KEY_UP - 1];
    for (block, share) in shares.iter().enumerate() {
        let is_near = (share / steady - 1.0).abs() < LEVELS_APART;
        assert!(is_near, "block {block}: {share}, not {steady}");
    }

    let told: Vec<Option<NoteOnPictures>> =
        blocks.into_iter().flat_map(|(_, notes)| notes).collect();
    let ends = told.iter().filter(|note| note.is_none()).count();
    assert_eq!((ends, told.last()), (1, Some(&None)), "the end is told once, and last");
    for note in told.into_iter().flatten() {
        let [read, _, unread] = note.envelopes;
        assert_eq!(Some(note.routes[0]), read, "the route reads Env 1");
        assert_eq!(unread, None, "nothing reads Env 3");
    }
}

/// An instrument whose output is not shown tells nothing, and one whose output is shown sounds the same.
#[test]
fn only_the_instrument_shown_tells_its_note_and_its_sound_stays_the_same() {
    let (shown, other) = (rendered(0), rendered(1));
    assert!(other.iter().all(|(_, notes)| notes.is_empty()));
    let samples = |blocks: Vec<RenderedBlock>| -> Vec<Vec<f32>> {
        blocks.into_iter().map(|(samples, _)| samples).collect()
    };
    assert_eq!(samples(shown), samples(other));
}
