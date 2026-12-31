// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an effect edited while it sounds goes on from: its Mix's glide, its Bypass's fade, and the place each of its
//! delays reads from.

use llamatron_backend::constants::wire::event::{TEMPO_COARSE, TEMPO_FINE};
use llamatron_backend::constants::wire::{TEMPO_TENTHS, VALUE_PART};
use llamatron_backend::engine::EngineEvent;
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_synthesis::constants::spec::{self, BYPASS, EFFECT};
use llamatron_synthesis::effects::texture_space::constants as texture_space;
use llamatron_synthesis::effects::{multitap, reverb1};
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::sounds::sent_spec;
use llamatron_tests_sound::synth_playing::{
    edit_turns, engine_of, instrument, sound, struck, text, whole, EditPlayings, CHUNK, EDITED_AT,
    PITCH, RATE,
};
use llamatron_tests_sound::tried_settings::FULL_MIX;

use crate::synths::effect_slots::sine_through;

/// A Mix an edit moves an effect to from its fullest: about four fifths of its sound's energy.
const NEARLY_FULL_MIX: i128 = 90;

/// Some events played up to a sample while one instrument plays, and each edit that makes it another taken by the engine at
/// its own sample, as playback sends them: the left side.
pub(super) fn played_through_edits(
    events: Vec<EngineEvent>,
    first: &PlayedInstrument,
    edits: &[(usize, &PlayedInstrument)],
    end: usize,
) -> Vec<f32> {
    let mut engine = engine_of(first);
    for event in events {
        engine.schedule(event);
    }
    let mut lefts = Vec::new();
    let stretches = edits.iter().map(|(sample, after)| (*sample, Some(*after)));
    for (stretch_end, after) in stretches.chain([(end, None)]) {
        while lefts.len() < stretch_end {
            let frames = CHUNK.min(stretch_end - lefts.len());
            let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
            engine.render(lefts.len() as i64, &mut left, &mut right);
            lefts.extend(left);
        }
        if let Some(after) = after {
            engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(after), RATE)));
        }
    }
    lefts
}

/// What sounds through an edit turns no more sharply on the left than the sound before the edit and the one after it,
/// where a cut from the one to the other would click.
fn assert_glides(name: &str, playings: &EditPlayings<'_>) {
    let turns = edit_turns(playings);
    let (across, alone) = (turns.across, turns.alone);
    assert!(turns.can_click(), "{name}: a cut clicks: {} against {alone}", turns.cut);
    assert!(!turns.clicks(), "{name}: {across} against {alone} alone");
}

/// A note held through some edits glides about the first of them.
fn assert_edits_glide(name: &str, before: &PlayedInstrument, edits: &[(usize, &PlayedInstrument)]) {
    let (first_edit, _) = edits[0];
    let (last_edit, after) = edits[edits.len() - 1];
    let left_of = |first: &PlayedInstrument, edits: &[(usize, &PlayedInstrument)]| {
        played_through_edits(vec![struck(PITCH)], first, edits, last_edit + EDITED_AT)
    };
    assert_glides(
        name,
        &EditPlayings {
            edited: &left_of(before, edits),
            unedited: &left_of(before, &[]),
            edited_alone: &left_of(after, &[]),
            edit: first_edit,
        },
    );
}

/// How long after one edit the next comes, in samples, while the first one's fade still runs.
const WITHIN_A_FADE: usize = CHUNK / 2;

/// A slot of echoes at a Mix, the first echo well before an edit.
fn echo_slot(mix: i128) -> Data {
    let quickest = "1/32";
    sound(&[
        (EFFECT, text(multitap::constants::NAME)),
        (multitap::constants::TAP1_DIVISION, text(quickest)),
        (spec::MIX, whole(mix)),
    ])
}

/// A slot with its effect bypassed.
fn bypassed(mut slot: Data) -> Data {
    slot.set_all(&sound(&[(BYPASS, Data::Bool(true))]));
    slot
}

/// An instrument that plays a low sine through a slot.
fn sine_through_slot(slot: Data) -> PlayedInstrument {
    instrument(sine_through(vec![slot]))
}

/// Echoes whose Mix is still gliding as another setting of the instrument is edited glide on.
#[test]
fn a_mix_still_gliding_as_another_setting_is_edited_glides_on() {
    let [dry, wet] = [0, FULL_MIX].map(|mix| sine_through_slot(echo_slot(mix)));
    let mut softer = sine_through(vec![echo_slot(FULL_MIX)]);
    let nearly_full_volume = 95;
    softer.set_all(&sound(&[(spec::VOLUME, whole(nearly_full_volume))]));
    let softer = instrument(softer);
    let edits = [(EDITED_AT, &wet), (EDITED_AT + WITHIN_A_FADE, &softer)];
    assert_edits_glide("Volume edited as the Mix glides", &dry, &edits);
}

