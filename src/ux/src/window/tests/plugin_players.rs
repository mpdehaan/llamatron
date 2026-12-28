// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What plays a plugin, and what is left of it once nothing does: a plugin effect shapes the sound of one track
//! alone, whatever a person edits as the song plays and however it is played again; and a plugin that the song no
//! longer has is unloaded at once, its memory freed, with nothing played, pressed or clicked after the edit.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::testing::found::track_named;
use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_playback::launches::Playback;
use llamatron_playback::plugins::{find_plugins_in, offer_installed_plugins};
use llamatron_strings::labels::{
    MSG_BUILT_IN_SYNTH_ENGINE, MSG_FLUIDSYNTH_ENGINE, MSG_MIDI_ENGINE, MSG_PLUGIN_ENGINE,
};
use llamatron_strings::marks::MSG_NONE_SHOWN;
use llamatron_test_plugins::{make_bundle, pause_loading, test_folder, ModuleInfo, TestPluginKind};

use super::effect_slots::{choose_effect, slot_tiles};
use super::mixer_pages::on_master;
use super::plugin_effects::on_plugin_effect_in;
use super::plugin_tracks::{
    find_test_plugins, find_test_plugins_in, flip_mute, on_plugin_engine_of_plugins_found, pick,
    wait_for_load,
};
use crate::testing::constants::{ENGINE_FIELD, TEST_TRACK};
use crate::testing::live_pages::on_first_mixer;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;
use crate::window::UiWindow;

/// The FX slot the tests choose a plugin effect in, with no effect on the tests' track before.
const SLOT: usize = 2;
/// How many spans of 128 samples the silent sound output asks for in a second, at its 48,000 samples a second, and the
/// most of them that one player asks a plugin for, a little more, since a busy computer catches up.
const SPANS_A_SECOND: f64 = 375.0;
const MOST_OF_ONE_PLAYER: f64 = SPANS_A_SECOND * 1.3;
/// The least of them that a player asks for while a busy computer falls behind.
const LEAST_OF_ONE_PLAYER: f64 = SPANS_A_SECOND * 0.5;
/// How long a plugin's spans are counted.
const COUNTED: Duration = Duration::from_millis(800);
/// How long what a test waits for may take, and how often the window is ticked meanwhile.
const DEADLINE: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(5);
/// The effects a slot is changed to, as their picker shows them.
const CHORUS: &str = "Chorus";
const EMPTY: &str = "(empty)";
/// A second effect installed: its name, by whose last words the test plugins' library knows itself for the effect; its
/// bundle's; and the folder it is in beside the first one's.
const OTHER_EFFECT: &str = "Other Test Effect";
const OTHER_EFFECT_BUNDLE: &str = "Other Test Effect.vst3";
const OTHER_FOLDER: &str = "other effect";
/// The name of a song added.
const NEW_SONG: &str = "Another Song";
/// Where this program's open files are listed.
const OPEN_FILES: &str = "/dev/fd";

/// The window ticked, as between inputs, until something is true.
fn wait_until(
    reader: &mut UiDescriptionReader,
    what: &str,
    is_true: impl Fn(&UiDescriptionReader) -> bool,
) {
    let began = Instant::now();
    while !is_true(reader) {
        assert!(began.elapsed() < DEADLINE, "{what}");
        std::thread::sleep(TICK);
        reader.tick();
    }
}

/// The folders of the blocks of the plugins that run.
fn blocks(reader: &UiDescriptionReader) -> Vec<PathBuf> {
    reader.window().session.playback.plugin_blocks()
}

/// The window ticked until a plugin has played more spans than it had.
fn wait_for_spans(reader: &mut UiDescriptionReader, block: &std::path::Path) {
    let before = Playback::played_spans(block);
    wait_until(reader, "the plugin plays", |_| Playback::played_spans(block) > before);
}

/// How many spans a second a plugin is asked for while the window is ticked.
fn spans_a_second(reader: &mut UiDescriptionReader, block: &std::path::Path) -> f64 {
    wait_for_spans(reader, block);
    let (began, before) = (Instant::now(), Playback::played_spans(block));
    while began.elapsed() < COUNTED {
        std::thread::sleep(TICK);
        reader.tick();
    }
    let played = Playback::played_spans(block) - before;
    played as f64 / began.elapsed().as_secs_f64()
}

/// The tests' track in the song of a window.
fn own_track(window: &UiWindow) -> TrackId {
    track_named(window.session.document.song(), TEST_TRACK).expect("the tests' track")
}

/// An edit of the song, given the tests' track.
type UiSongEdit = fn(&mut Song, TrackId);

