// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check for repeated matches, read with `repeated_matches_home.rs`, which defines its enums: each
//! match the check must report carries the mark `flagged`.

fn has_mixer(engine: SoundEngine) -> bool {
    matches!(engine, SoundEngine::Synth | SoundEngine::Sampler) // flagged
}

/// The same grouping as a match, its cases in another order.
fn mixer_count(engine: SoundEngine) -> i64 {
    match engine { // flagged
        SoundEngine::Sampler | SoundEngine::Synth => 1,
        _ => 0,
    }
}

impl Track {
    fn has_effects(&self) -> bool {
        self.is_on && matches!(self.engine, SoundEngine::Synth | SoundEngine::Sampler) // flagged
    }
}

/// Two cases told apart from the rest, in three places.
fn sounds(event: &Event) -> Vec<Note> {
    match event { // flagged
        Event::Note(note) => vec![note.clone()],
        Event::Chord(notes) => notes.clone(),
        _ => Vec::new(),
    }
}

fn sound_count(event: &Event) -> usize {
    match event { // flagged
        Event::Chord(notes) => notes.len(),
        Event::Note(_) => 1,
        _ => 0,
    }
}

fn first_sound(event: &Event) -> Option<Note> {
    match event { // flagged
        Event::Note(note) => Some(note.clone()),
        Event::Chord(notes) => notes.first().cloned(),
        other => other.tied(),
    }
}

/// The same question with the last case named, inside an `Option` and in an `if let`.
fn effect_count(engine: SoundEngine) -> i64 {
    match engine { // flagged
        SoundEngine::Synth | SoundEngine::Sampler => 4,
        SoundEngine::Midi => 0,
    }
}

fn has_mixer_named(engine: Option<SoundEngine>) -> bool {
    matches!(engine, Some(SoundEngine::Sampler | SoundEngine::Synth)) // flagged
}

fn mixer_of(engine: Option<SoundEngine>) -> Option<Mixer> {
    match engine { // flagged
        None => None,
        Some(SoundEngine::Synth) | Some(SoundEngine::Sampler) => Some(Mixer::own()),
        Some(_) => None,
    }
}

fn open_mixer(engine: Result<SoundEngine, NameError>) {
    if let Ok(SoundEngine::Synth | SoundEngine::Sampler) = engine { // flagged
        open(engine);
    }
}

/// Cases told apart by what stands inside them, and by a guard: other questions, one place each.
fn is_first_sound(event: &Event) -> bool {
    matches!(event, Event::Rest | Event::Note(Note { step: 0, .. }))
}

fn is_loud_sound(event: &Event) -> bool {
    matches!(event, Event::Rest | Event::Note(LOUDEST))
}

fn is_waited_for(event: &Event, waits: bool) -> bool {
    matches!(event, Event::Rest | Event::Note(_) if waits)
}

fn is_silence(event: &Event) -> bool {
    match event {
        Event::Rest | Event::Note(Note { velocity: 0, .. }) => true,
        _ => false,
    }
}

/// One case named twice by what stands inside it, in three places.
fn chord_size(event: &Event) -> usize {
    match event {
        Event::Chord(Voicing::Triad) => 3,
        Event::Chord(Voicing::Seventh) => 4,
        _ => 0,
    }
}

fn chord_name(event: &Event) -> &str {
    match event {
        Event::Chord(Voicing::Triad) => MSG_TRIAD,
        Event::Chord(Voicing::Seventh) => MSG_SEVENTH,
        _ => MSG_NONE,
    }
}

fn chord_mark(event: &Event) -> char {
    match event {
        Event::Chord(Voicing::Triad) => TRIAD_MARK,
        Event::Chord(Voicing::Seventh) => SEVENTH_MARK,
        _ => NO_MARK,
    }
}

/// Every case an arm of its own, the last by `_`, in three places.
fn first_port(engine: SoundEngine) -> i64 {
    match engine {
        SoundEngine::Synth => 1,
        SoundEngine::Sampler => 2,
        _ => 3,
    }
}

fn last_port(engine: SoundEngine) -> i64 {
    match engine {
        SoundEngine::Synth => 4,
        SoundEngine::Sampler => 5,
        _ => 6,
    }
}

fn named_port(engine: Option<SoundEngine>) -> i64 {
    match engine {
        Some(SoundEngine::Synth) => 7,
        Some(SoundEngine::Sampler) => 8,
        Some(SoundEngine::Midi) => 9,
        None => 0,
    }
}

/// Each case an arm of its own, in three places: what an enum is for.
fn port(engine: SoundEngine) -> Port {
    match engine {
        SoundEngine::Synth => Port::own(),
        SoundEngine::Sampler => Port::sampler(),
        SoundEngine::Midi => Port::midi(),
    }
}

fn open(engine: SoundEngine) {
    match engine {
        SoundEngine::Synth => open_synth(),
        SoundEngine::Sampler => open_sampler(),
        SoundEngine::Midi => open_midi(),
    }
}

fn close(engine: SoundEngine) {
    match engine {
        SoundEngine::Synth => close_synth(),
        SoundEngine::Sampler => close_sampler(),
        SoundEngine::Midi => close_midi(),
    }
}

/// One case named, in three places.
fn is_midi(engine: SoundEngine) -> bool {
    matches!(engine, SoundEngine::Midi)
}

fn midi_port(engine: SoundEngine) -> Option<Port> {
    match engine {
        SoundEngine::Midi => Some(Port::midi()),
        _ => None,
    }
}

fn is_silent(engine: SoundEngine) -> bool {
    !matches!(engine, SoundEngine::Midi)
}

/// A grouping in two places only.
fn is_heard(engine: SoundEngine) -> bool {
    matches!(engine, SoundEngine::Synth | SoundEngine::Midi)
}

fn is_routed(engine: SoundEngine) -> bool {
    matches!(engine, SoundEngine::Synth | SoundEngine::Midi)
}

/// A grouping of an enum the program does not define, in three places.
fn is_ordered(order: Ordering) -> bool {
    matches!(order, Ordering::Less | Ordering::Equal)
}

fn is_before(order: Ordering) -> bool {
    matches!(order, Ordering::Less | Ordering::Equal)
}

fn is_after(order: Ordering) -> bool {
    !matches!(order, Ordering::Less | Ordering::Equal)
}

/// The enum's own impl block, in another file than its own, is its home.
impl SoundEngine {
    fn is_mixed(self) -> bool {
        matches!(self, Self::Synth | Self::Sampler)
    }
}
