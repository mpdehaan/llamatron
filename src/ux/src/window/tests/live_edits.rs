// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An edit made while the song plays, as a person hears it: an edit of an instrument's sound at once, at the window's
//! next tick, the song not rendered again; the deletion of a playing scene at the next tick too; any other edit of
//! the music once the set has stayed unchanged for the settle.

use std::collections::BTreeSet;
use std::path::Path;

use llamatron_document::testing::found::track_named;
use llamatron_midi::NOTE_ON;
use llamatron_model::addresses::SongRef;
use llamatron_model::commands::command::Command;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::{scene, song};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::realtime::timeline::{
    TimelineEvent, CONTROL_CHANGE, FADE_COARSE, FADE_FINE, TEMPO_COARSE, TEMPO_FINE,
};
use llamatron_playback::realtime::transport::LIVE_SETTLE;
use llamatron_playback::sound_spec::{set_given, synth_spec};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::MSG_MUTE_LABEL;
use llamatron_strings::messages::MSG_LIVE_EDIT_NOT_HEARD;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::testing::constants::{CUT_KEY, TEST_SCENE, TEST_TRACK};
use crate::testing::{key_stroke, test_window, window_of, UiDescriptionReader};
use crate::window::input::{UiClickCount, UiUserInput};
use crate::window::keyboard_keys_tests::{on_filter_gauge, step_up};
use crate::window::tests::on_a_clock::{
    edit, play_on, playing_on_clock, start_on_clock, CLOCK_STEP, FIRST, FIRST_SCENE, SECOND,
};
use crate::window::tests::{choose, without_its_scales};
use crate::window::UiWindow;

/// The window on the tests' set, its song playing from Arrange.
fn playing() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::Play));
    assert!(reader.window().is_playing(), "Play plays the song");
    reader
}

/// How many scores the song's playing has made, the play's own and each rendering again.
fn scores_made(reader: &UiDescriptionReader) -> usize {
    reader.window().session.playback.transport().scores_made()
}

/// Clock steps into the first scene's first bar, and from there into its third, past the moment an edit made in the
/// first is heard.
const IN_THE_FIRST_BAR: usize = 10;
const TO_THE_THIRD_BAR: usize = 25;
/// An example whose song counts in by a draw, a note a bar; that draw, whose slots are 0, 1, 2 and 3; and clock steps
/// from its first bar into its third.
const DRAWS_SET: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/learning/28_draws.yml");
const COUNTING_DRAW: &str = "DD";
const TO_THE_THIRD_COUNT: usize = 40;
/// The bars the first scene fades in over, from silence.
const FADE_BARS: i64 = 8;
const SILENCE: i64 = 0;
/// The tempo an edit sets, in quarter notes a minute, slower than the tests' song's.
const SLOWER: i64 = 100;
/// The name of the scene an edit adds.
const NEW_SCENE: &str = "new scene";
/// The two controllers a value is told in, its coarse and its fine part.
const PARTS: usize = 2;

/// The value the tests' track's sound was last told of each controller, by the clock now.
fn told(
    (window, clock): &(UiWindow, TestClock),
    controllers: [i64; PARTS],
) -> [Option<i64>; PARTS] {
    let track = track_named(window.session.document.song(), TEST_TRACK).expect("the track");
    let sent = window.session.playback.transport().sent_events();
    controllers.map(|number| {
        let told = sent.iter().filter(|event| {
            event.tag.track == track
                && event.kind == CONTROL_CHANGE
                && event.number == number
                && event.seconds <= clock.seconds()
        });
        told.max_by(|a, b| a.seconds.total_cmp(&b.seconds)).map(|event| event.value)
    })
}

/// A scene's fade in switched off while the scene fades in leaves its tracks as loud as with no fade, from the moment
/// the edit is heard.
#[test]
fn a_fade_switched_off_while_it_sounds_leaves_the_track_at_full_gain() {
    let gain = [FADE_COARSE, FADE_FINE];
    let mut plain = playing_on_clock(|_| {});
    play_on(&mut plain, IN_THE_FIRST_BAR);
    let mut faded = playing_on_clock(|window| {
        let ramp_in = &scene::VOLUME_FADE.ramp_in;
        let start = FieldEdit::Type(&SILENCE.to_string());
        let bars = FieldEdit::Type(&FADE_BARS.to_string());
        edit(window, &FIRST_SCENE, scene::VOLUME_FADE.switch.id(), FieldEdit::Flip);
        edit(window, &FIRST_SCENE, ramp_in.level.id(), start);
        edit(window, &FIRST_SCENE, ramp_in.over.id(), bars);
    });
    play_on(&mut faded, IN_THE_FIRST_BAR);
    assert_ne!(told(&faded, gain), told(&plain, gain), "the scene fades in");
    edit(&mut faded.0, &FIRST_SCENE, scene::VOLUME_FADE.switch.id(), FieldEdit::Flip);
    settle(&mut faded.0);
    play_on(&mut faded, TO_THE_THIRD_BAR);
    assert_eq!(told(&faded, gain), told(&plain, gain), "the track is at full gain");
}