/// Echoes edited while their Bypass fades them out go on fading from where they stood.
#[test]
fn an_effect_edited_while_its_bypass_fades_goes_on_fading() {
    let heard = sine_through_slot(echo_slot(FULL_MIX));
    let [passed_by, edited] =
        [FULL_MIX, NEARLY_FULL_MIX].map(|mix| sine_through_slot(bypassed(echo_slot(mix))));
    let edits = [(EDITED_AT, &passed_by), (EDITED_AT + WITHIN_A_FADE, &edited)];
    assert_edits_glide("Mix edited within the fade", &heard, &edits);
}

/// Reverb 1's Pre-delay moved while a note sounds glides to its new place.
#[test]
fn reverb_1s_pre_delay_edited_while_a_note_sounds_glides() {
    let delayed = |program: &str, milliseconds: i128| {
        instrument(sine_through(vec![sound(&[
            (EFFECT, text(reverb1::constants::NAME)),
            (spec::MIX, whole(FULL_MIX)),
            (reverb1::constants::PROGRAM, text(program)),
            (reverb1::constants::PRE_DELAY, whole(milliseconds)),
        ])]))
    };
    let (none, half_a_cycle) = (0, 5);
    for program in [reverb1::constants::CHORUS, reverb1::constants::SMALL_HALL] {
        let (early, late) = (delayed(program, none), delayed(program, half_a_cycle));
        assert_edits_glide(program, &early, &[(EDITED_AT, &late)]);
        assert_edits_glide(program, &late, &[(EDITED_AT, &early)]);
    }
}

/// A low sine through Texture Space's swell of a division of the beat, a Decay of so many sixteenths under none.
fn synced_swell(decay: i128) -> PlayedInstrument {
    instrument(sine_through(vec![sound(&[
        (EFFECT, text(texture_space::NAME)),
        (spec::MIX, whole(FULL_MIX)),
        (texture_space::SYNC, Data::Bool(true)),
        (texture_space::SYNCED_DECAY, whole(decay)),
    ])]))
}

/// The two messages that tell the engine the song's tempo at a sample.
pub(super) fn tempo_at(sample: usize, quarters_a_minute: i64) -> [EngineEvent; PAIR] {
    let tenths = quarters_a_minute * TEMPO_TENTHS;
    let part = |kind: i64, value: i64| EngineEvent {
        sample: sample as i64,
        kind,
        pitch: 0.0,
        velocity: value as f64,
        ..struck(PITCH)
    };
    [part(TEMPO_COARSE, tenths / VALUE_PART), part(TEMPO_FINE, tenths % VALUE_PART)]
}

/// A synced swell's Decay in sixteenths under none, and the song's tempo in quarter notes a minute.
#[derive(Clone, Copy)]
struct SwellTiming {
    decay: i128,
    tempo: i64,
}

/// What a synced swell plays of a held note on the left, its timing as given until the edit and from it on.
fn swelled(first: SwellTiming, next: SwellTiming) -> Vec<f32> {
    let mut events = vec![struck(PITCH)];
    events.extend(tempo_at(0, first.tempo));
    events.extend(tempo_at(EDITED_AT, next.tempo));
    let (before, after) = (synced_swell(first.decay), synced_swell(next.decay));
    let edits = [(EDITED_AT, &after)];
    let edits = if first.decay == next.decay { &[] } else { &edits[..] };
    played_through_edits(events, &before, edits, EDITED_AT * PAIR)
}

/// A synced swell whose Decay is edited, or whose song changes tempo, while a note sounds glides to its new time.
#[test]
fn a_synced_swell_glides_as_it_is_edited_and_as_the_tempo_changes() {
    let (a_beat, half_a_beat, slow, faster) = (-4, -2, 90, 110);
    let first = SwellTiming { decay: a_beat, tempo: slow };
    let edits = [
        ("Decay edited", SwellTiming { decay: half_a_beat, ..first }),
        ("the tempo changed", SwellTiming { tempo: faster, ..first }),
    ];
    for (edit, next) in edits {
        assert_glides(
            edit,
            &EditPlayings {
                edited: &swelled(first, next),
                unedited: &swelled(first, first),
                edited_alone: &swelled(next, next),
                edit: EDITED_AT,
            },
        );
    }
}
