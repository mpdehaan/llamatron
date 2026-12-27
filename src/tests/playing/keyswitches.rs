// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Keyswitches as a person hears them: a pattern's Keyswitch row sends each slot's note from its instrument's Keyswitch
//! Map for as long as the step's note is written, continued by a tie, early by the instrument's Keyswitch lead but never
//! before the clip; none from a slot with no note or an instrument through FluidSynth; sent live to a MIDI port and to
//! a plugin track, written in the MIDI file of either, and left out of the General MIDI file.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::add_midi_device;
use llamatron_document::Document;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::timing::keyswitch_events;
use llamatron_engine::units::QUARTERS_A_WHOLE_NOTE;
use llamatron_exporters::midi::{song_file, SongFileKind};
use llamatron_importers::reading::read_midi;
use llamatron_math::rational::Rational;
use llamatron_midi::{MIN_CHANNEL, NOTE_ON};
use llamatron_model::file::constants::file_format::{PatternRowWords, KEYSWITCH_SLOT_COUNT};
use llamatron_model::objects::instrument::named_keyswitch::NamedKeyswitch;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::midi_devices::settings::{AUDIO_INPUT, MIDI_CHANNEL};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::timeline::{song_timeline, TimelineEvent};
use llamatron_playback::realtime::transport::routes;
use llamatron_test_plugins::TestPluginKind;
use llamatron_tests::scenarios::{midi_device, pattern_of, rendered, song_of_pattern};
use llamatron_tests::{exported_track_id, read_set, test_names};

/// The slots' notes in the scenario's Keyswitch Map: sustain and staccato; legato has none.
const SUSTAIN_NOTE: i64 = 24;
const STACCATO_NOTE: i64 = 25;

/// The scenario's song, rendered.
fn keyswitched() -> ExportedSong {
    rendered(&read_set("playing/keyswitched.yml"))
}

/// The keyswitch notes a track's clip sends: start, end and note.
fn switches(grid: &ExportedSong, track: &str) -> Vec<(Rational, Rational, i64)> {
    let clip = grid.rows[0].clip_of(exported_track_id(grid, track)).expect("the track's clip");
    let length = Rational::whole(1);
    keyswitch_events(clip, length)
        .iter()
        .map(|note| (note.start, note.end, note.midi_number))
        .collect()
}

/// A count of quarter notes as a share of a whole note.
fn quarter(count: i128) -> Rational {
    Rational::new(count, QUARTERS_A_WHOLE_NOTE)
}

/// Sustain sounds under the tied first note, staccato under the third, legato's slot sends nothing; the lead sends each
/// early but never before the clip; FluidSynth is sent none.
#[test]
fn each_slot_sends_its_note_as_long_as_the_note_is_written() {
    let grid = keyswitched();
    // Ten milliseconds at 120 beats a minute, in whole notes: a whole note lasts two seconds.
    let (lead_divisor, sustain_ends, staccato_ends) = (200, 2, 3);
    let lead = Rational::new(1, lead_divisor);
    let sustain = (Rational::ZERO, quarter(sustain_ends), SUSTAIN_NOTE);
    let staccato = (quarter(sustain_ends), quarter(staccato_ends), STACCATO_NOTE);
    assert_eq!(switches(&grid, test_names::LEAD), [sustain, staccato]);
    assert_eq!(
        switches(&grid, test_names::EARLY),
        [sustain, (staccato.0 - lead, staccato.1, STACCATO_NOTE)]
    );
    assert!(switches(&grid, test_names::SAMPLED).is_empty());
}

/// The pitches of the lead's notes in a MIDI file of the song, read back.
fn lead_pitches(grid: &ExportedSong, kind: SongFileKind) -> Vec<i64> {
    let (_, bytes) = song_file(grid, spec::SONG, kind).expect("the file writes");
    let contents = read_midi(&bytes).expect("the file reads back");
    let lead =
        contents.parts.iter().find(|part| part.name == test_names::LEAD).expect("the lead's part");
    lead.notes.iter().map(|note| note.pitch).collect()
}

/// The MIDI file carries the keyswitch notes beside the tune's, and the General MIDI file, which a player would sound
/// them in, leaves them out.
#[test]
fn the_midi_file_carries_keyswitches_and_the_general_midi_file_leaves_them_out() {
    let grid = keyswitched();
    let midi = lead_pitches(&grid, SongFileKind::Plain);
    assert!(midi.contains(&SUSTAIN_NOTE) && midi.contains(&STACCATO_NOTE), "{midi:?}");
    let general = lead_pitches(&grid, SongFileKind::GeneralMidi);
    assert!(!general.contains(&SUSTAIN_NOTE) && !general.contains(&STACCATO_NOTE), "{general:?}");
}

/// The class the plugin track's instrument names, which an export never loads.
const PLUGIN_CLASS: &str = "00112233445566778899AABBCCDDEEFF";

