// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The WAV export of a song whose sound passes through a plugin effect, the test effect in place of one installed: the
//! track is heard through it in its FX slot's place among built-in effects, at its slot's Mix, through a submixer's
//! slot for every track sent there, in time with the song whatever delay it reports, faster than real time, and as it
//! was after its set is saved and opened again; and which process each plugin effect of a set plays through as the set
//! is edited.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use llamatron_backend::audio::processor_time;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_model::addresses::effect_moves::MOVE_EFFECT_BLOCK;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SetSectionWords, SoundEngineWords,
};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::plugin_effects::PluginEffectPlace;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, SongToRender};
use llamatron_playback::plugins::{find_plugins_in, PluginFollower};
use llamatron_synthesis::constants::spec::{BYPASS, EFFECT, EFFECTS, MIX, PLUGIN_EFFECT};
use llamatron_synthesis::dsp::testing::loudest_of;
use llamatron_synthesis::effects::multitap;
use llamatron_synthesis::effects::plugin::PluginEffectSettings;
use llamatron_synthesis::instrument_spec::MIXER;
use llamatron_synthesis::mixers::MixerPlace;
use llamatron_synthesis::plugins::{COMPONENT_STATE, PLUGIN};
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_test_plugins::{make_bundle, synth_state, test_folder, ModuleInfo, TestPluginKind};
use llamatron_tests::scenarios::{pattern_of, rendered, song_of_pattern};
use llamatron_tests::sounds::{list, settings};
use llamatron_tests::test_names;

/// The tune; the delay the test effect may report, in samples, against none.
const TUNE: [i64; 4] = [1, 3, 5, 8];
const DELAY: u32 = 512;
const NO_DELAY: u32 = 0;
/// The test effect's level: what it passes is this share of what reaches it.
const HALF: f32 = 0.5;
const WHOLE: f32 = 1.0;
/// Mix in percent: all wet, half of each, and all dry.
const FULL_MIX: i64 = 100;
const HALF_MIX: i64 = 50;
const NO_MIX: i64 = 0;
/// Louder than this, a sample is heard.
const HEARD: f64 = 1e-3;
/// How far a measured share of a level may be from the one meant, and from each other two samples of one sound.
const LEVEL_TOLERANCE: f64 = 0.05;
const SAMPLE_TOLERANCE: f64 = 1e-6;
/// The channels of a WAV export, whose samples alternate left and right.
const STEREO: f64 = 2.0;
/// The submixer the tests send a track to, counted from 1, and its place among the song's mixers.
const SUBMIXER: i64 = 2;
const SUBMIXER_PLACE: MixerPlace = MixerPlace::Submixer(1);

/// An effect block of the test effect, found as an installed plugin, from a state of a delay and a level, at a Mix
/// where one is given.
pub(super) fn test_effect(delay: u32, level: f32, mix: Option<i64>) -> Data {
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Absent);
    find_plugins_in(vec![folder]);
    let mut pairs = vec![(EFFECT, Data::text(PLUGIN_EFFECT))];
    pairs.extend(mix.map(|mix| (MIX, Data::Whole(mix.into()))));
    let block = settings(&pairs);
    let mut effect = PluginEffectSettings::of_block(&block).expect("the block is a plugin effect");
    effect.set(&PLUGIN, Some(TestPluginKind::Effect.name().to_string())).expect("a plugin name");
    effect.set(&COMPONENT_STATE, Some(synth_state(delay, level).into())).expect("a state");
    effect.into_block(&block)
}

/// An effect block of echoes at full Mix.
fn echoes() -> Data {
    settings(&[
        (EFFECT, Data::text(multitap::constants::NAME)),
        (MIX, Data::Whole(FULL_MIX.into())),
    ])
}

/// A song whose one track plays the tune on a built-in instrument into a submixer, through these effect blocks.
pub(super) fn song_through(blocks: Vec<Data>, submixer: i64) -> Setlist {
    let instrument = built_in_through(blocks, submixer);
    song_of_pattern(pattern_of(&TUNE.map(Some), &[]), TrackType::Normal, instrument)
}

/// A built-in instrument that plays into a submixer through these effect blocks.
pub(super) fn built_in_through(blocks: Vec<Data>, submixer: i64) -> Instrument {
    let made = settings(&[
        (FileLayout::NAME, Data::text(test_names::TRIED)),
        (InstrumentWords::SOUND_ENGINE, Data::text(SoundEngineWords::BUILT_IN)),
        (InstrumentWords::SOUND, settings(&[(EFFECTS, list(blocks))])),
    ]);
    let mut instrument = Instrument::from_data(&made).expect("the instrument is valid");
    instrument.set(&MIXER, Some(submixer)).expect("a submixer");
    instrument
}

