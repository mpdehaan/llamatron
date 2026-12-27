// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plugin effect in an FX slot of a track's Instrument page and of a submixer's page, as a person meets it, the test
//! plugins found in place of the computer's: Plugin (VST3) offered among the effects, its Plugin field listing the
//! plugins that may be effects with Open in the slot under it, an effect picked loading as one undo step with Open then
//! ready, a change in its own window saved as no undo step, and a synth picked refused on the status line, nothing
//! changed, and one that crashes named on the status line while the song's other tracks are heard.

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::testing::found::track_named;
use llamatron_document::Document;
use llamatron_midi::NOTE_ON;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::SavedPluginState;
use llamatron_model::objects::plugin_effects::PluginEffectPlace;
use llamatron_playback::plugins::{find_plugins_in, offer_installed_plugins};
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::{MSG_PLUGIN_ENGINE, MSG_PLUGIN_LABEL};
use llamatron_strings::marks::MSG_NONE_SHOWN;
use llamatron_strings::messages::{MSG_PLUGIN_IS_A_SYNTH, MSG_PLUGIN_STOPPED};
use llamatron_strings::{fill, named};
use llamatron_synthesis::plugins::COMPONENT_STATE;
use llamatron_test_plugins::{
    make_bundle, synth_state, test_folder, ModuleInfo, TestPluginKind, CRASHING_LEVEL,
    STARTING_DELAY, WINDOW_LEVEL,
};

use super::effect_slots::{choose_effect, is_mix};
use super::plugin_tracks::{
    find_test_plugins, loudest_bands_for, open_plugin_picker, pick, wait_for_load,
};
use crate::description::details::{UiFieldControl, UiFieldDescription};
use crate::testing::constants::TEST_TRACK;
use crate::testing::live_pages::on_first_mixer;
use crate::testing::{window_on, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::choose;

/// The FX slot the tests choose Plugin (VST3) in, and the slot after it, which has no effect on the tests' track, so
/// that Plugin (VST3) chosen there starts at its own Mix.
const SLOT: usize = 1;
const EMPTY_SLOT: usize = 2;
/// How long a change in a plugin's own window may take to reach the set, and how often the window is ticked meanwhile.
const STATE_DEADLINE: std::time::Duration = std::time::Duration::from_secs(10);
const TICK: std::time::Duration = std::time::Duration::from_millis(5);

/// The tests' track's Instrument page with Plugin (VST3) chosen in its first FX slot, among the plugins found already.
fn on_plugin_effect_of_plugins_found() -> UiDescriptionReader {
    on_plugin_effect_in(SLOT)
}

/// The tests' track's Instrument page with Plugin (VST3) chosen in an FX slot, by its number, among the plugins found
/// already.
pub(super) fn on_plugin_effect_in(number: usize) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    choose_effect(&mut reader, number, MSG_PLUGIN_ENGINE);
    reader
}

/// The first submixer's page with Plugin (VST3) chosen in its first FX slot, the test plugins found.
fn on_submixer_plugin_effect() -> UiDescriptionReader {
    find_test_plugins();
    on_submixer_plugin_effect_of_plugins_found()
}

/// The first submixer's page with Plugin (VST3) chosen in its first FX slot, among the plugins found already.
pub(super) fn on_submixer_plugin_effect_of_plugins_found() -> UiDescriptionReader {
    let mut reader = on_first_mixer();
    choose_effect(&mut reader, SLOT, MSG_PLUGIN_ENGINE);
    reader
}

/// The fields of the column that shows the Plugin field, in order; none where the page shows none.
fn plugin_column(reader: &UiDescriptionReader) -> Vec<UiFieldDescription> {
    let page = reader.details();
    let columns = page.into_iter().flat_map(|page| &page.groups).flat_map(|group| &group.columns);
    let has_plugin = |fields: &&Vec<UiFieldDescription>| {
        fields.iter().any(|field| field.label == MSG_PLUGIN_LABEL)
    };
    let fields = columns.map(|column| &column.fields).find(has_plugin);
    fields.cloned().unwrap_or_default()
}

/// Open's button in the slot, as it is now: the field right under the Plugin field; none where it is not there.
fn open_under_plugin(reader: &UiDescriptionReader) -> Option<(FieldId, Availability)> {
    let fields = plugin_column(reader);
    let plugin = fields.iter().position(|field| field.label == MSG_PLUGIN_LABEL)?;
    let under = fields.get(plugin + 1)?;
    let UiFieldControl::Button { button } = &under.control else { return None };
    let id = under.id().filter(|_| button.action == Command::OpenPlugin)?;
    Some((id.clone(), button.availability))
}

