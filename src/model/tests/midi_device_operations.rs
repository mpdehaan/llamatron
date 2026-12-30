// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a track sets of its MIDI device, and what choosing, saving and deleting devices does to the track, to the
//! computer's devices and to the other tracks that play them.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::addresses::{DeviceRef, InstrumentRef};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, DEVICE, KEYSWITCH_LEAD, SOUND_ENGINE};
use llamatron_model::objects::midi_devices::operations::{
    DELETE_DEVICE, SAVE_DEVICE, START_DEVICE,
};
use llamatron_model::objects::midi_devices::settings::{
    InputWidth, AUDIO_INPUT, FIRST_INPUT, GAIN, INPUTS, LATENCY, MIDI_CHANNEL, MIDI_DEVICE, NAME,
};
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::objects::setlist::Setlist;

use crate::operations::{one_song_set, SONG};

const BASS_SYNTH: &str = "Bass synth";
const LEAD_SYNTH: &str = "Lead synth";
const PORT: &str = "USB MIDI Port 1";
const OTHER_PORT: &str = "USB MIDI Port 2";
const INTERFACE: &str = "Interface";
const SEED: i128 = 7;
/// How many tracks play one device, in the tests of what a change of it does to them.
const SHARING_TRACKS: usize = 2;

/// The names of the songs that the tests' tracks are in, one a song, since a song plays a device through one track.
const TRACK_SONGS: [&str; 3] = ["first song", "second song", "third song"];

/// A set of tracks whose engine is MIDI, each in a song of its own, on a computer with MIDI devices of its own.
struct Studio {
    set: Setlist,
    global: GlobalSettings,
    tracks: Vec<String>,
}

#[expect(clippy::expect_used, reason = "the tests' set has each track, and takes each edit")]
impl Studio {
    /// Some tracks, on a computer where devices of some names are set up on the first port.
    fn new(track_count: usize, devices: &[&str]) -> Studio {
        let mut set = one_song_set().expect("a set of one song");
        let mut global = GlobalSettings::new();
        for name in devices {
            let device = MidiDevice::new(name, PORT);
            global.midi_devices_mut().save(None, device).expect("the device is saved");
        }
        let added = |song: &&str| {
            set.add_starting_song(song).expect("a song is added");
            let track = set.song(song).expect("the song").track_ids()[0];
            InstrumentOwner { song, track }.key()
        };
        let tracks: Vec<String> = TRACK_SONGS.iter().take(track_count).map(added).collect();
        let mut studio = Studio { set, global, tracks };
        for track in 0..track_count {
            studio.change_track(track, |own| own.set(&SOUND_ENGINE, Some(SoundEngine::Midi)));
        }
        studio
    }

