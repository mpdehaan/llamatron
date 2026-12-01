// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The instrument page's tests.

use llamatron_backend::parts::{Condition, Layout, LayoutItem};
use llamatron_names::file_format::{
    FileLayout, InstrumentKind, InstrumentRole, InstrumentSetting, ScaleKind, ScaleSetting,
    Section, SongSetting, TrackSetting,
};

use super::matrix::{MatrixOffers, SourceCell};
use super::*;
use crate::pages::field_page::FieldPage;
use crate::pages::set::instruments_page::plays_through;
use crate::testing::screen_reader::{move_cursor_to, Screen};

/// Do what an edit of the field of an id does, as the settings page does it: the edit handed to the field's own
/// handlers.
fn edit_field(editor: &InstrumentEditor, app: &mut App, id: usize, edit: Edit) {
    let nodes = editor.form(app);
    let field = crate::pages::arrange::arrange_tabs::field_of(&nodes, id).expect("the field");
    let handled = field.handlers.handle(app, &field.kind, edit);
    assert!(handled.is_ok(), "the field answers the edit");
}

/// A map of settings, built as data.
fn map(pairs: &[(&str, Data)]) -> Data {
    Data::Map(
        pairs
            .iter()
            .map(|(key, value)| (Data::text(key), value.clone()))
            .collect(),
    )
}

/// A sound of an engine with more of its settings.
fn sound_of(engine: &str, more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(spec::ENGINE, Data::text(engine))];
    pairs.extend(more.iter().cloned());
    map(&pairs)
}

/// A built-in instrument, made up for a test, called fish, playing a sound.
fn built_in_fish(sound: Data) -> Data {
    map(&[
        (FileLayout::NAME, Data::text(spec::FISH)),
        (
            InstrumentSetting::KIND,
            Data::text(InstrumentKind::BUILT_IN),
        ),
        (InstrumentSetting::ROLE, Data::text(InstrumentRole::NORMAL)),
        (InstrumentSetting::SOUND, sound),
    ])
}

/// The instrument data describes.
fn instrument_of(data: &Data) -> Instrument {
    Instrument::from_data(data).expect("the scenario's instrument is valid")
}

/// What the Mod Matrix offers an instrument of an engine, its Modulators slots as given.
fn matrix_offers(engine: &str, slots: &[Data]) -> MatrixOffers {
    let more = [(spec::LFOS, Data::List(slots.to_vec()))];
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(engine, &more))));
    MatrixOffers::of(&sound)
}

/// A built-in instrument on a ladder filter at a cutoff in hertz.
fn ladder_at(cutoff: i64) -> Instrument {
    let filter = map(&[
        (spec::TYPE, Data::text(spec::LADDER)),
        (spec::CUTOFF, Data::Whole(cutoff.into())),
    ]);
    instrument_of(&built_in_fish(sound_of(
        spec::BASIC,
        &[(spec::FILTER, filter)],
    )))
}

/// The cutoff is a frequency, so its field shows hertz, never a percent.
#[test]
fn a_filter_cutoff_shows_in_hertz() {
    let cutoff = 1200;
    let sound = Sound::of(&ladder_at(cutoff));
    let mut ids = Ids {
        last: 0,
        writes: Vec::new(),
    };
    let cutoff_label = part_label(
        spec::FILTER,
        llamatron_backend::parts::synth::filters::texts::MSG_CUTOFF,
    );
    let fields = InstrumentEditor::setting_fields(&sound, spec::FILTER, &mut ids);
    let field = fields
        .into_iter()
        .find(|field| field.label == cutoff_label)
        .expect("the Ladder shows its Cutoff");
    let hertz = named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, cutoff.into())]);
    assert!(field.value().ends_with(&hertz), "{}", field.value());
}

/// A lane's Source set to MIDI CC, chosen or stepped to, reads CC 74 and opens nothing; a row under the lane holds the
/// CC's number in the Source column, "CC 74", where a number typed is the CC read and Bksp gives 74 back.
#[test]
fn a_midi_cc_source_holds_its_number_on_the_row_under_its_lane() {
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])), Played::ByNoTrack);
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let lane = 1;
    let source = Write::Item(spec::MATRIX, lane, spec::SOURCE);
    let number_cell = Write::Item(spec::MATRIX, lane, spec::SOURCE_CC);
    let source_read = |app: &App| {
        let editor = InstrumentEditor {
            name: spec::FISH.to_string(),
        };
        let sound = Sound::of(editor.instrument(app).expect(spec::FISH));
        text(&sound.matrix_setting(lane, spec::SOURCE))
    };
    let cell_shown = |app: &App, write: Write| {
        let editor = InstrumentEditor {
            name: spec::FISH.to_string(),
        };
        let (nodes, ids) = editor.built(app);
        ids.writes
            .iter()
            .find(|(_, found)| *found == write)
            .and_then(|(id, _)| field_at(&nodes, *id))
            .map(|cell| cell.value().to_string())
    };
    let first = format!("{CONTROL_PREFIX}{DEFAULT_CC}");
    let source_cell = id_of(&app, source);
    edit_field(
        &editor,
        &mut app,
        source_cell,
        Edit::Choice(words::MIDI_CC.to_string()),
    );
    assert_eq!(source_read(&app), first);
    assert!(app.asking.is_none(), "nothing asked");
    assert_eq!(
        cell_shown(&app, number_cell),
        Some(InstrumentEditor::cc_shown(DEFAULT_CC))
    );
    let typed = 20;
    let number_id = id_of(&app, number_cell);
    edit_field(&editor, &mut app, number_id, Edit::Number(typed));
    assert_eq!(source_read(&app), format!("{CONTROL_PREFIX}{typed}"));
    edit_field(&editor, &mut app, number_id, Edit::Clear);
    assert_eq!(source_read(&app), first);
    let (nodes, _) = editor.built(&app);
    let cleared = field_at(&nodes, id_of(&app, source)).expect("the Source cell");
    let FieldKind::Choice(choice) = &cleared.kind else {
        panic!("the Source cell is a choice");
    };
    let choices = &choice.choices;
    // The last entry is MIDI CC; the one before it, the last source.
    let before_midi_cc = 2;
    let last_source = choices[choices.len() - before_midi_cc].clone();
    edit_field(&editor, &mut app, source_cell, Edit::Choice(last_source));
    let (nodes, _) = editor.built(&app);
    let on_last = field_at(&nodes, id_of(&app, source)).expect("the Source cell");
    assert!(cell_shown(&app, number_cell).is_none(), "no CC row");
    edit_field(&editor, &mut app, source_cell, on_last.adjusted(1));
    assert_eq!(
        source_read(&app),
        first,
        "] steps onto InstrumentKind::MIDI CC"
    );
    assert!(app.asking.is_none(), "stepping opens nothing");
}