/// The availability of Open in the slot.
pub(super) fn open_availability(reader: &UiDescriptionReader) -> Option<Availability> {
    open_under_plugin(reader).map(|(_, availability)| availability)
}

/// Plugin (VST3) chosen in an FX slot of a track shows a Plugin field with "(none)" and, in the slot under it, Open that
/// cannot be pressed yet (acceptance test 1, 4194).
#[test]
fn plugin_chosen_in_an_fx_slot_shows_the_plugin_field_with_none_and_open_dim() {
    find_test_plugins();
    let reader = on_plugin_effect_of_plugins_found();
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN));
    assert_eq!(open_availability(&reader), Some(Availability::Disabled));
}

/// Plugin (VST3) chosen in an FX slot of a submixer shows the Plugin field and, inside the slot under it, Open, as on a
/// track (acceptance test 1, 4194).
#[test]
fn plugin_chosen_in_a_submixers_fx_slot_shows_open_inside_the_slot() {
    let reader = on_submixer_plugin_effect();
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN));
    assert_eq!(open_availability(&reader), Some(Availability::Disabled));
}

/// The test effect picked in a submixer's FX slot loads; then Open there can be pressed, and Down from the Plugin field
/// reaches it, where ENTER opens the plugin's window with nothing refused (acceptance tests 3 and 5).
#[test]
fn a_submixers_plugin_effect_loads_and_its_open_is_reached_by_down_and_pressed_by_enter() {
    let mut reader = on_submixer_plugin_effect();
    pick(&mut reader, TestPluginKind::Effect.name());
    wait_for_load(&mut reader);
    assert_eq!(open_availability(&reader), Some(Availability::Enabled));
    let (open, _) = open_under_plugin(&reader).expect("Open is under the Plugin field");
    let fields = plugin_column(&reader);
    let plugin = fields
        .iter()
        .find(|field| field.label == MSG_PLUGIN_LABEL)
        .and_then(UiFieldDescription::id);
    let plugin = Focus::Field(plugin.cloned().expect("the slot shows the Plugin field"));
    assert!(reader.click_place(&plugin, UiClickCount::Single), "the Plugin field is shown");
    reader.press(Key::Escape);
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(Focus::Field(open)));
    reader.press(Key::Enter);
    reader.tick();
    reader.read();
    assert!(reader.window().session.status().text.is_empty(), "nothing is refused");
}

/// The Plugin field of a plugin effect lists the plugins that may be effects, a synth its moduleinfo.json names left
/// out (acceptance test 2).
#[test]
fn the_plugin_effects_picker_lists_the_effects_and_leaves_out_a_known_synth() {
    find_test_plugins();
    let mut reader = on_plugin_effect_of_plugins_found();
    open_plugin_picker(&mut reader);
    let offered = reader.subwindow_rows();
    assert!(offered.iter().any(|row| row == TestPluginKind::Effect.name()), "{offered:?}");
    assert!(!offered.iter().any(|row| row == TestPluginKind::Synth.name()), "{offered:?}");
}

/// The test effect picked loads as one undo step: the field shows it and Open can be pressed (acceptance test 3).
#[test]
fn an_effect_picked_on_a_plugin_effect_loads_as_one_undo_step_and_open_is_ready() {
    find_test_plugins();
    let mut reader = on_plugin_effect_of_plugins_found();
    let steps = reader.window().session.document.undo_step_count();
    let name = TestPluginKind::Effect.name();
    pick(&mut reader, name);
    wait_for_load(&mut reader);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(name));
    assert_eq!(open_availability(&reader), Some(Availability::Enabled));
    assert_eq!(reader.window().session.document.undo_step_count(), steps + 1, "one undo step");
}

/// An effect built for Intel alone loads as any other: the field shows it, Open can be pressed, and the track is heard
/// through it.
#[cfg(target_arch = "aarch64")]
#[test]
fn an_effect_built_for_intel_loads_and_its_track_is_heard_through_it() {
    let folder = test_folder();
    llamatron_test_plugins::make_intel_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Written);
    find_plugins_in(vec![folder]);
    offer_installed_plugins();
    let mut reader = on_plugin_effect_of_plugins_found();
    let name = TestPluginKind::Effect.name();
    pick(&mut reader, name);
    wait_for_load(&mut reader);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(name));
    assert_eq!(open_availability(&reader), Some(Availability::Enabled));
    reader.send(choose(Command::Play));
    assert!(!loudest_bands_for(&mut reader, HEARD_AFTER).is_empty(), "the track is heard");
}

