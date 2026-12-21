// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's sound edited while its notes sound, as playback writes the sound and the engine takes each edit:
//! the edit's new sound goes on from everything the old one remembered, so that what was not edited plays on as it was,
//! and a voice keeps nothing of the old sound's settings, so that what was edited is heard on the notes sounding.

use llamatron_backend::constants::wire::event::{
    CONTROL, NOTE_OFF, NOTE_ON, TEMPO_COARSE, TEMPO_FINE,
};
use llamatron_backend::constants::wire::{TEMPO_TENTHS, VALUE_PART};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::edited::{RowIndex, SavedObjectAccess};
use llamatron_core::editing::plain::PlainValue;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{
    self, EFFECT, EFFECTS, ENVELOPES, FILTER_SHARING, LFOS, OSCILLATORS,
};
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::effects;
use llamatron_synthesis::effects::texture_space::constants as texture_space;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::{self, Suitability};
use llamatron_synthesis::synth::sound::editor as sound_editor;
use llamatron_tests::sounds::{list, moved, sent_spec, shown_rows};

use crate::synths::testing::{
    differs, edit_turns, energy_of, instrument, route, sound, text, typed, whole, EditPlayings,
    CHUNK, PITCH, RATE, VELOCITY,
};

/// How many chunks are played before the edit, and in all.
const CHUNKS_BEFORE: usize = 40;
const CHUNKS: usize = 80;
/// The chord held: the test note, a major third and a fifth above.
const CHORD: [f64; 3] = [PITCH, PITCH + 4.0, PITCH + 7.0];
/// The song's tempo, in quarter notes a minute, and the mod wheel's place among the CCs and the value it is sent.
const TEMPO: i64 = 128;
const MOD_WHEEL: f64 = 1.0;
const WHEEL_VALUE: f64 = 100.0;

/// Whether the chord is held through the edit, or let go before it, so that only what the effects still ring is heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chord {
    Held,
    LetGo,
}

/// The chunk a chord let go ends at, half the way to the edit.
const LET_GO_CHUNK: usize = CHUNKS_BEFORE / 2;

/// A chord held while one instrument plays, at the song's tempo and with the mod wheel moved, and the instrument the
/// engine takes in its place partway, if any, sample by sample.
fn played_across(before: &Instrument, after: Option<&Instrument>) -> Vec<f32> {
    played_with(before, after, Chord::Held)
}

/// A chord held or let go while one instrument plays, and the instrument the engine takes in its place partway, if any.
fn played_with(before: &Instrument, after: Option<&Instrument>, chord: Chord) -> Vec<f32> {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(before), RATE)));
    let event = |sample: i64, kind: i64, pitch: f64, velocity: f64| EngineEvent {
        sample,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity,
        hit: None,
    };
    let tenths = TEMPO * TEMPO_TENTHS;
    engine.schedule(event(0, TEMPO_COARSE, 0.0, (tenths / VALUE_PART) as f64));
    engine.schedule(event(0, TEMPO_FINE, 0.0, (tenths % VALUE_PART) as f64));
    engine.schedule(event(0, CONTROL, MOD_WHEEL, WHEEL_VALUE));
    let let_go = (LET_GO_CHUNK * CHUNK) as i64;
    for pitch in CHORD {
        engine.schedule(event(0, NOTE_ON, pitch, VELOCITY * MAX_VELOCITY));
        if chord == Chord::LetGo {
            engine.schedule(event(let_go, NOTE_OFF, pitch, 0.0));
        }
    }
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut out = Vec::new();
    for chunk in 0..CHUNKS {
        if let Some(after) = after.filter(|_| chunk == CHUNKS_BEFORE) {
            engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(after), RATE)));
        }
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        out.extend_from_slice(&left);
    }
    out
}

/// An engine's sound moved by everything a sound remembers between samples apart from its voices: a free LFO and one
/// following the tempo on its pitch, the mod wheel on its cutoff, and a ladder shared by its notes, swept by Env 2 and
/// following the newest key.
fn remembering(engine: &str) -> Instrument {
    let (vibrato, wheel, sweep, tracking) = (10, 30, 50, 50);
    let (free_lfo, synced_lfo, wheel_source) = ("lfo1", "lfo2", "cc1");
    let free = sound(&[(spec::ON, Data::Bool(true))]);
    let synced = sound(&[(spec::ON, Data::Bool(true)), (spec::SYNC, Data::Bool(true))]);
    let ladder = sound(&[
        (spec::TYPE, text(spec::LADDER)),
        (spec::ENV_AMOUNT, whole(sweep)),
        (spec::KEY_TRACK, whole(tracking)),
    ]);
    instrument(sound(&[
        (OSCILLATORS, typed(engine)),
        (SoundWords::FILTER, ladder),
        (FILTER_SHARING, text(FilterSharingWords::SHARED)),
        (LFOS, list(vec![free, synced])),
        (
            spec::MATRIX,
            list(vec![
                route(free_lfo, spec::PITCH, vibrato),
                route(synced_lfo, spec::PITCH, vibrato),
                route(wheel_source, spec::CUTOFF, wheel),
            ]),
        ),
    ]))
}

