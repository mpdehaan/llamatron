// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the instrument page.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentKind, InstrumentRole, InstrumentWords, ScaleWords, SetSectionWords,
    SongWords, TrackWords,
};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_music_theory::constants::scales::ScaleTypeWords;
use llamatron_screen_reader::reader::{press, Screen};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, OSCILLATORS};
use llamatron_synthesis::effects::{self, REGISTRY};
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::sound::settings::GLIDES;
use llamatron_synthesis::synth::sound::{offered_types, sorted_by_name, NOT_A_NAME, VOICE_PARTS};

use super::lfos::modulator_types;
use super::wiring::Write;
use super::*;
use crate::constants::spec::SONG;
use crate::document::Document;
use crate::fields::field::Edit;
use crate::fields::field_page::FieldPage;
use crate::fields::handlers::EditOutcome;
use crate::fields::tab_box::FieldTab;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::testing::sets::read_set;
use crate::testing::test_names;
use crate::testing::test_names::LEAD;

pub(super) fn edit_field(
    _editor: &InstrumentEditor,
    app: &mut App,
    write: Write,
    edit: Edit,
) -> EditOutcome {
    let field = field_writing(app, write).expect("the field");
    let handled = field.handle(app, edit);
    let Some(handled) = handled else {
        panic!("the field answers the edit");
    };
    handled
}

pub(super) fn field_writing(app: &App, write: Write) -> Option<Field> {
    let editor = InstrumentEditor { name: fish_key() };
    let (_, wiring) = editor.built(app);
    wiring.connected.into_iter().find(|(found, _)| *found == write).map(|(_, field)| field)
}

/// The fish's field of a full label, on whichever tab draws it.
pub(super) fn field_labeled(app: &App, label: &str) -> Option<Field> {
    let editor = InstrumentEditor { name: fish_key() };
    let (nodes, _) = editor.built(app);
    let tabs = nodes.into_iter().flat_map(|node| match node {
        Node::TabBox(tab_box) => tab_box.tabs,
        Node::Field(_) => Vec::new(),
    });
    let fields = tabs.flat_map(|tab| {
        let columns = tab.columns.into_iter().flat_map(|column| column.fields);
        tab.top.into_iter().chain(columns).collect::<Vec<Field>>()
    });
    fields.into_iter().find(|field| field.label == label)
}

/// Edits the fish's field of a full label, as a key does.
pub(super) fn edit_labeled(app: &mut App, label: &str, edit: Edit) {
    let field = field_labeled(app, label).expect("the field");
    assert!(field.handle(app, edit).is_some(), "the field answers the edit");
}

pub(super) fn map(pairs: &[(&str, Data)]) -> Data {
    Data::Map(pairs.iter().map(|(key, value)| (Data::text(key), value.clone())).collect())
}

/// A sound of a type of oscillators and more settings.
pub(super) fn sound_of(oscillators: &str, more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(OSCILLATORS, map(&[(spec::TYPE, Data::text(oscillators))]))];
    pairs.extend(more.iter().cloned());
    map(&pairs)
}

pub(super) fn built_in_fish(sound: Data) -> Data {
    map(&[
        (FileLayout::NAME, Data::text(test_names::FISH)),
        (InstrumentWords::KIND, Data::text(InstrumentKind::BUILT_IN)),
        (InstrumentWords::ROLE, Data::text(InstrumentRole::NORMAL)),
        (InstrumentWords::SOUND, sound),
    ])
}

pub(super) fn instrument_of(data: &Data) -> Instrument {
    Instrument::from_data(data).expect("the scenario's instrument is valid")
}

pub(super) fn fish_key() -> String {
    let held = InstrumentOwner { song: SONG, track: test_names::FISH };
    held.key()
}

pub(super) fn engine_app(instrument: Data) -> App {
    track_app(instrument, &[])
}