/// The Mix the slot of the Plugin field shows, as it is now; none where the page shows none.
fn slot_mix(reader: &UiDescriptionReader) -> Option<String> {
    plugin_column(reader).into_iter().find(is_mix).map(|field| field.value_text)
}

/// The key that steps the Mix down.
const STEP_DOWN: Key = Key::Character('[');

/// The test effect picked in a plugin effect's slot whose Mix was turned down loads at the Mix Plugin (VST3) starts at
/// in an empty slot, 100%, since each plugin has its own dry and wet (4334).
#[test]
fn an_effect_picked_where_the_mix_was_turned_down_loads_at_full_mix() {
    find_test_plugins();
    let full = slot_mix(&on_plugin_effect_in(EMPTY_SLOT));
    let mut reader = on_plugin_effect_of_plugins_found();
    let mix = plugin_column(&reader).into_iter().find(is_mix).and_then(|field| field.id().cloned());
    let mix = Focus::Field(mix.expect("the slot shows its Mix"));
    assert!(reader.click_place(&mix, UiClickCount::Single), "the Mix is shown");
    reader.press(STEP_DOWN);
    assert_ne!(slot_mix(&reader), full, "the Mix is turned down");
    pick(&mut reader, TestPluginKind::Effect.name());
    wait_for_load(&mut reader);
    assert_eq!(slot_mix(&reader), full);
}

/// Open on a loaded plugin effect asks for its window, where the test effect's level is set as a person turning its
/// knob would; that change is saved in the set as no undo step, the set then having unsaved changes (acceptance test
/// 5, 3955 A).
#[test]
fn a_change_in_a_plugin_effects_window_is_saved_as_no_undo_step_and_marks_the_set_unsaved() {
    find_test_plugins();
    let mut reader = on_plugin_effect_of_plugins_found();
    pick(&mut reader, TestPluginKind::Effect.name());
    wait_for_load(&mut reader);
    let steps = reader.window().session.document.undo_step_count();
    let before = reader_state(&reader);
    let (open, _) = open_under_plugin(&reader).expect("Open is under the Plugin field");
    assert!(reader.click_field_button(&open), "Open is pressed");
    let began = std::time::Instant::now();
    while reader_state(&reader) == before {
        assert!(began.elapsed() < STATE_DEADLINE, "the plugin's state was not saved");
        std::thread::sleep(TICK);
        reader.tick();
        reader.read();
    }
    let turned = synth_state(STARTING_DELAY, WINDOW_LEVEL);
    assert_eq!(reader_state(&reader), Some(turned), "the knob is saved as it was turned");
    assert_eq!(reader.window().session.document.undo_step_count(), steps, "no undo step");
    assert!(reader.window().session.document.is_dirty(), "the set has unsaved changes");
}

/// An FX slot of the tests' track, by its number, in a set's current song; none where the song has no such track.
fn slot_place(document: &Document, number: usize) -> Option<PluginEffectPlace> {
    let song = document.current_song_name();
    let track = track_named(document.song(), TEST_TRACK)?;
    let owner = SoundOwner::Instrument(InstrumentOwner { song, track }.key());
    Some(PluginEffectPlace { owner, number })
}

/// The saved state of the tests' track's first FX slot's plugin effect, as the set stores it now.
fn reader_state(reader: &UiDescriptionReader) -> Option<Vec<u8>> {
    let document = &reader.window().session.document;
    let song = document.current_song_name();
    let settings = slot_place(document, SLOT)?.settings(document.setlist(), song)?;
    settings.own(&COMPONENT_STATE).map(|block| block.to_vec())
}

/// A window on the set of a reader's, as it is now, after the plugin effect of an FX slot of the tests' track, by its
/// number, saved a state of its component, as its own window saves one, so that the effect loads from that state as
/// the set opens.
fn opened_again_with_state(
    reader: UiDescriptionReader,
    number: usize,
    component: &[u8],
) -> UiDescriptionReader {
    let mut document = reader.into_window().session.document;
    let place = slot_place(&document, number).expect("the tests' set has the tests' track");
    let state = SavedPluginState {
        plugin: TestPluginKind::Effect.name().to_string(),
        component: component.into(),
        controller: Arc::from([]),
    };
    let saved = document.change_whole_set(|scope, _| {
        place.save_plugin_state(scope.setlist, &scope.song, &state);
        Ok::<(), Refused>(())
    });
    saved.expect("the saving refuses nothing");
    let song = document.current_song_name().to_string();
    let mut opened = Document::new(document.setlist().clone(), None);
    opened.select_song(&song);
    UiDescriptionReader::of(window_on(opened))
}