/// A song whose one track plays the tune into the submixer whose effect blocks are these.
fn song_through_submixer(blocks: Vec<Data>) -> Setlist {
    let mut set = song_through(Vec::new(), SUBMIXER);
    let name = set.song_names()[0].to_string();
    let song = set.song_mut(&name).expect("the song");
    let sound = SynthSound::from_data(&settings(&[(EFFECTS, list(blocks))]));
    song.set_mixer(SUBMIXER_PLACE, &song.mixer(SUBMIXER_PLACE).with_sound(&sound));
    set
}

/// A song's WAV export's samples.
fn exported(set: &Setlist) -> Vec<f64> {
    let document = Document::new(set.clone(), None);
    let sound = render_song(
        &SongToRender::new(&document, &rendered(set), TEST_SEED),
        &ExportProgress::default(),
    )
    .expect("the song plays offline");
    sound.samples
}

/// The place of the first sample heard in a WAV export.
fn first_heard(samples: &[f64]) -> usize {
    samples.iter().position(|sample| sample.abs() > HEARD).expect("the track is heard")
}

/// Whether two exports are the same within the rounding of a sample.
pub(super) fn is_same_sound(one: &[f64], other: &[f64]) -> bool {
    let is_near = |(sample, other): (&f64, &f64)| (sample - other).abs() < SAMPLE_TOLERANCE;
    one.len() == other.len() && one.iter().zip(other).all(is_near)
}

/// A track's sound through the test effect at half its level, at full Mix, is heard at half the level it has without
/// the effect, in the WAV export, which takes less processor time, the plugin's process included, than the sound lasts
/// (acceptance tests 3, 6 and 10).
#[test]
fn a_plugin_effect_shapes_a_tracks_sound_in_the_wav_export_faster_than_real_time() {
    let dry = exported(&song_through(Vec::new(), SUBMIXER));
    let set = song_through(vec![test_effect(NO_DELAY, HALF, None)], SUBMIXER);
    let document = Document::new(set.clone(), None);
    let before = processor_time();
    let sound = render_song(
        &SongToRender::new(&document, &rendered(&set), TEST_SEED),
        &ExportProgress::default(),
    )
    .expect("the song plays offline");
    let took = processor_time() - before;
    assert!(is_half_as_loud(&sound.samples, &dry));
    let seconds = sound.samples.len() as f64 / STEREO / f64::from(sound.rate);
    assert!(took < Duration::from_secs_f64(seconds), "{took:?} for {seconds} s of sound");
}

/// Whether a sound's loudest sample is half the loudest of another's.
fn is_half_as_loud(sound: &[f64], other: &[f64]) -> bool {
    let ratio = loudest_of(sound) / loudest_of(other);
    (ratio - f64::from(HALF)).abs() < LEVEL_TOLERANCE
}

/// The slot's Mix at 0 % leaves the track's sound dry (acceptance test 6).
#[test]
fn a_plugin_effect_at_no_mix_leaves_the_sound_dry() {
    let dry = exported(&song_through(Vec::new(), SUBMIXER));
    let unmixed =
        exported(&song_through(vec![test_effect(NO_DELAY, HALF, Some(NO_MIX))], SUBMIXER));
    assert!(is_same_sound(&dry, &unmixed), "Mix 0 % is dry");
}

/// A plugin effect in FX 2 between echoes in FX 1 and FX 3 is heard in its place: at the test effect's whole level the
/// sound is that of the echoes alone (acceptance test 7).
#[test]
fn a_plugin_effect_between_two_built_in_effects_is_heard_in_its_place() {
    let echoed = exported(&song_through(vec![echoes(), Data::Null, echoes()], SUBMIXER));
    let between = vec![echoes(), test_effect(NO_DELAY, WHOLE, None), echoes()];
    assert!(is_same_sound(&echoed, &exported(&song_through(between, SUBMIXER))));
    let halved = vec![echoes(), test_effect(NO_DELAY, HALF, None), echoes()];
    assert!(is_half_as_loud(&exported(&song_through(halved, SUBMIXER)), &echoed));
}

/// A submixer's FX slot with the test effect at half its level makes the track sent to that submixer half as loud
/// (acceptance test 8).
#[test]
fn a_tracks_sound_passes_through_its_submixers_plugin_effect() {
    let dry = exported(&song_through_submixer(Vec::new()));
    let through = exported(&song_through_submixer(vec![test_effect(NO_DELAY, HALF, None)]));
    assert!(is_half_as_loud(&through, &dry));
}