    /// What is done to the set and the computer's devices together.
    fn edit<T>(&mut self, change: impl FnOnce(&mut EditScope<'_>) -> T) -> T {
        change(&mut EditScope::new(&mut self.set, &mut self.global, SONG.to_string()))
    }

    fn change_track(
        &mut self,
        track: usize,
        change: impl FnOnce(&mut Instrument) -> Result<(), ValueError>,
    ) {
        let instrument = InstrumentRef { name: self.tracks[track].clone() };
        self.edit(|edited| instrument.change_in(edited, change)).expect("the track takes it");
    }

    /// A device chosen for a track as its Device field chooses it, or none.
    fn choose(&mut self, track: usize, device: Option<&str>) {
        self.change_track(track, |own| {
            own.choose_device(device.map(str::to_string));
            Ok(())
        });
    }

    /// A setting of a track's device changed as its field on the track's page changes it.
    fn change_device(
        &mut self,
        track: usize,
        change: impl FnOnce(&mut MidiDevice) -> Result<(), ValueError>,
    ) {
        let device = DeviceRef { instrument: self.tracks[track].clone() };
        self.edit(|edited| device.change_in(edited, change)).expect("the device takes it");
    }

    /// The Name on a track's page changed, not saved yet.
    fn change_name(&mut self, track: usize, name: &str) {
        self.change_device(track, |device| device.set(&NAME, Some(name.to_string())));
    }

    /// One of the page's buttons pressed, its question answered with YES.
    fn press(&mut self, track: usize, button: &Operation) -> Result<(), Refused> {
        let request = Request::new(Target::Instrument(self.tracks[track].clone()));
        let mut random = MersenneTwister::new(Seed::Whole(SEED));
        self.edit(|edited| button.apply(edited, &request, &mut random)).map(|_| ())
    }

    fn track(&self, track: usize) -> &Instrument {
        self.set.instrument(&self.tracks[track]).expect("the track's instrument")
    }

    /// The device that a track names.
    fn named(&self, track: usize) -> Option<String> {
        self.track(track).own(&DEVICE)
    }

    /// The device as a track plays it.
    fn played(&self, track: usize) -> MidiDevice {
        self.track(track).midi_device(self.global.midi_devices()).into_owned()
    }

    fn can_save(&self, track: usize) -> bool {
        self.track(track).can_save_device(self.global.midi_devices())
    }

    fn saved(&self, name: &str) -> Option<&MidiDevice> {
        self.global.midi_devices().device(name)
    }

    fn device_names(&self) -> Vec<String> {
        self.global.midi_devices().names()
    }

    /// The question that Delete asks on a track's page; none where it asks nothing.
    fn delete_question(&self, track: usize) -> Option<String> {
        let scope = ReadScope::new(&self.set, &self.global, SONG)?;
        let request = Request::new(Target::Instrument(self.tracks[track].clone()));
        let asked = DELETE_DEVICE.dialog(scope, &request).expect("not refused");
        asked.map(|dialog| dialog.message.concat())
    }
}

/// Every setting of a device but its name, moved.
fn set_everything(device: &mut MidiDevice) -> Result<(), ValueError> {
    let (channel, latency, gain, second_pair) = (3, 12, -6, 3);
    device.set(&MIDI_DEVICE, Some(OTHER_PORT.to_string()))?;
    device.set(&MIDI_CHANNEL, Some(channel))?;
    device.set(&LATENCY, Some(latency))?;
    device.set(&AUDIO_INPUT, Some(INTERFACE.to_string()))?;
    device.set(&INPUTS, Some(InputWidth::Stereo))?;
    device.set(&FIRST_INPUT, Some(second_pair))?;
    device.set(&GAIN, Some(gain))
}

/// With no Device chosen each setting can be set: the track plays them, and the set saves them with the track.
#[test]
fn a_track_plays_what_is_set_with_no_device_chosen() {
    let mut studio = Studio::new(1, &[]);
    assert!(!studio.track(0).plays_midi_device(), "nothing is set yet");
    studio.change_device(0, set_everything);
    assert!(studio.track(0).plays_midi_device());
    let mut expected = MidiDevice::new("", OTHER_PORT);
    set_everything(&mut expected).expect("the settings");
    assert_eq!(studio.played(0).get(&GAIN), expected.get(&GAIN));
    assert_eq!(studio.played(0).input_numbers(), expected.input_numbers());

    let read = Setlist::from_data(&studio.set.to_data()).expect("the set reads back");
    let reopened = read.instrument(&studio.tracks[0]).expect("the track's instrument");
    let devices = studio.global.midi_devices();
    assert_eq!(reopened.midi_device(devices), studio.track(0).midi_device(devices));
}

/// Save takes a name: with one it adds what the track set as a device of that name, which the track then names with no
/// change of its own.
#[test]
fn saving_with_a_name_adds_the_device_and_chooses_it() {
    let mut studio = Studio::new(SHARING_TRACKS, &[]);
    studio.change_device(0, set_everything);
    assert!(!studio.can_save(0), "it has no name");
    assert!(studio.press(0, &SAVE_DEVICE).is_err());
    studio.change_name(0, BASS_SYNTH);
    assert!(studio.can_save(0));
    let played = studio.played(0);
    studio.press(0, &SAVE_DEVICE).expect("the device is saved");
    assert_eq!(studio.saved(BASS_SYNTH), Some(&played));
    assert_eq!(studio.named(0).as_deref(), Some(BASS_SYNTH));
    assert_eq!(studio.played(0), played);
    assert!(!studio.can_save(0), "nothing is changed");
    assert_eq!(studio.named(1), None, "another track is as it was");
}

/// A setting changed is this track's alone until Save, which gives it to every track that names the device.
#[test]
fn a_setting_changed_is_the_tracks_own_until_it_is_saved() {
    let mut studio = Studio::new(SHARING_TRACKS, &[BASS_SYNTH]);
    for track in 0..SHARING_TRACKS {
        studio.choose(track, Some(BASS_SYNTH));
        assert!(!studio.can_save(track));
    }
    let latency = 12;
    studio.change_device(0, |device| device.set(&LATENCY, Some(latency)));
    assert!(studio.can_save(0));
    assert_eq!(studio.played(0).get(&LATENCY), latency);
    assert_eq!(studio.played(1).get(&LATENCY), LATENCY.default_value());
    studio.press(0, &SAVE_DEVICE).expect("the device is saved");
    assert_eq!(studio.saved(BASS_SYNTH).map(|device| device.get(&LATENCY)), Some(latency));
    assert_eq!(studio.played(1).get(&LATENCY), latency);
    assert!(!studio.can_save(0));
}

/// A setting put back to what the device saves is no change.
#[test]
fn a_setting_put_back_leaves_nothing_to_save() {
    let mut studio = Studio::new(1, &[BASS_SYNTH]);
    studio.choose(0, Some(BASS_SYNTH));
    let before = studio.track(0).clone();
    studio.change_device(0, set_everything);
    studio.change_device(0, |device| {
        *device = MidiDevice::new(BASS_SYNTH, PORT);
        Ok(())
    });
    assert_eq!(studio.track(0), &before);
}

/// The Device chosen again, or another one, drops what the track set.
#[test]
fn choosing_a_device_loads_its_saved_settings() {
    for chosen in [BASS_SYNTH, LEAD_SYNTH] {
        let mut studio = Studio::new(1, &[BASS_SYNTH, LEAD_SYNTH]);
        studio.choose(0, Some(BASS_SYNTH));
        studio.change_device(0, set_everything);
        studio.choose(0, Some(chosen));
        assert_eq!(Some(&studio.played(0)), studio.saved(chosen));
        assert!(!studio.can_save(0));
    }
}

/// Choosing none in place of a device leaves its settings as the track's own, with no name.
#[test]
fn choosing_no_device_leaves_its_settings_without_a_name() {
    let mut studio = Studio::new(1, &[BASS_SYNTH]);
    studio.choose(0, Some(BASS_SYNTH));
    studio.change_device(0, set_everything);
    let gain = studio.played(0).get(&GAIN);
    studio.choose(0, None);
    let played = studio.played(0);
    assert_eq!((played.own(&NAME), played.get(&GAIN)), (None, gain));
    assert_eq!(played.own(&MIDI_DEVICE).as_deref(), Some(OTHER_PORT));
    assert!(!studio.can_save(0), "it has no name");
}

/// Save under another name adds a device with the settings as the track plays them, which that track alone names. The
/// device before it stays as it was saved, or not set up where it was not, and every other track still names it.
#[test]
fn saving_under_another_name_adds_a_device_and_leaves_the_old_one() {
    for set_up in [vec![BASS_SYNTH], Vec::new()] {
        let mut studio = Studio::new(SHARING_TRACKS, &set_up);
        for track in 0..SHARING_TRACKS {
            studio.choose(track, Some(BASS_SYNTH));
        }
        let before = studio.saved(BASS_SYNTH).cloned();
        studio.change_device(0, set_everything);
        studio.change_name(0, LEAD_SYNTH);
        let (played, other_played) = (studio.played(0), studio.played(1));
        assert_eq!(studio.device_names(), set_up, "nothing is saved yet");
        studio.press(0, &SAVE_DEVICE).expect("the device is saved");
        assert_eq!(studio.device_names(), [set_up.as_slice(), &[LEAD_SYNTH]].concat());
        assert_eq!(studio.saved(LEAD_SYNTH), Some(&played));
        assert_eq!(studio.saved(BASS_SYNTH), before.as_ref());
        assert_eq!(studio.named(0).as_deref(), Some(LEAD_SYNTH));
        assert!(!studio.can_save(0), "nothing is changed");
        assert_eq!(studio.named(1).as_deref(), Some(BASS_SYNTH));
        assert_eq!(studio.played(1), other_played);
    }
}

/// The device's own name in other capitals is the same device: Save changes it in its place, and every track names it as
/// it is now spelled.
#[test]
fn saving_with_other_capitals_updates_the_device() {
    let mut studio = Studio::new(SHARING_TRACKS, &[BASS_SYNTH, LEAD_SYNTH]);
    for track in 0..SHARING_TRACKS {
        studio.choose(track, Some(BASS_SYNTH));
    }
    let recased = "BASS synth";
    studio.change_device(0, set_everything);
    studio.change_name(0, recased);
    let played = studio.played(0);
    studio.press(0, &SAVE_DEVICE).expect("the device is saved");
    assert_eq!(studio.device_names(), [recased, LEAD_SYNTH]);
    for track in 0..SHARING_TRACKS {
        assert_eq!(studio.named(track).as_deref(), Some(recased));
        assert_eq!(studio.played(track), played);
    }
}

/// The name of another device is refused, for a new device and for one saved before, and nothing changes.
#[test]
fn a_name_of_another_device_is_refused() {
    for chosen in [None, Some(LEAD_SYNTH)] {
        let mut studio = Studio::new(1, &[BASS_SYNTH, LEAD_SYNTH]);
        studio.choose(0, chosen);
        studio.change_name(0, "bass SYNTH");
        let before = studio.track(0).clone();
        assert!(studio.press(0, &SAVE_DEVICE).is_err(), "{chosen:?}");
        assert_eq!(studio.device_names(), [BASS_SYNTH, LEAD_SYNTH]);
        assert_eq!(studio.track(0), &before);
    }
}

/// New Device clears the block: no device is chosen and none of its settings is set, the track's own settings and the
/// device before it stay as they were, and there is nothing to save until a name is given.
#[test]
fn new_device_clears_the_settings_and_leaves_the_saved_device() {
    let mut studio = Studio::new(1, &[BASS_SYNTH]);
    let saved = studio.saved(BASS_SYNTH).cloned();
    studio.choose(0, Some(BASS_SYNTH));
    let lead = 25;
    studio.change_track(0, |own| own.set(&KEYSWITCH_LEAD, Some(lead)));
    studio.change_device(0, set_everything);
    studio.press(0, &START_DEVICE).expect("the block is cleared");
    assert_eq!(studio.named(0), None);
    let played = studio.played(0);
    assert_eq!(played.own(&NAME), None);
    assert_eq!(played.own(&MIDI_DEVICE), None);
    assert!(!played.has_audio_input());
    let numbers = (played.get(&MIDI_CHANNEL), played.get(&LATENCY), played.get(&GAIN));
    let defaults = (MIDI_CHANNEL.default_value(), LATENCY.default_value(), GAIN.default_value());
    assert_eq!(numbers, defaults);
    assert!(!studio.can_save(0));
    assert_eq!(studio.track(0).get(&KEYSWITCH_LEAD), lead);
    assert_eq!((studio.device_names().len(), studio.saved(BASS_SYNTH).cloned()), (1, saved));

    studio.change_name(0, LEAD_SYNTH);
    studio.press(0, &SAVE_DEVICE).expect("the new device is saved");
    assert_eq!(studio.device_names(), [BASS_SYNTH, LEAD_SYNTH]);
    assert_eq!(studio.named(0).as_deref(), Some(LEAD_SYNTH));
}

/// Delete asks by the saved device's name, then takes the device out of the list, and leaves every track that named it
/// with none and nothing set, a track on another device as it was.
#[test]
fn deleting_a_device_takes_it_off_every_track() {
    let other = SHARING_TRACKS;
    let mut studio = Studio::new(SHARING_TRACKS + 1, &[BASS_SYNTH, LEAD_SYNTH]);
    for track in 0..SHARING_TRACKS {
        studio.choose(track, Some(BASS_SYNTH));
    }
    studio.choose(other, Some(LEAD_SYNTH));
    studio.change_name(0, "not saved");
    let asked = studio.delete_question(0);
    assert_eq!(asked.as_deref(), Some("Delete global settings for Bass synth?"));
    studio.press(0, &DELETE_DEVICE).expect("the device is deleted");
    assert_eq!(studio.device_names(), [LEAD_SYNTH]);
    for track in 0..SHARING_TRACKS {
        assert_eq!(studio.named(track), None);
        assert!(!studio.track(track).plays_midi_device(), "track {track} plays no device");
    }
    assert_eq!(studio.named(other).as_deref(), Some(LEAD_SYNTH));
    assert_eq!(studio.delete_question(0), None, "there is no device to delete");
}

/// On a computer where a track's device is not set up, what the set saves of the track's own changes still plays, and
/// Save sets the device up.
#[test]
fn a_device_that_is_not_set_up_plays_the_tracks_own_changes() {
    let mut studio = Studio::new(1, &[BASS_SYNTH]);
    studio.choose(0, Some(BASS_SYNTH));
    studio.change_device(0, set_everything);
    studio.global = GlobalSettings::new();
    let played = studio.played(0);
    assert_eq!(played.own(&MIDI_DEVICE).as_deref(), Some(OTHER_PORT));
    assert_eq!(played.own(&NAME).as_deref(), Some(BASS_SYNTH));
    studio.press(0, &SAVE_DEVICE).expect("the device is saved");
    assert_eq!(studio.saved(BASS_SYNTH), Some(&played));
}