/// A song whose one track plays the test synth, its first slot sustain, and whose first step asks for that slot.
fn plugin_song() -> Setlist {
    let mut bar = pattern_of(&[Some(1), None, None, None], &[]);
    let first_slot = Data::List(vec![Data::whole(0)]);
    bar.set_value(PatternRowWords::KEYSWITCH, 0, Some(first_slot)).expect("the step's keyswitch");
    let mut synth = Instrument::piano();
    synth.use_plugin(TestPluginKind::Synth.name(), PLUGIN_CLASS).expect("the test synth");
    let name = "sustain";
    let sustain = NamedKeyswitch::new(name, SUSTAIN_NOTE).expect("a keyswitch");
    let mut slots = vec![NamedKeyswitch::default(); KEYSWITCH_SLOT_COUNT as usize];
    slots[0] = sustain;
    synth.set_keyswitch_map(slots).expect("the keyswitch map");
    song_of_pattern(bar, TrackType::Normal, synth)
}

/// A step with a keyswitch slot on a track that plays the test synth writes the slot's note in the MIDI file (4359).
#[test]
fn a_plugin_tracks_keyswitch_is_in_the_midi_file() {
    let midi = lead_pitches(&rendered(&plugin_song()), SongFileKind::Plain);
    assert!(midi.contains(&SUSTAIN_NOTE), "{midi:?}");
}

/// The MIDI device the scenario's lead plays through: its name, its MIDI port and its channel, counted from 1.
const LEAD_DEVICE: &str = "Violin";
const LEAD_PORT: &str = "a port";
const LEAD_CHANNEL: i64 = 3;
/// An interface that a device can be plugged into.
const INTERFACE: &str = "Interface";

/// The scenario with its lead's device set up on the computer, plugged into an audio input or into none.
fn with_leads_device(audio_input: Option<&str>) -> Document {
    let mut document = Document::new(read_set("playing/keyswitched.yml"), None);
    let port = Some(LEAD_PORT.to_string());
    let mut device = MidiDevice::new(LEAD_DEVICE, port).expect("the device's settings");
    device.set(&MIDI_CHANNEL, Some(LEAD_CHANNEL)).expect("a channel that MIDI has");
    device.set(&AUDIO_INPUT, audio_input.map(str::to_string)).expect("the audio input");
    add_midi_device(&mut document, device);
    document
}

/// Real time sends an external MIDI instrument's keyswitch, marked as one, on its device's port and channel, through the
/// route the program gives its track, before the note it changes at the same instant, whether the device is heard
/// through an audio input or not; and FluidSynth's track is sent none.
#[test]
fn real_time_sends_an_external_midi_instrument_its_keyswitch_before_its_note() {
    for audio_input in [None, Some(INTERFACE)] {
        let document = with_leads_device(audio_input);
        let grid = rendered(document.setlist());
        let events = song_timeline(&grid, &routes(&document)).expect("a timeline");
        let sent_of = |track: &str| {
            let track = exported_track_id(&grid, track);
            events.iter().filter(move |event| event.tag.track == track)
        };
        let is_on = |event: &&TimelineEvent| event.kind == i64::from(NOTE_ON) && event.value > 0;
        let first_on = sent_of(test_names::LEAD).find(is_on).expect("a note on");
        assert!(
            first_on.switch && first_on.number == SUSTAIN_NOTE,
            "{audio_input:?}: {first_on:?}"
        );
        let sent_on = (first_on.port.as_str(), first_on.channel + MIN_CHANNEL);
        assert_eq!(sent_on, (LEAD_PORT, LEAD_CHANNEL), "{audio_input:?}");
        assert!(sent_of(test_names::LEAD).filter(is_on).any(|event| !event.switch));
        assert!(!sent_of(test_names::SAMPLED).any(|event| event.switch));
    }
}

/// A plugin track's keyswitch note is sent live before the note it changes at the same instant, its instrument deciding
/// whatever route the track takes (4373 A).
#[test]
fn real_time_sends_a_plugin_track_its_keyswitch_before_its_note() {
    let grid = rendered(&plugin_song());
    let track = exported_track_id(&grid, test_names::LEAD);
    let events = song_timeline(&grid, &[(track, midi_device())]).expect("a timeline");
    let first_on = events.iter().find(|event| event.value > 0).expect("a note on");
    assert!(first_on.switch && first_on.number == SUSTAIN_NOTE, "{first_on:?}");
}

/// The Ableton Live set holds each keyswitch note in its clip, beside the notes it changes.
#[test]
fn the_live_set_holds_keyswitches_in_its_clips() {
    let grid = keyswitched();
    let xml =
        llamatron_exporters::live::live_set(&grid, llamatron_exporters::live::DEFAULT_TEMPLATE)
            .expect("the set writes");
    let text = String::from_utf8(xml).expect("the set is text");
    let set = llamatron_exporters::xml::parse(&text).expect("the set reads back");
    let mut found = Vec::new();
    set.each(&mut found);
    let keys: Vec<i64> = found
        .iter()
        .filter(|element| element.tag == "MidiKey")
        .filter_map(|element| Rational::parse_whole(element.get("Value")?).ok())
        .collect();
    assert!(keys.contains(&SUSTAIN_NOTE) && keys.contains(&STACCATO_NOTE), "{keys:?}");
}