/// How long the song is heard after its plugin effect has stopped.
const HEARD_AFTER: std::time::Duration = std::time::Duration::from_millis(1500);

/// A plugin effect that crashes as it plays, here the test effect at full Mix opened in its set with a level below
/// silence, silences only what passes through it: the status line names it and its track, and as the song plays the
/// Output picture of the effect's track's Instrument page shows no sound and that of another track's shows its sound
/// (acceptance test 12).
#[test]
fn a_plugin_effect_that_crashes_silences_only_its_track_and_is_named_on_the_status_line() {
    find_test_plugins();
    let mut reader = on_plugin_effect_in(EMPTY_SLOT);
    let name = TestPluginKind::Effect.name();
    pick(&mut reader, name);
    wait_for_load(&mut reader);
    let crashing = synth_state(STARTING_DELAY, CRASHING_LEVEL);
    let mut reader = opened_again_with_state(reader, EMPTY_SLOT, &crashing);
    reader.send(choose(Command::Play));
    let stopped =
        named(MSG_PLUGIN_STOPPED, &[(fill::NAME, name.into()), (fill::TRACK, TEST_TRACK.into())]);
    let began = std::time::Instant::now();
    while reader.window().session.status().text != stopped {
        let status = &reader.window().session.status().text;
        assert!(began.elapsed() < STATE_DEADLINE, "the stopped plugin is not named: {status}");
        std::thread::sleep(TICK);
        reader.tick();
    }
    assert!(!is_heard(&mut reader, TEST_TRACK), "{TEST_TRACK} is silent");
    let others: Vec<String> =
        reader.track_names().into_iter().filter(|track| track != TEST_TRACK).collect();
    assert!(others.iter().any(|track| is_heard(&mut reader, track)), "none of {others:?} is heard");
}

/// The delay the test effect reports in the tests of its delay, in samples, its level, and the most notes of the song's
/// start a test reads.
const EFFECT_DELAY: u32 = 512;
const WHOLE_LEVEL: f32 = 1.0;
const STARTING_NOTES: usize = 200;

/// How much earlier, in seconds, the tests' track's notes are sent than another track's notes of the same moment of the
/// song, as the song plays from its start, with the test effect in its FX slot after the first loaded from a state of a
/// delay.
fn sent_early_through_effect(delay: u32) -> f64 {
    let mut reader = on_plugin_effect_in(EMPTY_SLOT);
    pick(&mut reader, TestPluginKind::Effect.name());
    wait_for_load(&mut reader);
    let mut reader = opened_again_with_state(reader, EMPTY_SLOT, &synth_state(delay, WHOLE_LEVEL));
    wait_for_effect_load(&mut reader);
    reader.send(choose(Command::Play));
    let began = std::time::Instant::now();
    loop {
        if let Some(early) = earliness_of_test_track(&reader) {
            return early;
        }
        assert!(began.elapsed() < STATE_DEADLINE, "the tracks' notes are sent");
        std::thread::sleep(TICK);
        reader.tick();
    }
}

/// The window ticked, as between inputs, until the plugin effect of the tests' track's slot after the first has
/// loaded.
fn wait_for_effect_load(reader: &mut UiDescriptionReader) {
    let document = &reader.window().session.document;
    let slot = slot_place(document, EMPTY_SLOT).expect("the tests' set has the tests' track");
    let place = slot.plugin_place(document.setlist(), document.current_song_name());
    let place = place.expect("the slot has a plugin effect");
    let began = std::time::Instant::now();
    while !reader.window().session.playback.is_plugin_loaded(place) {
        assert!(began.elapsed() < STATE_DEADLINE, "the plugin effect loads");
        std::thread::sleep(TICK);
        reader.tick();
    }
}

/// How much earlier, in seconds, the song's engine was sent a note of the tests' track than a note of another track at
/// the same moment of the song, among the notes of the song's start; none until such a pair has been sent.
fn earliness_of_test_track(reader: &UiDescriptionReader) -> Option<f64> {
    let document = &reader.window().session.document;
    let own = track_named(document.song(), TEST_TRACK)?;
    let sent = reader.window().session.playback.transport().sent_events();
    let note_on = i64::from(NOTE_ON);
    let notes = sent.iter().filter(|event| event.kind == note_on && event.value > 0);
    let notes: Vec<&TimelineEvent> = notes.take(STARTING_NOTES).collect();
    let (own_notes, other_notes): (Vec<&TimelineEvent>, Vec<&TimelineEvent>) =
        notes.into_iter().partition(|event| event.tag.track == own);
    own_notes.iter().find_map(|note| {
        let other = other_notes.iter().find(|other| other.whole == note.whole)?;
        Some(other.seconds - note.seconds)
    })
}