/// The song of a window edited as one undo step.
fn edit_song(reader: &mut UiDescriptionReader, edit: UiSongEdit) {
    reader.change_window(|window| {
        let own = own_track(window);
        let edited = window.session.edit(|scope, _| {
            edit(scope.song().expect("the current song"), own);
            Ok::<(), Refused>(())
        });
        edited.expect("the edit is taken");
    });
}

/// The song playing with the test effect loaded on the tests' track, which comes after every other of its kind; and the
/// folder of the effect's block.
fn playing_through_the_effect() -> (UiDescriptionReader, PathBuf) {
    let mut reader = on_plugin_effect_in(SLOT);
    edit_song(&mut reader, |song, own| assert!(song.move_track_before(own, None)));
    pick(&mut reader, TestPluginKind::Effect.name());
    wait_for_load(&mut reader);
    let block = blocks(&reader).pop().expect("the effect runs");
    reader.send(choose(Command::Play));
    wait_for_spans(&mut reader, &block);
    (reader, block)
}

/// A track of the song that is not the tests' track, and comes before it.
fn track_before(song: &Song, own: TrackId) -> TrackId {
    let mut tracks = song.track_ids().into_iter().take_while(|track| *track != own);
    let is_built_in = |track: &TrackId| {
        song.track_instrument(*track)
            .is_some_and(|held| held.get(&SOUND_ENGINE) == SoundEngine::Synth)
    };
    tracks.find(is_built_in).expect("a track with a built-in synth before it")
}

/// The song edited as it plays, then stopped and played again: a track before the one of a plugin effect added, moved,
/// deleted or turned off, the effect still shapes the sound of its own track alone, asked for each span once.
#[test]
fn a_plugin_effect_is_played_by_its_track_alone_after_the_songs_tracks_change() {
    find_test_plugins();
    let edits: &[(&str, UiSongEdit)] = &[
        ("a track added before it", |song, own| {
            let copied = song.copy_track(track_before(song, own), CHORUS);
            assert!(copied.is_some());
        }),
        ("its track moved before the others", |song, own| {
            let first = track_before(song, own);
            assert!(song.move_track_before(own, Some(first)));
        }),
        ("a track before it deleted", |song, own| song.remove_track(track_before(song, own))),
        ("the Engine of a track before it Off", |song, own| {
            let turn_off = song.change_instrument(track_before(song, own), |held| {
                held.set(&SOUND_ENGINE, Some(SoundEngine::Off))
            });
            turn_off.expect("the track's Engine is Off");
        }),
    ];
    for &(what, edit) in edits {
        let (mut reader, block) = playing_through_the_effect();
        edit_song(&mut reader, edit);
        wait_for_spans(&mut reader, &block);
        reader.send(choose(Command::Stop));
        reader.send(choose(Command::Play));
        let asked = spans_a_second(&mut reader, &block);
        assert!(asked < MOST_OF_ONE_PLAYER, "{what}: {asked} spans a second");
    }
}

/// A track muted as the song plays and then unmuted: its sound goes on through its plugin effect both times, so that
/// what still rings as it is muted is not cut.
#[test]
fn a_muted_track_still_plays_through_its_plugin_effect() {
    find_test_plugins();
    let (mut reader, block) = playing_through_the_effect();
    let one_player = LEAST_OF_ONE_PLAYER..MOST_OF_ONE_PLAYER;
    let mut asked_after_flip = || {
        flip_mute(&mut reader);
        spans_a_second(&mut reader, &block);
        spans_a_second(&mut reader, &block)
    };
    let muted = asked_after_flip();
    assert!(one_player.contains(&muted), "muted: {muted} spans a second");
    let unmuted = asked_after_flip();
    assert!(one_player.contains(&unmuted), "unmuted: {unmuted} spans a second");
}

/// What starts a sound in a window, given the tests' track; refused where it cannot.
type UiStart = fn(&mut UiWindow, TrackId) -> Result<(), Refused>;

/// However the song is heard after an edit of its tracks, a plugin effect is asked for each span once: by Play, by
/// Listen on its track's instrument and by a clip looped by hand.
#[test]
fn a_plugin_effect_is_played_by_its_track_alone_however_its_track_is_heard() {
    find_test_plugins();
    let starts: &[(&str, UiStart)] = &[
        ("Play", |window, _| {
            window.session.playback.play_from_scene(&window.session.document, 0).map(drop)
        }),
        ("Listen", |window, own| {
            let document = &window.session.document;
            let key = InstrumentOwner { song: document.current_song_name(), track: own }.key();
            window.session.playback.listen_to_instrument(document, &key).map(drop)
        }),
        ("a clip looped", |window, own| {
            window.session.playback.listen_to_clip(&window.session.document, 0, own).map(drop)
        }),
    ];
    for &(what, start) in starts {
        let (mut reader, block) = playing_through_the_effect();
        edit_song(&mut reader, |song, own| song.remove_track(track_before(song, own)));
        wait_for_spans(&mut reader, &block);
        reader.send(choose(Command::Stop));
        reader.change_window(|window| {
            let own = own_track(window);
            start(window, own).expect("it is heard");
        });
        let asked = spans_a_second(&mut reader, &block);
        assert!(asked < MOST_OF_ONE_PLAYER, "{what}: {asked} spans a second");
    }
}