/// The fish's set, its track holding an instrument and more of the track's settings.
pub(super) fn track_app(instrument: Data, more: &[(&str, Data)]) -> App {
    let (scale, root) = ("C Major", "C");
    let named_map = |name: &str, more: &[(&str, Data)]| {
        let mut pairs = vec![(FileLayout::NAME, Data::text(name))];
        pairs.extend(more.iter().cloned());
        map(&pairs)
    };
    let mut settings = vec![(TrackWords::INSTRUMENT, instrument)];
    settings.extend(more.iter().cloned());
    let track = named_map(test_names::FISH, &settings);
    let set = map(&[
        (
            SetSectionWords::SCALES,
            Data::List(vec![named_map(
                scale,
                &[
                    (ScaleWords::ROOT, Data::text(root)),
                    (ScaleWords::TYPE, Data::text(ScaleTypeWords::MAJOR)),
                ],
            )]),
        ),
        (
            SetSectionWords::SONGS,
            Data::List(vec![named_map(
                SONG,
                &[
                    (SongWords::SCALE, Data::text(scale)),
                    (SetSectionWords::TRACKS, Data::List(vec![track])),
                    (SetSectionWords::SCENES, Data::List(vec![named_map(test_names::ONE, &[])])),
                ],
            )]),
        ),
    ]);
    let setlist = Setlist::read_data(set).expect("the scenario's set is valid");
    App::new(Document::new(setlist, None))
}

pub(super) fn fish(more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(FileLayout::NAME, Data::text(test_names::FISH))];
    pairs.extend(more.iter().cloned());
    map(&pairs)
}

pub(super) fn engine_tabs(app: &App) -> (Vec<String>, Vec<Field>) {
    let editor = InstrumentEditor { name: fish_key() };
    let (nodes, _) = editor.built(app);
    let tabs = nodes
        .iter()
        .find_map(|node| match node {
            Node::TabBox(tab_box) => Some(tab_box.tabs.clone()),
            Node::Field(_) => None,
        })
        .expect("a tab box");
    let labels_shown = tabs.iter().map(|tab| tab.label.clone()).collect();
    let settings = tabs
        .iter()
        .find(|tab| tab.label == synths::MSG_INSTRUMENT_SETTINGS_TAB)
        .expect("a Settings tab");
    let engines_own = settings.columns.last().expect("the Engine's column");
    (labels_shown, engines_own.fields.clone())
}

pub(super) fn labels_of(fields: &[Field]) -> Vec<&str> {
    fields.iter().map(|field| field.label.as_str()).collect()
}

pub(super) fn tab_named(app: &App, label: &str) -> FieldTab {
    let editor = InstrumentEditor { name: fish_key() };
    let (nodes, _) = editor.built(app);
    nodes
        .iter()
        .find_map(|node| match node {
            Node::TabBox(tab_box) => tab_box.tabs.iter().find(|tab| tab.label == label).cloned(),
            Node::Field(_) => None,
        })
        .expect("the tab")
}

#[test]
fn every_list_of_types_is_by_name_after_what_is_not_a_name() {
    let mut lists: Vec<Vec<(&str, String)>> =
        VOICE_PARTS.iter().map(|part| sorted_by_name(offered_types(part))).collect();
    lists.push(modulator_types());
    lists.push(sorted_by_name(effects::offered()));
    for types in lists {
        let names: Vec<String> = types.into_iter().map(|(_, name)| name).collect();
        let keys = names.iter().map(|name| (!name.starts_with(NOT_A_NAME), name.to_lowercase()));
        assert!(keys.is_sorted(), "{names:?}");
    }
}

#[test]
fn no_field_shows_an_unfilled_placeholder() {
    let unfilled = '{';
    let taken = |name: &&str| oscillators::is_taken(name, TrackType::Normal.takes());
    let engines = oscillators::REGISTRY.iter().map(|entry| entry.name).filter(taken);
    let pairs = engines.flat_map(|engine| REGISTRY.iter().map(move |entry| (engine, entry.name)));
    for (engine, effect) in pairs {
        let effects = Data::List(vec![map(&[(EFFECT, Data::text(effect))])]);
        let app = engine_app(built_in_fish(sound_of(engine, &[(EFFECTS, effects)])));
        let editor = InstrumentEditor { name: fish_key() };
        let (nodes, _) = editor.built(&app);
        let tab_box = nodes
            .iter()
            .find_map(|node| match node {
                Node::TabBox(tab_box) => Some(tab_box),
                Node::Field(_) => None,
            })
            .expect("a tab box");
        for tab in &tab_box.tabs {
            let drawn = tab
                .columns
                .iter()
                .flat_map(|column| column.fields.iter())
                .flat_map(|field| [field.display_label(), field.value().to_string()]);
            for text in drawn {
                assert!(!text.contains(unfilled), "{engine} with {effect}, {}: {text}", tab.label);
            }
        }
    }
}