/// The tempo changed while the song plays is told to the sounds that play, whose modulators and echoes follow it, as
/// it is to those of a song played at that tempo.
#[test]
fn a_tempo_changed_while_the_song_plays_is_told_to_its_sounds() {
    let tempo = [TEMPO_COARSE, TEMPO_FINE];
    let slow_down = |window: &mut UiWindow| {
        edit(window, &SongRef, song::TEMPO.id(), FieldEdit::Type(&SLOWER.to_string()));
    };
    let mut slow = playing_on_clock(slow_down);
    play_on(&mut slow, IN_THE_FIRST_BAR);
    let mut slowed = playing_on_clock(|_| {});
    play_on(&mut slowed, IN_THE_FIRST_BAR);
    slow_down(&mut slowed.0);
    settle(&mut slowed.0);
    play_on(&mut slowed, TO_THE_THIRD_BAR);
    assert_eq!(told(&slowed, tempo), told(&slow, tempo), "the track's sound is told");
}

/// A track moved below the others while the song plays leaves each track on the channel it plays through, so that none
/// is heard through another's sound.
#[test]
fn a_track_moved_while_the_song_plays_leaves_every_track_its_sound() {
    let mut playing = playing_on_clock(|_| {});
    play_on(&mut playing, IN_THE_FIRST_BAR);
    let channels = |window: &UiWindow| -> BTreeSet<(TrackId, i64)> {
        let sent = window.session.playback.transport().sent_events();
        sent.iter().map(|event| (event.tag.track, event.channel)).collect()
    };
    let before = channels(&playing.0);
    let document = &mut playing.0.session.document;
    let track = track_named(document.song(), TEST_TRACK).expect("the track");
    let name = document.current_song_name().to_string();
    document.change_set(|setlist| {
        let song = setlist.song_mut(&name).expect("the song");
        assert!(song.move_track_before(track, None), "the track moves");
    });
    settle(&mut playing.0);
    play_on(&mut playing, TO_THE_THIRD_BAR);
    assert_eq!(channels(&playing.0), before);
}

/// A scene inserted above the one that plays, and another launched at once, before the edit has settled: the one that
/// plays is still the one shown playing.
#[test]
fn a_launch_right_after_an_edit_knows_the_scene_that_plays() {
    let mut playing = playing_on_clock(|_| {});
    play_on(&mut playing, IN_THE_FIRST_BAR);
    let (window, _) = &mut playing;
    let document = &mut window.session.document;
    let track = track_named(document.song(), TEST_TRACK).expect("the track");
    let name = document.current_song_name().to_string();
    document.change_set(|setlist| {
        let song = setlist.song_mut(&name).expect("the song");
        song.add_scene(FIRST, NEW_SCENE);
    });
    let launched = SECOND + 1;
    let session = &mut window.session;
    let answer = session.playback.play_clip(&session.document, launched, track);
    answer.expect("the clip is launched");
    assert_eq!(window.session.playback.transport().playing_scenes(), [SECOND]);
}

/// The keys that delete a scene with clips, each with its name: Bksp and then ENTER, which presses Delete in its
/// question, and Ctrl+X, which cuts it unasked.
const DELETING_KEYS: [(&str, &[Key]); 2] =
    [("Bksp, Delete", &[Key::Backspace, Key::Enter]), ("Ctrl+X", &[CUT_KEY])];

/// A scene played with Space and deleted while it plays, by Bksp and Delete or by Ctrl+X, leaves Arrange and stops at
/// the window's next tick, nothing of it still to come.
#[test]
fn a_scene_deleted_while_it_plays_stops_at_the_next_tick() {
    for (way, keys) in DELETING_KEYS {
        let mut window = test_window();
        let clock = TestClock::default();
        window.session.playback.use_test_clock(&clock);
        let mut reader = UiDescriptionReader::of(window);
        reader.click_place(&reader.scene_header(TEST_SCENE), UiClickCount::Single);
        reader.press(Key::Space);
        clock.advance(CLOCK_STEP);
        reader.tick();
        let sounds_to_come = |reader: &UiDescriptionReader| {
            let sent = reader.window().session.playback.transport().sent_events();
            sent.iter().any(|event| event.seconds > clock.seconds())
        };
        assert!(sounds_to_come(&reader), "{way}: the scene plays");
        for key in keys {
            reader.press(*key);
        }
        reader.tick();
        assert!(!reader.is_shown(TEST_SCENE), "{way}: the scene is deleted");
        assert!(!sounds_to_come(&reader), "{way}: nothing of it is to come");
        assert!(!reader.window().is_playing(), "{way}: it has stopped");
    }
}

/// The window's ticks after the set has stayed unchanged for the settle, the clock it plays on not moving.
fn settle(window: &mut UiWindow) {
    window.tick();
    std::thread::sleep(LIVE_SETTLE);
    window.tick();
}