/// The Filter field, a note's own or one shared, shows only on an instrument of more than one voice.
#[test]
fn the_filter_sharing_shows_only_with_more_than_one_voice() {
    let shows = |voices: i64| {
        let instrument = instrument_of(&built_in_fish(sound_of(
            spec::BASIC,
            &[(spec::VOICES, Data::Whole(voices.into()))],
        )));
        let sound = Sound::of(&instrument);
        let mut ids = Ids {
            last: 0,
            writes: Vec::new(),
        };
        InstrumentEditor::voice_fields(&sound, &mut ids)
            .iter()
            .any(|field| field.label == synths::MSG_FILTER_SHARING_LABEL)
    };
    let (one, several) = (1, 4);
    assert!(!shows(one));
    assert!(shows(several));
}

/// MultiTap shows Sync, a row of time and level for each of its four taps, then Feedback, Tone and its own Mix of 35%;
/// a falling figure untouched, the taps on 1/8, 1/4, 1/4d and 1/2. With Sync off each tap's time is in milliseconds.
#[test]
fn multitap_shows_its_taps_as_rows_of_switch_time_and_level() {
    let fields_of = |more: &[(&str, Data)]| {
        let mut effect = vec![(
            spec::EFFECT,
            Data::text(llamatron_backend::parts::effects::multitap::names::NAME),
        )];
        effect.extend(more.iter().cloned());
        let instrument = instrument_of(&built_in_fish(sound_of(
            spec::BASIC,
            &[(spec::EFFECTS, Data::List(vec![map(&effect)]))],
        )));
        let mut ids = Ids {
            last: 0,
            writes: Vec::new(),
        };
        InstrumentEditor::effects_tab(&Sound::of(&instrument), &mut ids).columns[0]
            .fields
            .clone()
    };
    let synced = fields_of(&[]);
    let (first_tap_level, mix_percent) = (70, 35);
    let numbered = |label: &str| named(label, &[(fill::NUMBER, 1.into())]);
    let tapped = |label: &str, tap: usize| {
        named(label, &[(fill::NUMBER, 1.into()), (fill::TAP, tap.into())])
    };
    let taps: Vec<&Field> = synced.iter().filter(|field| field.is_cells()).collect();
    let (tap_count, time_cell) = (4, 2);
    assert_eq!(taps.len(), tap_count);
    let times: Vec<String> = taps
        .iter()
        .map(|tap| tap.cells[1].value().trim_end().to_string())
        .collect();
    assert_eq!(times, ["1/8", "1/4", "1/4d", "1/2"]);
    assert!(taps
        .iter()
        .all(|tap| tap.cells[0].is_toggle() && tap.cells[0].value() == marks::MSG_TOGGLE_ON));
    assert!(taps[0].cells[time_cell].value().ends_with(&named(
        synths::MSG_SOUND_PERCENT_SHOWN,
        &[(fill::NUMBER, first_tap_level.into())]
    )));
    assert_eq!(
        taps[0].label,
        tapped(
            llamatron_backend::parts::effects::multitap::texts::MSG_EFFECT_TAP_LABEL,
            1
        )
    );
    let mix = synced.last().expect("a Mix last");
    assert_eq!(
        mix.label,
        numbered(llamatron_backend::parts::effects::texts::MSG_EFFECT_MIX_LABEL)
    );
    assert!(
        mix.value().ends_with(&named(
            synths::MSG_SOUND_PERCENT_SHOWN,
            &[(fill::NUMBER, mix_percent.into())]
        )),
        "{}",
        mix.value()
    );
    let free = fields_of(&[(spec::SYNC, Data::Bool(false))]);
    let first_tap_milliseconds = 250;
    let first = free
        .iter()
        .find(|field| field.is_cells())
        .expect("a tap row");
    assert_eq!(
        first.cells[1].value().trim_end(),
        named(
            synths::MSG_MILLISECONDS_SHOWN,
            &[(fill::NUMBER, first_tap_milliseconds.into())]
        )
    );
    let second_off = fields_of(&[(
        llamatron_backend::parts::effects::multitap::names::TAP2_ON,
        Data::Bool(false),
    )]);
    let switches: Vec<bool> = second_off
        .iter()
        .filter(|field| field.is_cells())
        .map(|tap| tap.cells[0].value() == marks::MSG_TOGGLE_ON)
        .collect();
    assert_eq!(switches, [true, false, true, true]);
}

/// A set of one song with the instrument given, called fish, and a track called bass playing it or not.
/// Whether a track of the test's song plays the instrument.
#[derive(Clone, Copy, PartialEq)]
enum Played {
    ByATrack,
    ByNoTrack,
}

fn engine_app(instrument: Data, played: Played) -> App {
    let (scale, root) = ("C Major", "C");
    let named_map = |name: &str, more: &[(&str, Data)]| {
        let mut pairs = vec![(FileLayout::NAME, Data::text(name))];
        pairs.extend(more.iter().cloned());
        map(&pairs)
    };
    let track = if played == Played::ByATrack {
        named_map(
            llamatron_backend::parts::effects::bax::names::BASS,
            &[(TrackSetting::INSTRUMENT, Data::text(spec::FISH))],
        )
    } else {
        named_map(llamatron_backend::parts::effects::bax::names::BASS, &[])
    };
    let set = map(&[
        (
            Section::SCALES,
            Data::List(vec![named_map(
                scale,
                &[
                    (ScaleSetting::ROOT, Data::text(root)),
                    (ScaleSetting::TYPE, Data::text(ScaleKind::MAJOR)),
                ],
            )]),
        ),
        (Section::INSTRUMENTS, Data::List(vec![instrument])),
        (
            Section::SONGS,
            Data::List(vec![named_map(
                spec::SONG,
                &[
                    (SongSetting::SCALE, Data::text(scale)),
                    (Section::TRACKS, Data::List(vec![track])),
                    (
                        Section::SCENES,
                        Data::List(vec![named_map(words::ONE, &[])]),
                    ),
                ],
            )]),
        ),
    ]);
    let setlist = llamatron_model::objects::setlist::Setlist::read_data(set)
        .expect("the scenario's set is valid");
    App::new(crate::document::Document::new(setlist, None))
}