/// How many files this program has open, the memory and the pipes it shares with each plugin among them.
fn open_files() -> usize {
    std::fs::read_dir(OPEN_FILES).expect("the open files are listed").count()
}

/// What a person changes on the page shown, or in the song.
type UiChange = fn(&mut UiDescriptionReader);

/// Check that a change unloads the one plugin that runs, once it has played: its process ends, its block's folder is
/// removed, and this program has no more files open than before the plugin was picked.
fn check_unloads(
    what: &str,
    mut reader: UiDescriptionReader,
    (plugin, change): (TestPluginKind, UiChange),
) {
    let opened_before = open_files();
    pick(&mut reader, plugin.name());
    wait_for_load(&mut reader);
    let block = blocks(&reader).pop().expect("the plugin runs");
    reader.send(choose(Command::Play));
    wait_for_spans(&mut reader, &block);
    reader.send(choose(Command::Stop));
    change(&mut reader);
    wait_until(&mut reader, &format!("{what}: the process ends"), |_| !block.exists());
    assert!(!blocks(&reader).contains(&block), "{what}: the plugin no longer runs");
    let others = blocks(&reader).len();
    if others == 0 {
        wait_until(&mut reader, &format!("{what}: its memory is freed"), |_| {
            open_files() <= opened_before
        });
    }
}

/// A second test effect installed beside the test plugins, by a name of its own; the folder the test plugins are in.
fn install_other_effect() -> PathBuf {
    let folder = test_folder();
    find_test_plugins_in(folder.clone());
    let other_folder = folder.join(OTHER_FOLDER);
    let made = make_bundle(&other_folder, TestPluginKind::Effect, ModuleInfo::Absent);
    std::fs::rename(made, other_folder.join(OTHER_EFFECT_BUNDLE)).expect("the bundle is renamed");
    find_plugins_in(vec![folder.clone(), other_folder]);
    offer_installed_plugins();
    folder
}

/// A mixer's page with Plugin (VST3) chosen in the slot.
fn with_plugin_effect(mut reader: UiDescriptionReader) -> UiDescriptionReader {
    choose_effect(&mut reader, SLOT, MSG_PLUGIN_ENGINE);
    reader
}

/// What opens a page of the window.
type UiOpenPage = fn() -> UiDescriptionReader;

/// A plugin effect changed to a built-in effect, to no effect and to another plugin, on a track, on a submixer and on
/// the master, is unloaded at once though the song had played through it.
#[test]
fn a_plugin_effect_changed_to_anything_else_is_unloaded_and_its_memory_freed() {
    install_other_effect();
    let changes: &[(&str, UiChange)] = &[
        ("a built-in effect", |reader| choose_effect(reader, SLOT, CHORUS)),
        ("no effect", |reader| choose_effect(reader, SLOT, EMPTY)),
        ("another plugin", |reader| {
            pick(reader, OTHER_EFFECT);
            wait_for_load(reader);
        }),
    ];
    let places: &[(&str, UiOpenPage)] = &[
        ("a track", || on_plugin_effect_in(SLOT)),
        ("a submixer", || with_plugin_effect(on_first_mixer())),
        ("the master", || with_plugin_effect(on_master())),
    ];
    for &(place, start) in places {
        for &(to, change) in changes {
            check_unloads(&format!("{place}, {to}"), start(), (TestPluginKind::Effect, change));
        }
    }
}

/// An Engine chosen on the tests' track's Instrument page, by its name in the picker.
fn choose_engine(reader: &mut UiDescriptionReader, engine: &str) {
    assert!(reader.click(ENGINE_FIELD, UiClickCount::Single), "the Engine's picker opens");
    assert!(reader.click_subwindow_row(engine), "{engine} is offered");
}

/// A plugin synth's track given another Engine: the plugin is unloaded at once though it had played.
#[test]
fn a_plugin_synth_changed_to_any_other_engine_is_unloaded_and_its_memory_freed() {
    find_test_plugins();
    let engines: &[(&str, UiChange)] = &[
        ("the built-in synth", |reader| choose_engine(reader, MSG_BUILT_IN_SYNTH_ENGINE)),
        ("FluidSynth", |reader| choose_engine(reader, MSG_FLUIDSYNTH_ENGINE)),
        ("external MIDI", |reader| choose_engine(reader, MSG_MIDI_ENGINE)),
    ];
    for &(to, change) in engines {
        check_unloads(to, on_plugin_engine_of_plugins_found(), (TestPluginKind::Synth, change));
    }
}