/// The window's ticks after the set has stayed unchanged for the settle.
fn tick_past_settle(reader: &mut UiDescriptionReader) {
    reader.tick();
    std::thread::sleep(LIVE_SETTLE);
    reader.tick();
}

/// A filter gauge stepped on a track's page while the song plays is sent to the song's sound at the next tick, as
/// the instrument now holds it, and the song is not rendered again, then or after the settle.
#[test]
fn a_sound_edit_while_the_song_plays_is_heard_at_the_next_tick_without_rendering_again() {
    let mut reader = on_filter_gauge(playing());
    let document = &reader.window().session.document;
    let track = track_named(document.song(), TEST_TRACK).expect("the tests' track");
    let sent = |reader: &UiDescriptionReader| {
        reader.window().session.playback.transport().sent_sound(track).cloned()
    };
    let before = sent(&reader);
    assert!(before.is_some(), "the track's sound is sent as the song plays");
    let scores = scores_made(&reader);
    step_up(&mut reader);
    reader.tick();
    let document = &reader.window().session.document;
    let instrument = document.song().track_instrument(track).expect("the track's instrument");
    let given = set_given(document.setlist(), instrument);
    let edited = synth_spec(instrument, given).expect("its sound");
    assert_eq!(sent(&reader), Some(edited), "the edited sound is sent at the next tick");
    assert_ne!(sent(&reader), before);
    tick_past_settle(&mut reader);
    assert_eq!(scores_made(&reader), scores, "the song is not rendered again");
    assert!(reader.window().is_playing(), "the song plays on");
}

/// An edit while the song plays that leaves it unable to be played into clips says on the status line, once the set
/// has settled, that it cannot be heard, with the plain reason, never the error's own form (3916 A).
#[test]
fn an_edit_that_cannot_be_heard_while_playing_says_the_plain_reason() {
    let mut window = test_window();
    window.perform(choose(Command::Play));
    assert!(window.is_playing(), "Play plays the song");
    let reason = without_its_scales(&mut window.session.document);
    settle(&mut window);
    let said = named(MSG_LIVE_EDIT_NOT_HEARD, &[(fill::PROBLEM, reason.as_str().into())]);
    assert_eq!(window.session.status().text, said);
}

/// The pitches of the notes sent so far, in order.
fn pitches_sent((window, clock): &(UiWindow, TestClock)) -> Vec<i64> {
    let is_sent = |event: &&TimelineEvent| {
        event.kind == i64::from(NOTE_ON) && event.seconds <= clock.seconds()
    };
    let transport = window.session.playback.transport();
    transport.sent_events().iter().filter(is_sent).map(|event| event.number).collect()
}

/// A draw's third slot typed on its page while the song counts in, a note a bar, each raised by the draw's next slot,
/// is heard in the third bar, the notes already played staying.
#[test]
fn a_slot_of_a_draw_typed_while_the_song_plays_is_heard_at_its_next_note() {
    let start = || start_on_clock(window_of(Path::new(DRAWS_SET)));
    let (mut plain, mut typed) = (start(), start());
    play_on(&mut plain, IN_THE_FIRST_BAR);
    play_on(&mut typed, IN_THE_FIRST_BAR);
    let window = &mut typed.0;
    let address = PageAddress::Item { mode: SidebarMode::Draws, name: COUNTING_DRAW.to_string() };
    assert!(window.open(address), "the draw's page opens");
    window.session.navigation.trail_mut().top_mut().cursor = Some(Focus::GridCell);
    let (nine, raise, third) = ('9', 7, 2);
    for key in [Key::Right, Key::Right, Key::Character(nine)] {
        window.perform(UiUserInput::Key(key_stroke(key)));
    }
    settle(window);
    play_on(&mut plain, TO_THE_THIRD_COUNT);
    play_on(&mut typed, TO_THE_THIRD_COUNT);
    let (plain, typed) = (pitches_sent(&plain), pitches_sent(&typed));
    assert_eq!(typed[..third], plain[..third], "the first two notes: {typed:?}");
    assert_eq!(typed[third], plain[third] + raise, "9 in place of 2 raises the third note by 7");
}

/// The track's Mute stepped while the song plays, an edit of the music, is not taken at the next tick but once the set
/// has stayed unchanged for the settle, the song rendered again.
#[test]
fn a_music_edit_while_the_song_plays_is_heard_once_it_has_settled() {
    let mut reader = playing();
    reader.click(TEST_TRACK, UiClickCount::Double);
    reader.click_placed_button(Command::Settings);
    reader.click(MSG_MUTE_LABEL, UiClickCount::Single);
    let scores = scores_made(&reader);
    reader.press(Key::Enter);
    reader.tick();
    assert_eq!(scores_made(&reader), scores, "not rendered again before the settle");
    tick_past_settle(&mut reader);
    assert_eq!(scores_made(&reader), scores + 1, "rendered again once settled");
}