/// An instrument called fish with the settings given.
fn fish(more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(FileLayout::NAME, Data::text(spec::FISH))];
    pairs.extend(more.iter().cloned());
    map(&pairs)
}

/// The tabs of the Instrument page of fish, by their labels, and the Engine tab's fields under its Engine and Percussion.
fn engine_tabs(app: &App) -> (Vec<String>, Vec<Field>) {
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let (nodes, _) = editor.built(app);
    let tabs = nodes
        .iter()
        .find_map(|node| match node {
            Node::TabBox(tab_box) => Some(tab_box.tabs.clone()),
            Node::Field(_) => None,
        })
        .expect("a tab box");
    let labels_shown = tabs.iter().map(|tab| tab.label.clone()).collect();
    let engine = tabs
        .iter()
        .find(|tab| tab.label == synths::MSG_ENGINE_TAB)
        .expect("an Engine tab");
    (labels_shown, engine.columns[0].fields.clone())
}

/// A tab of an instrument's page, by its label.
fn tab_named(app: &App, label: &str) -> Tab {
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let (nodes, _) = editor.built(app);
    nodes
        .iter()
        .find_map(|node| match node {
            Node::TabBox(tab_box) => tab_box.tabs.iter().find(|tab| tab.label == label).cloned(),
            Node::Field(_) => None,
        })
        .expect("the tab")
}

/// The Voices field a sound's Oscillators tab shows over its oscillators, if any.
fn voices_shown(sound: Data) -> Option<Field> {
    let app = engine_app(built_in_fish(sound), Played::ByNoTrack);
    let tab = tab_named(&app, synths::MSG_OSCILLATORS_TAB);
    tab.top
        .into_iter()
        .find(|field| field.label == synths::MSG_VOICES_LABEL)
}

/// A sound whose engine is Basic and whose oscillators are of a Type.
fn oscillators_of(kind: &str, more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(spec::OSCILLATORS, map(&[(spec::TYPE, Data::text(kind))]))];
    pairs.extend(more.iter().cloned());
    sound_of(spec::BASIC, &pairs)
}

/// Voices stands over the oscillators of every Type but a drum's, and plays as the Type does unless set: one voice
/// for the monosynths' oscillators, Asheville, SID, Pocket and Oh3's, even where the sound's engine is Basic's,
/// several for Basic's; and a drum, MechaDrum, keeps its Oscillators tab and shows no Voices.
#[test]
fn voices_stand_with_the_oscillators_and_play_as_their_type_does() {
    let monosynths = [spec::ASHEVILLE, spec::SID, spec::POCKET, spec::ACID];
    let one = 1.to_string();
    for kind in monosynths {
        let shown = voices_shown(oscillators_of(kind, &[])).expect("Voices over the oscillators");
        assert_eq!(shown.value(), one, "{kind} plays one voice");
        let played = Sound::of(&instrument_of(&built_in_fish(oscillators_of(kind, &[]))));
        assert_eq!(
            played.value(spec::VOICES),
            Data::Whole(1),
            "{kind} is sent as one voice"
        );
    }
    let basic =
        voices_shown(oscillators_of(spec::BASIC, &[])).expect("Voices over Basic's oscillators");
    assert_ne!(basic.value(), one, "Basic plays several voices");
    assert!(
        voices_shown(oscillators_of(spec::DRUM, &[])).is_none(),
        "a drum shows no Voices"
    );
}

/// Choosing a Type of oscillators brings Voices back to the Type's own, however many the sound was set to, and
/// Voices can then be raised again.
#[test]
fn a_new_type_of_oscillators_plays_its_own_voices() {
    let raised = Data::Whole(MAX_VOICES.into());
    let sound = Sound::of(&instrument_of(&built_in_fish(oscillators_of(
        spec::BASIC,
        &[(spec::VOICES, raised.clone())],
    ))));
    let asheville = sound.with_part_type(spec::OSCILLATORS, spec::ASHEVILLE);
    let mono = Sound::of(&instrument_of(&built_in_fish(asheville)));
    assert_eq!(mono.value(spec::VOICES), Data::Whole(1));
    let raised_again = Sound::of(&instrument_of(&built_in_fish(
        mono.with_value(spec::VOICES, raised.clone()),
    )));
    assert_eq!(raised_again.value(spec::VOICES), raised);
}

fn labels_of(fields: &[Field]) -> Vec<&str> {
    fields.iter().map(|field| field.label.as_str()).collect()
}