/// A track whose sound passes through a loaded plugin effect is sent its notes early, live, so that it is heard in
/// time with the other tracks: by the one span a live plugin's sound comes later where the effect reports no delay,
/// and by more where it reports a delay (acceptance test 9, 3933 A).
#[test]
fn a_tracks_notes_through_a_plugin_effect_are_sent_early_by_its_delay_and_a_span() {
    find_test_plugins();
    let by_span = sent_early_through_effect(STARTING_DELAY);
    let by_delay_and_span = sent_early_through_effect(EFFECT_DELAY);
    assert!(by_span > 0.0, "a span early: {by_span}");
    assert!(by_delay_and_span > by_span, "{by_delay_and_span} against {by_span}");
}

/// Whether a track is heard on the Output picture of its Instrument page as the song plays, Arrange shown again after.
fn is_heard(reader: &mut UiDescriptionReader, track: &str) -> bool {
    assert!(reader.open_instrument(track), "{track}'s Instrument page opens");
    let is_heard = !loudest_bands_for(reader, HEARD_AFTER).is_empty();
    reader.press(Key::Escape);
    is_heard
}

/// Whether some events sound a note.
fn has_note(sent: &[TimelineEvent]) -> bool {
    let note_on = i64::from(NOTE_ON);
    sent.iter().any(|event| event.kind == note_on && event.value > 0)
}

/// Listen on a built-in track whose FX slot plays a plugin effect that has loaded plays its notes in the song's
/// engine, which plays the effect, and none in Listen's own, so that Listen hears the effect as the song does (4271).
#[test]
fn listen_on_a_track_through_a_plugin_effect_plays_its_notes_in_the_songs_engine() {
    find_test_plugins();
    let mut reader = on_plugin_effect_of_plugins_found();
    pick(&mut reader, TestPluginKind::Effect.name());
    wait_for_load(&mut reader);
    reader.click_button(KeyRegion::PageButtons, Command::Listen);
    let began = std::time::Instant::now();
    while !has_note(reader.window().session.playback.transport().sent_events()) {
        assert!(began.elapsed() < STATE_DEADLINE, "Listen's notes reach the song's engine");
        std::thread::sleep(TICK);
        reader.tick();
    }
    let listened = reader.window().session.playback.preview().sent_events();
    assert!(!has_note(listened), "Listen's own engine sounds none of them");
    reader.click_button(KeyRegion::PageButtons, Command::Stop);
}

/// A track of the built-in synth with the test effect loaded in FX 2 is heard on the Output picture of its Instrument
/// page with Listen, and as the song plays.
#[test]
fn a_built_in_track_through_a_loaded_plugin_effect_is_heard_on_listen_and_as_the_song_plays() {
    find_test_plugins();
    let mut reader = on_plugin_effect_in(EMPTY_SLOT);
    pick(&mut reader, TestPluginKind::Effect.name());
    wait_for_load(&mut reader);
    reader.click_button(KeyRegion::PageButtons, Command::Listen);
    assert!(!loudest_bands_for(&mut reader, HEARD_AFTER).is_empty(), "Listen is heard");
    reader.click_button(KeyRegion::PageButtons, Command::Stop);
    reader.send(choose(Command::Play));
    assert!(!loudest_bands_for(&mut reader, HEARD_AFTER).is_empty(), "the song is heard");
}

/// A synth picked on a plugin effect is refused on the status line once its process answers, the slot and the undo
/// history as they were (acceptance test 4, 4149 A).
#[test]
fn a_synth_picked_on_a_plugin_effect_is_refused_on_the_status_line_and_changes_nothing() {
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Absent);
    find_plugins_in(vec![folder]);
    offer_installed_plugins();
    let mut reader = on_plugin_effect_of_plugins_found();
    let steps = reader.window().session.document.undo_step_count();
    let name = TestPluginKind::Synth.name();
    pick(&mut reader, name);
    wait_for_load(&mut reader);
    let refused = named(MSG_PLUGIN_IS_A_SYNTH, &[(fill::NAME, name.into())]);
    assert_eq!(reader.window().session.status().text, refused);
    assert_eq!(reader.value(MSG_PLUGIN_LABEL), Some(MSG_NONE_SHOWN));
    assert_eq!(reader.window().session.document.undo_step_count(), steps, "no undo step");
}