/// A plugin effect that reports a delay of 512 samples, in a track's FX slot or a submixer's, leaves the track heard
/// from the same sample as with none, with nothing to set (acceptance test 9).
#[test]
fn a_plugin_effects_delay_is_made_up_for_in_the_wav_export() {
    let in_time = first_heard(&exported(&song_through(Vec::new(), SUBMIXER)));
    let late_slot = song_through(vec![test_effect(DELAY, WHOLE, None)], SUBMIXER);
    assert_eq!(first_heard(&exported(&late_slot)), in_time, "a track's FX slot");
    let late_submixer = song_through_submixer(vec![test_effect(DELAY, WHOLE, None)]);
    assert_eq!(first_heard(&exported(&late_submixer)), in_time, "a submixer's FX slot");
}

/// A plugin effect that reports a delay, bypassed or at a Mix under 100%, does not move the track in the WAV export: at
/// the test effect's whole level the track sounds as with no effect, on a track's FX slot and on a submixer's.
#[test]
fn a_bypassed_or_mixed_plugin_effect_leaves_the_track_in_time_in_the_wav_export() {
    let dry = exported(&song_through(Vec::new(), SUBMIXER));
    let mut bypassed = test_effect(DELAY, WHOLE, None);
    bypassed.set(BYPASS, Data::Bool(true));
    let mixed = [NO_MIX, HALF_MIX].map(|mix| test_effect(DELAY, WHOLE, Some(mix)));
    for effect in mixed.into_iter().chain([bypassed]) {
        let on_track = exported(&song_through(vec![effect.clone()], SUBMIXER));
        assert!(is_same_sound(&dry, &on_track), "on a track: {effect:?}");
        let on_submixer = exported(&song_through_submixer(vec![effect.clone()]));
        assert!(is_same_sound(&dry, &on_submixer), "on a submixer: {effect:?}");
    }
}

/// A set with a plugin effect saved and opened again plays as it did, its plugin's saved state included, read into one
/// block that a copy of the set shares (acceptance test 11, 3957 A).
#[test]
fn a_plugin_effect_saved_and_opened_again_sounds_as_it_did() {
    let set = song_through(vec![test_effect(NO_DELAY, HALF, None)], SUBMIXER);
    let mut document = Document::new(set.clone(), None);
    let path = test_folder().join(test_names::TRIED).with_extension(test_names::YML);
    document.save(&path).expect("the set is saved");
    let opened = Document::open(&path).expect("the set opens again");
    assert!(is_same_sound(&exported(&set), &exported(opened.setlist())));
    let copy = opened.setlist().clone();
    let (read, copied) = (saved_state(opened.setlist()), saved_state(&copy));
    assert!(
        read.zip(copied).is_some_and(|(read, copied)| Arc::ptr_eq(&read, &copied)),
        "one block"
    );
}

/// An FX slot of the first track's instrument of a set's song, by its number from 1, with the song's name.
fn slot(set: &Setlist, number: usize) -> Option<(PluginEffectPlace, String)> {
    let song = set.song_names()[0].to_string();
    let track = set.song(&song)?.track_ids()[0];
    let owner = SoundOwner::Instrument(InstrumentOwner { song: &song, track }.key());
    Some((PluginEffectPlace { owner, number }, song))
}

/// The saved state of the plugin effect in the first FX slot of the first track's instrument of a set's song.
fn saved_state(set: &Setlist) -> Option<Arc<[u8]>> {
    let (place, song) = slot(set, 1)?;
    place.settings(set, &song)?.own(&COMPONENT_STATE)
}

/// The rate the test effects load at, in samples a second, how long they may take, and how often their answers are read
/// meanwhile.
const LOAD_RATE: f64 = 44100.0;
const LOAD_DEADLINE: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(5);
/// The FX slots of the first track that the test of moved plugin effects uses.
const FIRST_SLOT: usize = 1;
const SECOND_SLOT: usize = 2;
const THIRD_SLOT: usize = 3;
const SLOTS: [usize; 3] = [FIRST_SLOT, SECOND_SLOT, THIRD_SLOT];
/// The song's name after a test renames it.
const NEW_NAME: &str = "another name";

/// The folder of the block of the plugin that plays in each of the tests' FX slots; none in a slot of no plugin.
type SlotBlocks = [Option<PathBuf>; SLOTS.len()];
/// An edit of a document, Undo or Redo, and what plays in the slots after it.
type Step = (fn(&mut Document), SlotBlocks);