/// The Settings tab comes first and the Engine tab second, showing what the engine chosen plays by, and only LlamaSynth has the synth's tabs after them: a
/// FluidSynth instrument its GM sound, Pan in the middle and an automatic channel, a percussion one the drums' channel
/// and no GM sound; an outside device its Device, Channel, keyswitch lead and latency; LlamaSynth its Voice settings.
#[test]
fn the_engine_tab_shows_its_engines_own_fields() {
    let outside_device = "a synthesizer";
    let fluid = engine_app(
        fish(&[
            (InstrumentSetting::DEVICE, Data::text(FLUIDSYNTH_DEVICE)),
            (InstrumentSetting::GM_SOUND, Data::Whole(1)),
        ]),
        Played::ByNoTrack,
    );
    let (tabs, fields) = engine_tabs(&fluid);
    assert_eq!(tabs, [synths::MSG_SETTINGS_TAB, synths::MSG_ENGINE_TAB]);
    assert_eq!(
        labels_of(&fields),
        [
            synths::MSG_GM_SOUND_LABEL,
            synths::MSG_PAN_LABEL,
            synths::MSG_CHANNEL_LABEL
        ]
    );
    let center = named(
        synths::MSG_PAN_CENTER_SHOWN,
        &[(fill::NUMBER, DEFAULT_PAN.into())],
    );
    assert!(
        fields[1].value().ends_with(&center),
        "{}",
        fields[1].value()
    );
    let channel_place = 2;
    assert_eq!(
        fields[channel_place].value(),
        synths::MSG_AUTO_CHANNEL_SHOWN
    );
    let drums = engine_app(
        fish(&[
            (InstrumentSetting::DEVICE, Data::text(FLUIDSYNTH_DEVICE)),
            (
                InstrumentSetting::ROLE,
                Data::text(InstrumentRole::PERCUSSION),
            ),
        ]),
        Played::ByNoTrack,
    );
    let (_, fields) = engine_tabs(&drums);
    assert_eq!(
        labels_of(&fields),
        [synths::MSG_PAN_LABEL, synths::MSG_CHANNEL_LABEL]
    );
    assert_eq!(fields[1].value(), synths::MSG_DRUM_CHANNEL_SHOWN);
    let outside_channel = 3;
    let outside = engine_app(
        fish(&[
            (InstrumentSetting::DEVICE, Data::text(outside_device)),
            (InstrumentSetting::CHANNEL, Data::Whole(outside_channel)),
        ]),
        Played::ByNoTrack,
    );
    let (_, fields) = engine_tabs(&outside);
    let expected = [
        synths::MSG_DEVICE_LABEL,
        synths::MSG_CHANNEL_LABEL,
        synths::MSG_KEYSWITCH_LEAD_LABEL,
        synths::MSG_LATENCY_LABEL,
    ];
    assert_eq!(labels_of(&fields), expected);
    let synth = engine_app(
        built_in_fish(sound_of(spec::ASHEVILLE, &[])),
        Played::ByNoTrack,
    );
    let (tabs, fields) = engine_tabs(&synth);
    assert_eq!(
        tabs.first().map(String::as_str),
        Some(synths::MSG_SETTINGS_TAB)
    );
    assert!(tabs.iter().any(|tab| tab == synths::MSG_OSCILLATORS_TAB));
    assert!(
        !labels_of(&fields).contains(&synths::MSG_VOICES_LABEL),
        "Voices stands with the oscillators, not on the Engine tab"
    );
    let off = engine_app(
        fish(&[(InstrumentSetting::KIND, Data::text(InstrumentKind::OFF))]),
        Played::ByNoTrack,
    );
    let (tabs, fields) = engine_tabs(&off);
    assert_eq!(tabs, [synths::MSG_SETTINGS_TAB, synths::MSG_ENGINE_TAB]);
    assert!(fields.is_empty());
}

/// The id of one of the editor's fields by what it writes.
fn id_of(app: &App, write: Write) -> usize {
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    editor
        .built(app)
        .1
        .writes
        .iter()
        .find(|(_, found)| *found == write)
        .map(|(id, _)| *id)
        .expect("the field")
}

/// Choosing an engine sets the instrument's Kind and Device: FluidSynth its device, an outside device's port kept,
/// LlamaSynth the built-in synths, Off nothing played.
#[test]
fn choosing_an_engine_sets_kind_and_device() {
    let outside_device = "a synthesizer";
    let mut app = engine_app(
        fish(&[(InstrumentSetting::DEVICE, Data::text(outside_device))]),
        Played::ByNoTrack,
    );
    let instrument_of = |app: &App| match app.document.get_setlist().get_instrument(spec::FISH) {
        Some(instrument) => instrument.clone(),
        _ => panic!("the instrument"),
    };
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let engine = id_of(&app, Write::EngineOf);
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(words::FLUIDSYNTH.to_string()),
    );
    assert_eq!(
        InstrumentEditor::engine_of(&instrument_of(&app)),
        words::FLUIDSYNTH
    );
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(words::LLAMASYNTH.to_string()),
    );
    assert_eq!(
        InstrumentEditor::engine_of(&instrument_of(&app)),
        words::LLAMASYNTH
    );
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(spec::OFF.to_string()),
    );
    assert_eq!(InstrumentEditor::engine_of(&instrument_of(&app)), spec::OFF);
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(InstrumentKind::MIDI.to_string()),
    );
    let held = instrument_of(&app);
    assert_eq!(InstrumentEditor::engine_of(&held), InstrumentKind::MIDI);
    // Leaving FluidSynth for an outside device leaves no device chosen, rather than FluidSynth's.
    assert_eq!(
        held.get_written(InstrumentSetting::DEVICE)
            .and_then(Data::as_str),
        None
    );
}

/// Choosing Analog for MultiTap's Mode sets the analog starting point, a dotted echo with the second tap off fed back
/// from the third, shows the device's five gauges and hides Time change, which the device's one clock settles.
#[test]
fn choosing_analog_starts_multitap_on_its_warm_dotted_echo() {
    let multitap = map(&[(
        spec::EFFECT,
        Data::text(llamatron_backend::parts::effects::multitap::names::NAME),
    )]);
    let mut app = engine_app(
        built_in_fish(sound_of(
            spec::ASHEVILLE,
            &[(spec::EFFECTS, Data::List(vec![multitap]))],
        )),
        Played::ByNoTrack,
    );
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let mode = id_of(&app, Write::Item(spec::EFFECTS, 1, spec::MODE));
    edit_field(
        &editor,
        &mut app,
        mode,
        Edit::Choice(spec::ANALOG.to_string()),
    );
    let instrument = match app.document.get_setlist().get_instrument(spec::FISH) {
        Some(instrument) => instrument.clone(),
        _ => panic!("the instrument"),
    };
    let sound = Sound::of(&instrument);
    let described = &llamatron_backend::parts::effects::multitap::MULTITAP;
    let analog = described
        .changes
        .iter()
        .find(|change| change.key == spec::MODE && change.value == spec::ANALOG)
        .expect("MultiTap starts somewhere new on Analog");
    for (name, preset) in analog.sets {
        assert_eq!(sound.effect_setting(1, name), preset.to_data(), "{name}");
    }
    let mut ids = Ids {
        last: 0,
        writes: Vec::new(),
    };
    let fields = InstrumentEditor::effects_tab(&sound, &mut ids).columns[0]
        .fields
        .clone();
    let numbered = |label: &str| named(label, &[(fill::NUMBER, 1.into())]);
    let shown = labels_of(&fields);
    let Layout::Items(items) = described.layout else {
        panic!("MultiTap lays out its own items");
    };
    let analog_only = items.iter().filter_map(|item| match item {
        LayoutItem::When(Condition::Is(key, value), setting)
            if *key == spec::MODE && *value == spec::ANALOG =>
        {
            Some(setting.label)
        }
        _ => None,
    });
    for label in analog_only {
        assert!(shown.contains(&numbered(label).as_str()), "{label}");
    }
    assert!(!shown.contains(
        &numbered(llamatron_backend::parts::effects::multitap::texts::MSG_EFFECT_TIME_CHANGE_LABEL)
            .as_str()
    ));
}