/// On every engine a track takes, walked from their registry, a held chord's sound sent again unchanged, as an edit
/// that leaves the sound as it was sends it, plays on sample for sample as it would have: no LFO starts its cycle
/// again or loses the tempo, the mod wheel keeps its place, and the shared filter keeps its sweep and its memory.
#[test]
fn a_sound_sent_again_while_its_chord_sounds_plays_on_as_it_was() {
    let taken = |name: &&str| oscillators::is_taken(name, Suitability::Any);
    for engine in oscillators::REGISTRY.iter().map(|entry| entry.name).filter(taken) {
        let sound = remembering(engine);
        let unedited = played_across(&sound, None);
        let sent_again = played_across(&sound, Some(&sound));
        let first_apart = unedited.iter().zip(&sent_again).position(|(was, is)| was != is);
        assert_eq!(first_apart, None, "{engine} plays on as it was");
    }
}

/// Whether an edit from one sound to another, taken while a chord sounds, is heard on the chord: the two play alike up
/// to the edit and apart after it.
fn is_heard_on_a_held_chord(before: &Data, after: &Data) -> bool {
    let (before, after) = (instrument(before.clone()), instrument(after.clone()));
    let (unedited, edited) = (played_across(&before, None), played_across(&before, Some(&after)));
    let edit = CHUNKS_BEFORE * CHUNK;
    unedited[..edit] == edited[..edit] && differs(&unedited[edit..], &edited[edit..])
}

/// A voice keeps nothing it worked out from a setting: Basic's Detune and Fine, which its oscillators' speeds are
/// worked out from, and Drone's Voices and Spread, which its drift reads, are each heard on a chord already sounding.
#[test]
fn tuning_and_the_swarm_edited_on_a_held_chord_are_heard() {
    let (semitone, cents) = (1, 30);
    let saw = |setting: &str, value: i128| {
        let oscillator = sound(&[(spec::WAVEFORM, text(spec::SAW)), (setting, whole(value))]);
        let basic =
            sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![oscillator]))]);
        sound(&[(OSCILLATORS, basic)])
    };
    for setting in [spec::DETUNE, spec::FINE] {
        let edited = if setting == spec::DETUNE { semitone } else { cents };
        let heard = is_heard_on_a_held_chord(&saw(setting, 0), &saw(setting, edited));
        assert!(heard, "Basic's {setting} is heard on a held chord");
    }
    let (two_voices, six_voices, spread_starting, spread_wide) = (2, 6, 20, 50);
    let swarm = |voices: i128, spread: i128| {
        let ring = sound(&[
            (spec::TYPE, text(drone::NAME)),
            (drone::VOICES, whole(voices)),
            (drone::SPREAD, whole(spread)),
        ]);
        sound(&[(OSCILLATORS, ring)])
    };
    let starting = swarm(six_voices, spread_starting);
    let edits = [
        (drone::VOICES, swarm(two_voices, spread_starting)),
        (drone::SPREAD, swarm(six_voices, spread_wide)),
    ];
    for (setting, edited) in edits {
        assert!(
            is_heard_on_a_held_chord(&starting, &edited),
            "Drone's {setting} is heard on a held chord"
        );
    }
}

/// An instrument whose notes end at once when let go, through one effect at a Mix, so that only the effect rings
/// after.
fn ringing_through(effect: &str, mix: i128) -> Instrument {
    ending_at_once_through(sound(&[(EFFECT, text(effect)), (spec::MIX, whole(mix))]))
}

/// An instrument whose notes end at once when let go, through one effect block.
fn ending_at_once_through(block: Data) -> Instrument {
    let at_once = 0;
    let ending_at_once = sound(&[(spec::TYPE, text(spec::ADSR)), (spec::RELEASE, whole(at_once))]);
    instrument(sound(&[(EFFECTS, list(vec![block])), (ENVELOPES, list(vec![ending_at_once]))]))
}