/// The blocks that play now in the tests' FX slots.
fn playing_blocks(follower: &mut PluginFollower, document: &Document) -> SlotBlocks {
    follower.follow(document);
    let playing = follower.playing_effects();
    SLOTS.map(|number| {
        let set = document.setlist();
        let (block, song) = slot(set, number)?;
        let place = block.plugin_place(set, &song)?;
        playing.iter().find(|effect| effect.place == place).map(|effect| effect.block.clone())
    })
}

/// A document edited as one undo step.
fn edit(document: &mut Document, change: impl FnOnce(&mut EditScope<'_>) -> Result<(), Refused>) {
    document.change_whole_set(|scope, _| change(scope)).expect("the edit is taken");
    assert!(document.record_edit(), "one undo step");
}

/// The plugin effect of an FX slot of the first track moved onto another slot, as a person drags it there.
fn move_slot(document: &mut Document, from: usize, onto: usize) {
    let (PluginEffectPlace { owner, number }, _) =
        slot(document.setlist(), from).expect("the slot");
    let answers = vec![Answer::Number(onto as i64)];
    let request = Request { target: Target::EffectBlock { owner, number }, answers };
    let random = &mut document.random().clone();
    edit(document, |scope| MOVE_EFFECT_BLOCK.apply(scope, &request, random).map(drop));
}

/// The current song renamed.
fn rename_song(document: &mut Document) {
    let name = document.current_song_name().to_string();
    let song = ListedItem::Named { section: SetSectionWords::SONGS, name };
    edit(document, |scope| song.rename(scope, NEW_NAME));
}

/// The playing blocks once this many plugin effects have loaded.
fn loaded_blocks(follower: &mut PluginFollower, document: &Document, count: usize) -> SlotBlocks {
    let began = Instant::now();
    loop {
        let playing = playing_blocks(follower, document);
        if playing.iter().flatten().count() == count {
            return playing;
        }
        assert!(began.elapsed() < LOAD_DEADLINE, "the plugin effects load");
        std::thread::sleep(TICK);
    }
}

/// Two plugin effects of the same plugin on one track each play on through the process they loaded in as they trade
/// slots, as one moves to an empty slot and as their song is renamed, and through every Undo and Redo of those.
#[test]
fn each_plugin_effect_plays_on_in_its_own_process_as_it_moves_and_its_song_is_renamed() {
    let blocks = vec![test_effect(NO_DELAY, HALF, None), test_effect(NO_DELAY, WHOLE, None)];
    let count = blocks.len();
    let mut document = Document::new(song_through(blocks, SUBMIXER), None);
    let mut follower = PluginFollower::new(LOAD_RATE);
    let [first, second, none] = loaded_blocks(&mut follower, &document, count);
    let undo: fn(&mut Document) = |document| drop(document.undo());
    let redo: fn(&mut Document) = |document| drop(document.redo());
    let begun = [first.clone(), second.clone(), none.clone()];
    let traded = [second.clone(), first.clone(), none.clone()];
    let moved = [none, first, second];
    let steps: Vec<Step> = vec![
        (|document| move_slot(document, FIRST_SLOT, SECOND_SLOT), traded.clone()),
        (|document| move_slot(document, FIRST_SLOT, THIRD_SLOT), moved.clone()),
        (rename_song, moved.clone()),
        (undo, moved.clone()),
        (undo, traded.clone()),
        (undo, begun),
        (redo, traded),
        (redo, moved.clone()),
        (redo, moved),
    ];
    for (number, (step, expected)) in steps.into_iter().enumerate() {
        step(&mut document);
        assert_eq!(playing_blocks(&mut follower, &document), expected, "step {number}");
    }
}

/// A copy of a song has plugins of its own, so that a change in the window of one is not heard in the other.
#[test]
fn a_copy_of_a_song_plays_through_plugins_of_its_own() {
    let mut set = song_through(vec![test_effect(NO_DELAY, HALF, None)], SUBMIXER);
    let (block, song) = slot(&set, 1).expect("the slot");
    set.copy_item(SetSectionWords::SONGS, &song, NEW_NAME).expect("the song is copied");
    let track = set.song(NEW_NAME).expect("the copy").track_ids()[0];
    let owner = SoundOwner::Instrument(InstrumentOwner { song: NEW_NAME, track }.key());
    let copied = PluginEffectPlace { owner, number: 1 }.plugin_place(&set, NEW_NAME);
    assert!(copied.is_some(), "the copy has the plugin effect");
    assert_ne!(copied, block.plugin_place(&set, &song));
}