/// Percussion changes only while no track plays the instrument, after a question starting on NO: a track playing
/// it refuses the change and names the track; an unused one, answered YES, turns percussion with MechaDrum's sound.
#[test]
fn percussion_changes_only_while_unused_after_asking() {
    use crate::keybindings::ConfirmDialog as ConfirmKeys;
    use crate::ui::keys::first_key;
    let on = true;
    let synth = built_in_fish(sound_of(spec::ASHEVILLE, &[]));
    let mut played = engine_app(synth.clone(), Played::ByATrack);
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let toggle = id_of(&played, Write::Percussion);
    edit_field(&editor, &mut played, toggle, Edit::Toggle(on));
    let refused = named(
        llamatron_strings::errors::ERR_PERCUSSION_IN_USE,
        &[
            (spec::NAME, spec::FISH.into()),
            (
                spec::TRACK,
                llamatron_backend::parts::effects::bax::names::BASS.into(),
            ),
            (spec::SONG, spec::SONG.into()),
        ],
    );
    assert_eq!(played.status.text(), refused);
    let unused = engine_app(synth, Played::ByNoTrack);
    let mut tracker = crate::ui::app::Tracker::new(unused.document);
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    edit_field(&editor, &mut tracker.app, toggle, Edit::Toggle(on));
    tracker.settle();
    assert_eq!(tracker.top().name(), "ConfirmDialog");
    tracker.press(first_key(&ConfirmKeys::SELECT));
    tracker.press(first_key(&ConfirmKeys::ANSWER));
    let Some(changed) = tracker
        .app
        .document
        .get_setlist()
        .get_instrument(spec::FISH)
    else {
        panic!("the instrument")
    };
    assert_eq!(
        changed
            .get_written(InstrumentSetting::ROLE)
            .and_then(Data::as_str),
        Some(spec::PERCUSSION)
    );
    assert_eq!(Sound::of(changed).part_type(spec::OSCILLATORS), spec::DRUM);
}

/// An LFO's Rate shows its percentage with the hertz it gives at its Speed; the Key switch shows only at Very High,
/// and with Key on the Rate is a ratio to the note.
#[test]
fn an_lfo_rate_shows_its_hertz_and_key_shows_only_at_audio_rate() {
    let fields_of = |lfo: &[(&str, Data)]| {
        let instrument = instrument_of(&built_in_fish(sound_of(
            spec::BASIC,
            &[(spec::LFOS, Data::List(vec![map(lfo)]))],
        )));
        let mut ids = Ids {
            last: 0,
            writes: Vec::new(),
        };
        let tab = InstrumentEditor::lfos_tab(&Sound::of(&instrument), &mut ids);
        tab.columns[0].fields.clone()
    };
    let labeled = |fields: &[Field], label: &str| {
        fields
            .iter()
            .find(|field| field.label == named(label, &[(fill::NUMBER, 1.into())]))
            .cloned()
    };
    let percent: i64 = 74;
    let medium = fields_of(&[
        (spec::ON, Data::Bool(true)),
        (spec::SPEED, Data::text(spec::MEDIUM)),
        (spec::RATE_PERCENT, Data::Whole(percent.into())),
    ]);
    let rate = labeled(&medium, synths::MSG_LFO_RATE_LABEL).expect("a Rate");
    let shown = named(
        synths::MSG_LFO_RATE_SHOWN,
        &[
            (fill::PERCENT, percent.into()),
            (
                fill::HERTZ,
                hertz_shown(lfo_speed::hertz(spec::MEDIUM, percent as f64))
                    .as_str()
                    .into(),
            ),
        ],
    );
    assert!(rate.value().ends_with(&shown), "{}", rate.value());
    assert!(
        labeled(&medium, synths::MSG_LFO_KEY_LABEL).is_none(),
        "no Key below Very High"
    );
    let twice = "2:1";
    let keyed = fields_of(&[
        (spec::ON, Data::Bool(true)),
        (spec::SPEED, Data::text(spec::VERY_HIGH)),
        (spec::KEY, Data::Bool(true)),
        (spec::RATIO, Data::text(twice)),
    ]);
    assert!(labeled(&keyed, synths::MSG_LFO_KEY_LABEL).is_some());
    let ratio = labeled(&keyed, synths::MSG_LFO_RATIO_LABEL).expect("a ratio in the Rate's place");
    assert_eq!(ratio.value(), twice);
}

/// The filter's types are listed by name with (none) first, and an envelope's by name.
#[test]
fn filter_and_envelope_types_are_listed_by_name() {
    for part in [spec::FILTER, ENVELOPE_PARTS[0]] {
        let names: Vec<String> = listed_types(part)
            .into_iter()
            .map(|(_, name)| name)
            .collect();
        let named: Vec<&String> = names
            .iter()
            .filter(|name| !name.starts_with(NOT_A_NAME))
            .collect();
        let mut sorted = named.clone();
        sorted.sort_by_key(|name| name.to_lowercase());
        assert_eq!(named, sorted, "{part}");
        if part == spec::FILTER {
            assert!(names[0].starts_with(NOT_A_NAME), "(none) first");
        }
    }
}

/// Every field on every tab of the Instrument page, for every engine and every effect the registries hold, shows a
/// label and a value with every placeholder filled: no `{` is ever drawn.
#[test]
fn no_field_shows_an_unfilled_placeholder() {
    let open = true;
    let unfilled = '{';
    // Every engine and every effect, walked from their lists, so that one added later is held too.
    let engines = ENGINES_OF_ROLE
        .iter()
        .flat_map(|(_, engines)| engines.iter().copied());
    let pairs = engines.flat_map(|engine| {
        llamatron_backend::parts::effects::REGISTRY
            .iter()
            .map(move |entry| (engine, entry.part.name))
    });
    for (engine, effect) in pairs {
        let effects = Data::List(vec![map(&[(spec::EFFECT, Data::text(effect))])]);
        let app = engine_app(
            built_in_fish(sound_of(engine, &[(spec::EFFECTS, effects)])),
            Played::ByATrack,
        );
        let editor = InstrumentEditor {
            name: spec::FISH.to_string(),
        };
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
                .flat_map(|field| [field.drawn_label(open), field.value().to_string()]);
            for text in drawn {
                assert!(
                    !text.contains(unfilled),
                    "{engine} with {effect}, {}: {text}",
                    tab.label
                );
            }
        }
    }
}