/// Every effect, walked from its registry, its Mix moved from all to none while it rings after a chord is let go,
/// fades its echoes or its tail out over the glide with no click, wherever a cut from the one sound to the other would
/// click.
#[test]
fn every_effects_mix_moved_while_it_rings_glides_without_a_click() {
    let (all, none) = (100, 0);
    let (mut could_click, mut clicking) = (0, Vec::new());
    for effect in effects::REGISTRY.iter().map(|entry| entry.name) {
        let (before, after) = (ringing_through(effect, all), ringing_through(effect, none));
        let edited = played_with(&before, Some(&after), Chord::LetGo);
        let unedited = played_with(&before, None, Chord::LetGo);
        let edited_alone = played_with(&after, None, Chord::LetGo);
        let edit = CHUNKS_BEFORE * CHUNK;
        let turns = edit_turns(&EditPlayings {
            edited: &edited,
            unedited: &unedited,
            edited_alone: &edited_alone,
            edit,
        });
        if !turns.can_click() {
            continue;
        }
        could_click += 1;
        if turns.clicks() {
            clicking.push(format!("{effect}: {} against {}", turns.across, turns.alone));
        }
    }
    assert!(could_click > 0, "no effect's Mix cut on its tail clicks");
    assert!(clicking.is_empty(), "{clicking:#?}");
}

/// A setting of a number of an effect as it is tried: the effect's block at full Mix, in the company of the first of
/// its choices the setting shows with (an analog delay's Wow shows only in the Analog mode), the setting, its row and
/// its range.
struct EffectTrial {
    effect: &'static str,
    block: Data,
    setting: &'static str,
    key: RowIndex,
    range: (i64, i64),
    editor: SavedObjectAccess,
}

impl EffectTrial {
    /// Every setting of a number of an effect, each tried once: in the block at its defaults where it shows there,
    /// else at the first choice of a setting of choices it shows with.
    fn every_one_of(effect: &'static str) -> Vec<EffectTrial> {
        let Some(editor) = sound_editor(EFFECTS, effect) else {
            return Vec::new();
        };
        let mut trials: Vec<EffectTrial> = Vec::new();
        let rows = companies(effect, FULL_MIX).into_iter().flat_map(|block| {
            let rows = shown_rows(&editor, &block);
            rows.into_iter().map(move |row| (block.clone(), row))
        });
        for (block, row) in rows {
            let (Some(setting), Some(range)) = (row.facts.setting, row.facts.range) else {
                continue;
            };
            if trials.iter().any(|trial| trial.setting == setting) {
                continue;
            }
            trials.push(EffectTrial { effect, block, setting, key: row.key, range, editor });
        }
        trials
    }

    /// What is wrong with an edit of the setting from the lowest of its range to the highest while a chord is held or
    /// rings after it is let go: a click, where a cut from the old sound to the new would click.
    fn unglided_edit(&self, chord: Chord, way: EditDirection) -> Option<String> {
        let (lowest, highest) = self.range;
        let at = |value: i64| {
            stored(&self.editor, &self.block, self.key, &PlainValue::Whole(value))
                .map(ending_at_once_through)
        };
        let (from, to) =
            if way == EditDirection::Up { (lowest, highest) } else { (highest, lowest) };
        let (before, after) = (at(from)?, at(to)?);
        let edited = played_with(&before, Some(&after), chord);
        let unedited = played_with(&before, None, chord);
        let edited_alone = played_with(&after, None, chord);
        let turns = edit_turns(&EditPlayings {
            edited: &edited,
            unedited: &unedited,
            edited_alone: &edited_alone,
            edit: CHUNKS_BEFORE * CHUNK,
        });
        let (effect, setting) = (self.effect, self.setting);
        turns.is_unglided().then(|| {
            let (across, alone) = (turns.across, turns.alone);
            format!("{effect} {setting} {from} to {to} {chord:?}: {across} against {alone} alone")
        })
    }
}

/// Which way an edit moves a setting: from the lowest of its range to the highest, or back.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditDirection {
    Up,
    Down,
}

/// An effect's Mix at its fullest.
const FULL_MIX: i128 = 100;

/// An effect's block at a Mix in every company it is tried in: at its defaults, and at each choice of each of its
/// settings of choices, as the page stores it (an analog delay's start in the Analog mode).
fn companies(effect: &str, mix: i128) -> Vec<Data> {
    let plain = sound(&[(EFFECT, text(effect)), (spec::MIX, whole(mix))]);
    let Some(editor) = sound_editor(EFFECTS, effect) else {
        return vec![plain];
    };
    let mut blocks = vec![plain.clone()];
    for row in shown_rows(&editor, &plain).iter().filter(|row| row.facts.choices.is_some()) {
        let values = moved(&row.facts);
        blocks.extend(values.iter().filter_map(|value| stored(&editor, &plain, row.key, value)));
    }
    blocks
}

