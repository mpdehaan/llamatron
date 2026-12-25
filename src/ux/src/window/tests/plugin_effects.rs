// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plugin effect in an FX slot of a track's Instrument page and of a submixer's page, as a person meets it, the test
//! plugins found in place of the computer's: Plugin (VST3) offered among the effects, its Plugin field listing the
//! plugins that may be effects with Open in the slot under it, an effect picked loading as one undo step with Open then
//! ready, a change in its own window saved as no undo step, and a synth picked refused on the status line, nothing
//! changed.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::found::track_named;
use llamatron_midi::NOTE_ON;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::plugin_effects::PluginEffectPlace;
use llamatron_playback::plugins::{find_plugins_in, offer_installed_plugins};
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::{MSG_PLUGIN_ENGINE, MSG_PLUGIN_LABEL};
use llamatron_strings::marks::MSG_NONE_SHOWN;
use llamatron_strings::messages::MSG_PLUGIN_IS_A_SYNTH;
use llamatron_strings::{fill, named};
use llamatron_synthesis::plugins::COMPONENT_STATE;
use llamatron_test_plugins::{make_bundle, test_folder, ModuleInfo, TestPluginKind};

use super::effect_slots::choose_effect;
use super::plugin_tracks::{find_test_plugins, open_plugin_picker, pick, wait_for_load};
use crate::description::details::{UiFieldControl, UiFieldDescription};
use crate::testing::constants::TEST_TRACK;
use crate::testing::live_pages::on_first_mixer;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The FX slot the tests choose Plugin (VST3) in.
const SLOT: usize = 1;
/// How long a change in a plugin's own window may take to reach the set, and how often the window is ticked meanwhile.
const STATE_DEADLINE: std::time::Duration = std::time::Duration::from_secs(10);
const TICK: std::time::Duration = std::time::Duration::from_millis(5);

/// The tests' track's Instrument page with Plugin (VST3) chosen in its first FX slot, among the plugins found already.
fn on_plugin_effect_of_plugins_found() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    choose_effect(&mut reader, SLOT, MSG_PLUGIN_ENGINE);
    reader
}

/// The first submixer's page with Plugin (VST3) chosen in its first FX slot, the test plugins found.
fn on_submixer_plugin_effect() -> UiDescriptionReader {
    find_test_plugins();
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
fn open_availability(reader: &UiDescriptionReader) -> Option<Availability> {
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
    assert_eq!(reader.window().session.document.undo_step_count(), steps, "no undo step");
    assert!(reader.window().session.document.is_dirty(), "the set has unsaved changes");
}

/// The saved state of the tests' track's first FX slot's plugin effect, as the set stores it now.
fn reader_state(reader: &UiDescriptionReader) -> Option<Vec<u8>> {
    let document = &reader.window().session.document;
    let song = document.current_song_name();
    let track = track_named(document.song(), TEST_TRACK)?;
    let owner = SoundOwner::Instrument(InstrumentOwner { song, track }.key());
    let place = PluginEffectPlace { owner, number: SLOT };
    let settings = place.settings(document.setlist(), song)?;
    settings.own(&COMPONENT_STATE).map(|block| block.to_vec())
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