/// Basic's Oscillators tab shows its one oscillator's column and nothing more: no column of settings it has none of.
#[test]
fn basics_tab_shows_its_one_oscillator_alone() {
    let app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])), Played::ByATrack);
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let (nodes, _) = editor.built(&app);
    let tab_box = nodes
        .iter()
        .find_map(|node| match node {
            Node::TabBox(tab_box) => Some(tab_box),
            Node::Field(_) => None,
        })
        .expect("a tab box");
    let oscillators = tab_box
        .tabs
        .iter()
        .find(|tab| tab.label == synths::MSG_OSCILLATORS_TAB)
        .expect("the Oscillators tab");
    let headings: Vec<Option<String>> = oscillators
        .columns
        .iter()
        .map(|column| column.heading.clone())
        .collect();
    let first = named(synths::MSG_OSCILLATOR_LABEL, &[(fill::NUMBER, 1.into())]);
    assert_eq!(headings, [Some(first)]);
}

/// The Mod Matrix names each destination by its block: Asheville offers each oscillator's Pitch alone, as Osc 2 /
/// Pitch, and any other engine its one oscillator's, as Osc / Pitch, and every engine the filter's Cutoff.
#[test]
fn the_matrix_offers_each_oscillators_destinations_by_the_engine() {
    let names = |engine: &str| -> Vec<String> {
        match InstrumentEditor::destination_field(
            1,
            llamatron_backend::parts::synth::matrix::texts::MSG_DESTINATION,
            spec::NONE,
            &matrix_offers(engine, &[]),
        )
        .kind
        {
            FieldKind::Choice(choice) => choice.names.unwrap_or_default(),
            _ => Vec::new(),
        }
    };
    let shown = |key: &str| named_in(labels::MSG_MATRIX_DESTINATION_NAMES, key);
    let asheville = names(spec::ASHEVILLE);
    let one = names(spec::BASIC);
    assert!(
        asheville.contains(&shown(spec::OSC2_PITCH)) && !asheville.contains(&shown(spec::PITCH))
    );
    assert!(one.contains(&shown(spec::PITCH)) && !one.contains(&shown(spec::OSC2_PITCH)));
    assert!(asheville.contains(&shown(spec::CUTOFF)) && one.contains(&shown(spec::CUTOFF)));
}

/// The Mod Matrix offers what each Modulators slot holds: Mod 1 and Mod 1 rate while it holds an LFO, Mod 1 / Slow
/// X and the rest of a Snail's outputs, and Mod 1 / Slow and Mod 1 / Slower, while it holds a Snail.
#[test]
fn the_matrix_offers_what_each_modulators_slot_holds() {
    let choices = |field: Field| -> Vec<String> {
        match field.kind {
            FieldKind::Choice(choice) => choice.choices,
            _ => Vec::new(),
        }
    };
    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    for (slots, holds_snail) in [(Vec::new(), false), (vec![snail], true)] {
        let offers = matrix_offers(spec::BASIC, &slots);
        let cell = SourceCell {
            id: 1,
            label: llamatron_backend::parts::synth::matrix::texts::MSG_SOURCE,
            current: spec::NONE,
            via: false,
        };
        let sources = choices(InstrumentEditor::source_field(&cell, &offers));
        let destinations = choices(InstrumentEditor::destination_field(
            1,
            llamatron_backend::parts::synth::matrix::texts::MSG_DESTINATION,
            spec::NONE,
            &offers,
        ));
        let has = |list: &[String], key: &str| list.iter().any(|choice| choice == key);
        assert_eq!(has(&sources, spec::LFO1_SLOWEST_Z), holds_snail);
        assert_eq!(has(&sources, spec::LFO1), !holds_snail);
        assert_eq!(has(&destinations, spec::LFO1_SLOWER), holds_snail);
        assert_eq!(has(&destinations, spec::LFO1_RATE), !holds_snail);
        assert!(has(&sources, spec::LFO2), "Mod 2 holds an LFO either way");
    }
}

/// The Mod Matrix's pickers name the type each Modulators slot and envelope holds right after the slot, "Mod 1 (Snail) /
/// Slow X" and "Env 1 (ADSR)", for its sources and its destinations, while the cell holding the choice shows its short
/// name alone.
#[test]
fn the_matrix_pickers_name_each_slots_type() {
    use llamatron_backend::parts::synth::envelopes::adsr::ADSR;
    use llamatron_backend::parts::synth::modulators::snail::SNAIL;

    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    let adsr = map(&[(spec::TYPE, Data::text(spec::ADSR))]);
    let more = [(spec::LFOS, Data::List(vec![snail])), (spec::ENV1, adsr)];
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(spec::BASIC, &more))));
    let offers = MatrixOffers::of(&sound);
    let with_type = |shown: &str, kind: &str| {
        named(
            synths::MSG_MATRIX_CHOICE_WITH_TYPE,
            &[(fill::NAME, shown.into()), (fill::KIND, kind.into())],
        )
    };
    let listed = |field: &Field| match &field.kind {
        FieldKind::Choice(choice) => choice.names.clone().unwrap_or_default(),
        _ => Vec::new(),
    };
    let source_name = |key: &str| named_in(labels::MSG_MATRIX_SOURCE_NAMES, key);
    let cell = SourceCell {
        id: 1,
        label: llamatron_backend::parts::synth::matrix::texts::MSG_SOURCE,
        current: spec::LFO1_SLOW_X,
        via: false,
    };
    let source = InstrumentEditor::source_field(&cell, &offers);
    let sources = listed(&source);
    let first_slot = 1;
    let slot = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, first_slot.into())]);
    let snail_slot = with_type(&slot, SNAIL.shown_name);
    let after_slot = |shown: &str| shown.strip_prefix(&slot).unwrap_or_default().to_string();
    let snail_output = source_name(spec::LFO1_SLOW_X);
    let typed_output = snail_slot.clone() + &after_slot(&snail_output);
    assert!(sources.contains(&typed_output), "{sources:?}");
    let envelope = source_name(spec::ENV1);
    assert!(
        sources.contains(&with_type(&envelope, ADSR.shown_name)),
        "{sources:?}"
    );
    assert_eq!(source.value(), snail_output);
    let destination = InstrumentEditor::destination_field(
        1,
        llamatron_backend::parts::synth::matrix::texts::MSG_DESTINATION,
        spec::NONE,
        &offers,
    );
    let snail_input = named_in(labels::MSG_MATRIX_DESTINATION_NAMES, spec::LFO1_SLOW);
    let typed_input = snail_slot + &after_slot(&snail_input);
    let destinations = listed(&destination);
    assert!(destinations.contains(&typed_input), "{destinations:?}");
}