/// The track of a plugin deleted, another song made current and another set opened: the plugin, a synth or an effect, is
/// unloaded at once though it had played.
#[test]
fn a_plugin_whose_track_song_or_set_goes_is_unloaded_and_its_memory_freed() {
    find_test_plugins();
    let changes: &[(&str, UiChange)] = &[
        ("its track deleted", |reader| edit_song(reader, Song::remove_track)),
        ("another song", |reader| {
            reader.change_window(|window| {
                let document = &mut window.session.document;
                document.change_set(|set| {
                    set.add_starting_song(NEW_SONG).expect("a song is added");
                });
                document.select_song(NEW_SONG);
            });
        }),
        ("another set", |reader| {
            let mut other = Setlist::empty().expect("an empty set");
            other.add_starting_song(NEW_SONG).expect("a song is added");
            reader.change_window(|window| window.session.open_set(Document::new(other, None)));
        }),
    ];
    for &(what, change) in changes {
        let synth = on_plugin_engine_of_plugins_found();
        check_unloads(&format!("a synth, {what}"), synth, (TestPluginKind::Synth, change));
        let effect = on_plugin_effect_in(SLOT);
        check_unloads(&format!("an effect, {what}"), effect, (TestPluginKind::Effect, change));
    }
}

/// The name in the middle of an FX slot's tile, by the slot's number from 1.
fn name_on_tile(reader: &UiDescriptionReader, number: usize) -> Option<String> {
    slot_tiles(reader).into_iter().nth(number - 1).and_then(|(_, tile)| tile.name)
}

/// The tile of an FX slot with Plugin (VST3), on a track and on a mixer, shows nothing in its middle until a plugin is
/// picked there, then its name from the pick on; another picked while it loads shows the other's at once, and (none)
/// picked then ends the load, the tile as it was, no process left.
#[test]
fn an_fx_slots_tile_shows_the_name_of_the_plugin_picked_there_from_the_pick_on() {
    let places: &[UiOpenPage] =
        &[|| on_plugin_effect_in(SLOT), || with_plugin_effect(on_first_mixer())];
    for open_page in places {
        let folder = install_other_effect();
        check_name_on_tile(open_page(), &folder);
    }
}

/// Check the name on the slot's tile through picks that load from a folder, their loading paused.
fn check_name_on_tile(mut reader: UiDescriptionReader, folder: &std::path::Path) {
    assert_eq!(name_on_tile(&reader, SLOT), None, "no plugin is picked");
    pause_loading(folder);
    let name = TestPluginKind::Effect.name();
    pick(&mut reader, name);
    assert_eq!(name_on_tile(&reader, SLOT).as_deref(), Some(name), "it loads");
    let block = blocks(&reader).pop().expect("the pick loads");
    pick(&mut reader, MSG_NONE_SHOWN);
    assert_eq!(name_on_tile(&reader, SLOT), None, "the load is ended");
    wait_until(&mut reader, "the pick ends", |_| !block.exists());
    pick(&mut reader, name);
    pick(&mut reader, OTHER_EFFECT);
    assert_eq!(name_on_tile(&reader, SLOT).as_deref(), Some(OTHER_EFFECT), "the other loads");
    wait_for_load(&mut reader);
    assert_eq!(name_on_tile(&reader, SLOT).as_deref(), Some(OTHER_EFFECT), "it has loaded");
}

/// A plugin picked and still loading as another is picked there, and one picked that cannot be used there: neither
/// process is left.
#[test]
fn a_pick_replaced_or_refused_leaves_no_process() {
    let synths = test_folder();
    make_bundle(&synths, TestPluginKind::Synth, ModuleInfo::Absent);
    find_plugins_in(vec![synths]);
    offer_installed_plugins();
    let mut reader = on_plugin_effect_in(SLOT);
    pick(&mut reader, TestPluginKind::Synth.name());
    let refused = blocks(&reader).pop().expect("the pick loads");
    wait_until(&mut reader, "a pick refused ends", |_| !refused.exists());
    assert_eq!(blocks(&reader), Vec::<PathBuf>::new());
    pause_loading(&install_other_effect());
    pick(&mut reader, TestPluginKind::Effect.name());
    let replaced = blocks(&reader).pop().expect("the pick loads");
    pick(&mut reader, OTHER_EFFECT);
    wait_until(&mut reader, "a pick replaced ends", |_| !replaced.exists());
    wait_for_load(&mut reader);
    let said = &reader.window().session.status().text;
    assert_eq!(blocks(&reader).len(), 1, "the other plugin alone runs: {said}");
}
