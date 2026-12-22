// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The file that defines the enums of `repeated_matches_sample.rs`, and so their home, where no match is reported.

enum SoundEngine {
    Synth,
    Sampler,
    Midi,
}

enum Event {
    Note(Note),
    Chord(Vec<Note>),
    Rest,
    Tie,
}

fn is_played_here(engine: SoundEngine) -> bool {
    matches!(engine, SoundEngine::Synth | SoundEngine::Sampler)
}

fn is_heard(event: &Event) -> bool {
    match event {
        Event::Note(_) => true,
        Event::Chord(_) => true,
        _ => false,
    }
}