/// The Mod Matrix offers each oscillator by its number: Osc 1 alone on an engine of one oscillator, Osc 1 to Osc 3 on
/// Asheville, never the two together; Per Note S&H is a source and never a Via.
#[test]
fn the_matrix_names_its_oscillators_and_keeps_per_note_sh_a_source() {
    let (as_source, as_via) = (false, true);
    let names_of = |engine: &str, via: bool| -> Vec<String> {
        let cell = SourceCell {
            id: 1,
            label: llamatron_backend::parts::synth::matrix::texts::MSG_SOURCE,
            current: spec::NONE,
            via,
        };
        let field = InstrumentEditor::source_field(&cell, &matrix_offers(engine, &[]));
        match field.kind {
            FieldKind::Choice(choice) => choice.names.unwrap_or_default(),
            _ => Vec::new(),
        }
    };
    let first = named_in(labels::MSG_MATRIX_SOURCE_NAMES, spec::OSC);
    let per_note = named_in(labels::MSG_MATRIX_SOURCE_NAMES, SOURCES_ONLY[0]);
    let one = names_of(spec::BASIC, as_source);
    assert_eq!(
        one.iter().filter(|name| **name == first).count(),
        1,
        "{one:?}"
    );
    let three = names_of(spec::ASHEVILLE, as_source);
    for source in [spec::OSC1, spec::OSC2, spec::OSC3] {
        assert!(
            three.contains(&named_in(labels::MSG_MATRIX_SOURCE_NAMES, source)),
            "{three:?}"
        );
    }
    assert_eq!(
        three.iter().filter(|name| **name == first).count(),
        1,
        "Osc 1 once on Asheville: {three:?}"
    );
    assert!(one.contains(&per_note) && !names_of(spec::BASIC, as_via).contains(&per_note));
}

/// The Mod Matrix tab draws its lanes as a table, as a person reads it at 80x24: a line of headings, then a row for each
/// lane headed by its number, each cell its value; and the bottom edge of the box says what the cursor's lane does.
#[test]
fn the_mod_matrix_draws_its_lanes_as_a_table() {
    use llamatron_backend::parts::synth::matrix::{slot, texts};
    let amount = 30;
    let lane = map(&[
        (spec::SOURCE, Data::text(spec::LFO1)),
        (spec::DESTINATION, Data::text(spec::CUTOFF)),
        (spec::AMOUNT, Data::Whole(amount.into())),
    ]);
    let none = map(&[]);
    let lanes = Data::List(vec![none, lane]);
    let app = engine_app(
        built_in_fish(sound_of(spec::BASIC, &[(spec::MATRIX, lanes)])),
        Played::ByNoTrack,
    );
    let mut tracker = crate::ui::app::Tracker::new(app.document);
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let page = FieldPage::new(editor);
    let page_name = crate::ui::page::Keyed::name(&page).to_string();
    tracker
        .app
        .session
        .chosen_tabs
        .insert(page_name, synths::MSG_MATRIX_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.settle();
    let source = named_in(labels::MSG_MATRIX_SOURCE_NAMES, spec::LFO1);
    let destination = named_in(labels::MSG_MATRIX_DESTINATION_NAMES, spec::CUTOFF);
    let routed_lane = 2;
    let lane_two = named(texts::MSG_LANE_LABEL, &[(fill::NUMBER, routed_lane.into())]);
    assert!(move_cursor_to(&mut tracker, &[&source, &destination]));
    let screen = Screen::of(&tracker);
    let shown = screen.lines();
    let headings = [
        slot::SOURCE.shown.unwrap_or(slot::SOURCE.label),
        slot::VIA.shown.unwrap_or(slot::VIA.label),
        slot::DESTINATION.shown.unwrap_or(slot::DESTINATION.label),
        texts::MSG_POLARITY_HEADING,
        slot::AMOUNT.shown.unwrap_or(slot::AMOUNT.label),
    ];
    assert!(
        shown
            .iter()
            .any(|line| headings.iter().all(|heading| line.contains(heading))),
        "{shown:#?}"
    );
    let row = screen.cursor_row().expect("the cursor on lane 2");
    assert!(row.contains(&lane_two), "{row}");
    let signed = named(
        synths::MSG_SIGNED_PERCENT_SHOWN,
        &[(fill::NUMBER, amount.into())],
    );
    assert!(row.contains(&signed), "{row}");
    for number in 1..=MATRIX_SLOTS as usize {
        let label = named(texts::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
        let none_shown = named_in(labels::MSG_MATRIX_SOURCE_NAMES, spec::NONE);
        assert!(
            shown.iter().any(|line| line.contains(&format!("{label} "))
                && (line.contains(&none_shown) || line.contains(&source))),
            "lane {number}: {shown:#?}"
        );
    }
    let range = InstrumentEditor::amount_range(amount, spec::LFO1, spec::BIPOLAR);
    let said = named(
        texts::MSG_ROUTE_REMARK,
        &[
            (fill::SOURCE, source.as_str().into()),
            (fill::DESTINATION, destination.as_str().into()),
            (fill::RANGE, range.as_str().into()),
        ],
    );
    let edge = shown
        .iter()
        .find(|line| line.contains(&said))
        .expect("the lane's route said");
    assert!(
        edge.starts_with(crate::ui::drawing::BoxCharacters::BOTTOM_LEFT),
        "{edge}"
    );
}

/// Whether the Envelopes tab shows one of the voice's connections on: the toggle that writes it, as drawn.
fn connection_shown(app: &App, key: &'static str) -> bool {
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let (nodes, _) = editor.built(app);
    let field = field_at(&nodes, id_of(app, Write::Connection(key))).expect("the toggle is drawn");
    matches!(field.kind, FieldKind::Toggle(toggle) if toggle.on)
}

/// Choosing the low-pass gate on the Amp tab switches To Amp and To Filter off, a hand-set value of either giving way,
/// in one undo step; choosing another type brings them back on, but a toggle switched off by hand stays off.
#[test]
fn choosing_a_low_pass_gate_switches_its_connections_off_in_one_undo_step() {
    use llamatron_backend::parts::synth::{amp, low_pass_gate};
    let on = true;
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])), Played::ByNoTrack);
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    // Each edit is a step, as a key leaves one.
    app.document.record_edit();
    let (to_amp, to_filter) = (spec::DISCONNECT_AMP, spec::DISCONNECT_FILTER);
    assert!(connection_shown(&app, to_amp) && connection_shown(&app, to_filter));
    let amp_type = id_of(&app, Write::PartType(spec::AMP));
    let to_amp_toggle = id_of(&app, Write::Connection(to_amp));
    let gate = low_pass_gate::IN_AMP.name.to_string();
    // To Amp set On by hand, as a person sets it: switched off, then on again.
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(!on));
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(on));
    app.document.record_edit();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate.clone()));
    app.document.record_edit();
    assert!(!connection_shown(&app, to_amp), "the hand-set On gives way");
    assert!(!connection_shown(&app, to_filter));
    app.document.undo();
    assert!(
        connection_shown(&app, to_amp) && connection_shown(&app, to_filter),
        "one undo step"
    );
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate));
    app.document.record_edit();
    edit_field(
        &editor,
        &mut app,
        amp_type,
        Edit::Choice(amp::clean::CLEAN.name.to_string()),
    );
    app.document.record_edit();
    assert!(
        connection_shown(&app, to_amp) && connection_shown(&app, to_filter),
        "back on"
    );
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(false));
    app.document.record_edit();
    let gate = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate));
    app.document.record_edit();
    edit_field(
        &editor,
        &mut app,
        amp_type,
        Edit::Choice(amp::clean::CLEAN.name.to_string()),
    );
    app.document.record_edit();
    assert!(
        !connection_shown(&app, to_amp),
        "switched off by hand, it stays off"
    );
}

