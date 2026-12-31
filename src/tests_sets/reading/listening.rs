// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The instrument Listen plays a pattern through, and a kit pattern's rows, which are that instrument's voices.

use std::sync::LazyLock;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_midi::drums::{GmDrum, HIGHEST_GM_DRUM, LOWEST_GM_DRUM};
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::instrument::listened_instrument::{
    listened_instrument, ListenInstrument,
};
use llamatron_model::objects::instrument::owner::instrument_label;
use llamatron_model::objects::pattern::kit_rows::kit_rows;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song;
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::importing::MSG_DRUM_NAMES;
use llamatron_strings::spoken::capitalized;
use llamatron_synthesis::constants::file_format::MECHADRUM_SOUNDS;
use llamatron_synthesis::synth::oscillators::kit::text::MSG_KIT_VOICE_NAMES;
use llamatron_tests_sets::test_names::{BEAT, LEAD, SONG};
use llamatron_tests_sets::{read_set, track_id};

const BASS: &str = "bass track";
const SHARED: &str = "shared tune";
const BASS_LINE: &str = "bass line";
const UNUSED: &str = "unused tune";
const UNUSED_BEAT: &str = "unused beat";
const DEFAULT: &str = "default track";
const SAMPLED_BEAT: &str = "sampled beat";

/// The global settings every scope here reads, as they start.
static GLOBAL: LazyLock<GlobalSettings> = LazyLock::new(GlobalSettings::new);

fn listening() -> Setlist {
    read_set("pages/listening.yml")
}

fn scope(setlist: &Setlist) -> ReadScope<'_> {
    ReadScope::new(setlist, &GLOBAL, SONG).expect("the set has its song")
}

/// The track whose instrument Listen plays a pattern through, or None for a new track's.
fn heard_track(setlist: &Setlist, pattern: &str, opened: Option<&str>) -> Option<String> {
    let scope = scope(setlist);
    let opened = opened.map(|track| track_id(scope.song(), track));
    match listened_instrument(scope, pattern, opened) {
        ListenInstrument::Held(key) => Some(instrument_label(setlist, &key)),
        ListenInstrument::New(_) | ListenInstrument::Trial => None,
    }
}

#[test]
fn a_pattern_is_heard_through_the_first_track_that_plays_it() {
    let setlist = listening();
    let heard = |pattern| heard_track(&setlist, pattern, None);
    assert_eq!(heard(SHARED).as_deref(), Some(LEAD));
    assert_eq!(heard(BASS_LINE).as_deref(), Some(BASS));
}

#[test]
fn a_pattern_opened_from_a_clip_is_heard_through_its_track() {
    let heard = heard_track(&listening(), SHARED, Some(BASS));
    assert_eq!(heard.as_deref(), Some(BASS));
}

#[test]
fn a_pattern_no_track_plays_is_heard_through_a_default_of_its_kind() {
    let setlist = listening();
    let heard = |pattern| heard_track(&setlist, pattern, None);
    assert_eq!(heard(UNUSED).as_deref(), Some(DEFAULT));
    assert_eq!(
        listened_instrument(scope(&setlist), UNUSED_BEAT, None),
        ListenInstrument::New(TrackType::Drum)
    );
}

#[test]
fn a_pattern_no_track_plays_is_heard_through_a_new_tracks_sound_without_a_default() {
    let mut setlist = listening();
    let song = setlist.song_mut(SONG).expect("the set has its song");
    song.set(&song::PREVIEW_INSTRUMENT, None).expect("no preview instrument");
    assert_eq!(
        listened_instrument(scope(&setlist), UNUSED, None),
        ListenInstrument::New(TrackType::Normal)
    );
}

/// What General MIDI calls a drum sound, as a kit's row shows it.
fn gm_name(sound: i64) -> String {
    let found = MSG_DRUM_NAMES.iter().find(|(number, _)| *number == sound);
    found.map_or(sound.to_string(), |(_, name)| capitalized(name))
}

fn kit_row_names(pattern: &str) -> Vec<String> {
    let setlist = read_set("pages/kits.yml");
    let rows = kit_rows(scope(&setlist), pattern, None);
    rows.into_iter().map(|row| row.name).collect()
}

#[test]
fn a_built_in_kits_rows_are_its_voices_and_the_other_sounds_hit() {
    let shown = kit_row_names(BEAT);
    let voices = MECHADRUM_SOUNDS.len();
    assert_eq!(shown[..voices], MSG_KIT_VOICE_NAMES);
    assert_eq!(shown[voices..], [gm_name(HIGHEST_GM_DRUM)]);
}

#[test]
fn any_other_kits_rows_are_general_midis_drums() {
    let shown = kit_row_names(SAMPLED_BEAT);
    assert_eq!(shown.len() as i64, HIGHEST_GM_DRUM - LOWEST_GM_DRUM + 1);
    assert!(shown.contains(&gm_name(GmDrum::COWBELL)));
}