#[test]
fn a_listen_in_the_preview_pattern_belongs_to_the_instruments_page() {
    let app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let mut tracker = Tracker::new(app.document);
    let editor = InstrumentEditor { name: fish_key() };
    tracker.app.show_page(Box::new(FieldPage::new(editor)));
    tracker.process_requests();
    let on_the_instrument = tracker.listen_depth();
    assert_eq!(on_the_instrument, tracker.depth());
    press(&mut tracker, &Keys::PREVIEW_PATTERN);
    assert_eq!(tracker.depth(), on_the_instrument + 1);
    assert_eq!(tracker.listen_depth(), on_the_instrument);
    press(&mut tracker, &Keys::BACK);
    assert_eq!(tracker.depth(), on_the_instrument);
}

#[test]
fn a_typed_time_is_taken_as_typed_and_a_step_by_its_stride() {
    use llamatron_core::editing::described::HasSettings;
    use llamatron_core::editing::edited::SavedObject;
    use llamatron_screen_reader::reader::{go_down_to, press, turn_to_tab};
    use llamatron_synthesis::synth::envelopes::adsr::AdsrEnvelope;
    use llamatron_synthesis::synth::envelopes::text::MSG_RELEASE;
    use llamatron_synthesis::synth::envelopes::RELEASE;

    use super::reset_tests::{on_a_synth, sound};
    use crate::keybindings::ValueField;
    use crate::keys::constants::keys;

    let mut tracker = on_a_synth();
    turn_to_tab(&mut tracker, keys::PAGEDOWN, synths::MSG_ENVELOPES_TAB);
    go_down_to(&mut tracker, MSG_RELEASE);
    let release =
        |tracker: &Tracker| AdsrEnvelope::from_data(&sound(tracker).part(spec::ENV1)).get(&RELEASE);
    let type_in = |tracker: &mut Tracker, milliseconds: i64| {
        let shown = release(tracker).to_string();
        press(tracker, &ValueField::ENTER);
        for _ in shown.chars() {
            tracker.press(keys::BACKSPACE);
        }
        for digit in milliseconds.to_string().chars() {
            tracker.press(&digit.to_string());
        }
        tracker.press(keys::ENTER);
    };
    let (typed, held, stepped) = (5, 200, 210);
    type_in(&mut tracker, typed);
    assert_eq!(release(&tracker), typed, "typed, it is taken as typed");
    type_in(&mut tracker, held);
    press(&mut tracker, &ValueField::MORE);
    assert_eq!(release(&tracker), stepped, "] steps it by its stride");
}

#[test]
fn an_instrument_a_track_holds_is_edited_inside_the_track() {
    use llamatron_core::editing::described::HasSettings as _;

    use crate::fields::settings_target::SettingsTarget as _;

    let set = read_set("playing/a_synth_used_by_two_tracks.yml");
    let mut tracker = Tracker::new(Document::new(set, None));
    let lead = InstrumentOwner { song: SONG, track: LEAD };
    let editor = InstrumentEditor { name: lead.key() };
    tracker.app.show_page(Box::new(FieldPage::new(editor.clone())));
    tracker.process_requests();
    let screen = Screen::of(&tracker);
    assert!(screen.shows(LEAD));
    let sound = editor.sound_ref(&tracker.app).expect("the lead's sound");
    sound.write(&mut tracker.app, GLIDES.id(), Some(Data::Bool(true)));
    let _setlist = tracker.app.document.setlist();
    let song = tracker.app.document.song();
    for (track, glides) in [(LEAD, true), ("echo track", true), ("other track", false)] {
        let held = song.track_instrument(track).expect("a synth");
        assert_eq!(Sound::of(held).synth().get(&GLIDES), glides, "{track}");
    }
    press(&mut tracker, &Keys::PREVIEW_PATTERN);
    let held = tracker.app.document.setlist().instrument(&lead.key());
    assert!(held.and_then(Instrument::preview).is_some());
}