/// Whether the Envelopes tab draws the toggle of one of the voice's connections at all.
fn connection_drawn(app: &App, key: &'static str) -> bool {
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let (nodes, ids) = editor.built(app);
    let write = Write::Connection(key);
    ids.writes
        .iter()
        .find(|(_, found)| *found == write)
        .is_some_and(|(id, _)| field_at(&nodes, *id).is_some())
}

/// To Filter is hidden while the Filter tab holds the low-pass gate, which has no Env amount for Env 2 to reach, and
/// comes back with another filter; with the low-pass gate on the Amp tab instead, a filter stays on the Filter tab, and
/// To Filter stays drawn, off, so that Env 2 can be wired back to it.
#[test]
fn to_filter_is_hidden_while_the_filter_tab_holds_the_low_pass_gate() {
    use llamatron_backend::parts::synth::{filters, low_pass_gate};
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])), Played::ByNoTrack);
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let to_filter = spec::DISCONNECT_FILTER;
    let filter_type = id_of(&app, Write::PartType(spec::FILTER));
    let in_filter = low_pass_gate::IN_FILTER.name.to_string();
    edit_field(&editor, &mut app, filter_type, Edit::Choice(in_filter));
    assert!(
        !connection_drawn(&app, to_filter),
        "nothing for To Filter to reach"
    );
    let ladder = filters::ladder::LADDER.name.to_string();
    let filter_type = id_of(&app, Write::PartType(spec::FILTER));
    edit_field(&editor, &mut app, filter_type, Edit::Choice(ladder));
    assert!(
        connection_shown(&app, to_filter),
        "back with a filter, on again"
    );
    let amp_type = id_of(&app, Write::PartType(spec::AMP));
    let in_amp = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(in_amp));
    assert!(
        connection_drawn(&app, to_filter),
        "a filter still stands on the Filter tab"
    );
    assert!(
        !connection_shown(&app, to_filter),
        "switched off by the low-pass gate on the Amp tab"
    );
}

/// The instruments list names the synth an instrument plays as its oscillators are now: one opened on Basic and changed
/// to Asheville on the Oscillators tab reads Asheville, not the Basic it started from.
#[test]
fn the_instruments_list_names_the_oscillators_an_instrument_plays_now() {
    use llamatron_backend::parts::synth::oscillators::{asheville, basic};
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])), Played::ByNoTrack);
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let listed = |app: &App| {
        let Some(instrument) = app.document.get_setlist().get_instrument(spec::FISH) else {
            panic!("the instrument")
        };
        plays_through(instrument)
    };
    let shown = |name: &str| named(synths::MSG_BUILT_IN_SHOWN, &[(fill::ENGINE, name.into())]);
    assert_eq!(listed(&app), shown(basic::BASIC.shown_name));
    let oscillators_type = id_of(&app, Write::PartType(spec::OSCILLATORS));
    let asheville = asheville::ASHEVILLE.name.to_string();
    edit_field(&editor, &mut app, oscillators_type, Edit::Choice(asheville));
    assert_eq!(listed(&app), shown(asheville::ASHEVILLE.shown_name));
}

/// A number typed into a gauge whose steps grow is taken as typed, while [ and ] step it by its stride: 5 typed into an
/// AR's Release of 200 ms makes 5 ms, and ] from 200 ms makes 210 ms.
#[test]
fn a_typed_time_is_taken_as_typed_and_a_step_by_its_stride() {
    use llamatron_backend::parts::synth::envelopes::ar;
    let ar_envelope = map(&[(spec::TYPE, Data::text(ar::AR.name))]);
    let mut app = engine_app(
        built_in_fish(sound_of(spec::BASIC, &[(spec::ENV1, ar_envelope)])),
        Played::ByNoTrack,
    );
    let editor = InstrumentEditor {
        name: spec::FISH.to_string(),
    };
    let release = |app: &App| {
        let Some(instrument) = app.document.get_setlist().get_instrument(spec::FISH) else {
            panic!("the instrument")
        };
        Sound::of(instrument)
            .part_value(spec::ENV1, spec::RELEASE)
            .as_i64()
            .unwrap_or(0)
    };
    let field = id_of(&app, Write::Part(spec::ENV1, spec::RELEASE));
    let (typed, held, stepped) = (5, 200, 210);
    edit_field(&editor, &mut app, field, Edit::Number(typed));
    assert_eq!(release(&app), typed, "typed, it is taken as typed");
    edit_field(&editor, &mut app, field, Edit::Number(held));
    let (nodes, _) = editor.built(&app);
    let step = field_at(&nodes, field).expect("the Release").adjusted(1);
    edit_field(&editor, &mut app, field, step);
    assert_eq!(release(&app), stepped, "] steps it by its stride");
}