/// An effect's block with one of its rows at a value, as the page stores it; None where the effect refuses the value.
fn stored(
    editor: &SavedObjectAccess,
    block: &Data,
    key: RowIndex,
    value: &PlainValue,
) -> Option<Data> {
    let changed = (editor.store)(block, &Data::Null, key, value).ok()?;
    let mut moved = block.clone();
    moved.set_all(&changed);
    Some(moved)
}

/// Every setting of a number of every effect, walked from its registry, edited from the lowest of its range to the
/// highest and back while a chord is held and while it rings after the chord is let go, glides there: no delay's read point
/// jumps, no echo or tail starts again from silence, and the sound turns no sharper across the edit than CLICK_MARGIN
/// times either sound alone, or a thousandth of what a cut from the old sound to the new makes, where a cut clicks.
/// The settings are tried side by side, one thread a setting.
#[test]
fn every_effect_setting_edited_while_it_sounds_glides_without_a_click() {
    let trials: Vec<EffectTrial> =
        effects::REGISTRY.iter().flat_map(|entry| EffectTrial::every_one_of(entry.name)).collect();
    let failures: Vec<String> = std::thread::scope(|scope| {
        let running: Vec<_> = trials
            .iter()
            .flat_map(|trial| [(trial, Chord::Held), (trial, Chord::LetGo)])
            .flat_map(|(trial, chord)| {
                [EditDirection::Up, EditDirection::Down].map(|way| (trial, chord, way))
            })
            .map(|(trial, chord, way)| scope.spawn(move || trial.unglided_edit(chord, way)))
            .collect();
        running
            .into_iter()
            .filter_map(|thread| thread.join().expect("a trial runs to its end"))
            .collect()
    });
    assert!(failures.is_empty(), "{} edits: {failures:#?}", failures.len());
}

/// Texture Space's Size, edited from the least to the most and back while a swell sounds, as a chord is held and as it
/// rings after, glides there: the swell's taps, which Size draws earlier or later, fade from their old places to their
/// new.
#[test]
fn texture_space_size_edited_while_it_swells_glides_without_a_click() {
    let swell_milliseconds = 1000;
    let trials = EffectTrial::every_one_of(texture_space::NAME);
    let mut size = trials
        .into_iter()
        .find(|trial| trial.setting == texture_space::SIZE)
        .expect("Texture Space has a Size");
    let decay = shown_rows(&size.editor, &size.block)
        .into_iter()
        .find(|row| row.facts.setting == Some(texture_space::DECAY))
        .expect("Texture Space shows its Decay");
    let swelling = PlainValue::Whole(-swell_milliseconds);
    size.block =
        stored(&size.editor, &size.block, decay.key, &swelling).expect("a swell is stored");
    let edits = [Chord::Held, Chord::LetGo]
        .into_iter()
        .flat_map(|chord| [EditDirection::Up, EditDirection::Down].map(|way| (chord, way)));
    let failures: Vec<String> =
        edits.filter_map(|(chord, way)| size.unglided_edit(chord, way)).collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The least share of the unedited tail's energy an edited tail keeps: an edit of Mix from all to nine tenths keeps
/// about four fifths of it, a tail started again from silence almost none.
const LEAST_TAIL_SHARE: f64 = 0.5;

/// Every effect, walked from its registry in every company it is tried in (an analog delay's bucket chain among them),
/// edited while it still rings after a chord is let go goes on from its sound: with its Mix moved from all to nine
/// tenths, its echoes or its tail ring on through the edit, about nine tenths as loud, never cut.
#[test]
fn every_effect_edited_while_it_rings_rings_on() {
    let nine_tenths = 90;
    let edit = CHUNKS_BEFORE * CHUNK;
    for effect in effects::REGISTRY.iter().map(|entry| entry.name) {
        let pairs = companies(effect, FULL_MIX).into_iter().zip(companies(effect, nine_tenths));
        for (all, less) in pairs {
            let company = all.as_written();
            let (before, after) = (ending_at_once_through(all), ending_at_once_through(less));
            let unedited = played_with(&before, None, Chord::LetGo);
            let edited = played_with(&before, Some(&after), Chord::LetGo);
            let (tail, edited_tail) = (energy_of(&unedited[edit..]), energy_of(&edited[edit..]));
            assert!(
                edited_tail >= LEAST_TAIL_SHARE * tail,
                "{effect} as {company} rings on: {edited_tail} of {tail}"
            );
        }
    }
}
