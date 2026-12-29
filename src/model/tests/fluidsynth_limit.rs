// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The FluidSynth limit as a person meets it: one more melodic track given FluidSynth, unmuted or pasted as a copy is
//! refused under the limit's title, and each is taken while FluidSynth has a channel free; `[` and `]` on the Engine
//! field step over FluidSynth while it is full.

use llamatron_core::data::Data;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::addresses::{InstrumentRef, TrackRef};
use llamatron_model::commands::dialog::{Answer, DialogInput};
use llamatron_model::commands::operation::Target;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::file::constants::file_format::SoundEngineWords;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::fluidsynth_tracks::{fluidsynth_limit, MOST_FLUIDSYNTH_TRACKS};
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::clipboard::{
    ArrangeItem, ArrangePlace, CopiedPatterns, Taking, CUT, PASTE,
};
use llamatron_model::objects::track::MUTE;
use llamatron_model::objects::track_type::TrackType;
use llamatron_strings::errors::ERR_FLUIDSYNTH_LIMIT_TITLE;
use llamatron_synthesis::constants::systems::{HAS_EXTERNAL_MIDI, HOSTS_PLUGINS};

use crate::list_operations::add_track;
use crate::operations::{apply, first_prompt, one_song_set, GLOBAL, SONG};

/// A set whose song has as many melodic tracks through FluidSynth as FluidSynth has channels, the first of them
/// returned, and one melodic track more on another engine, returned second.
fn full_set() -> Option<(Setlist, TrackId, TrackId)> {
    let mut set = one_song_set()?;
    let mut tracks = set.song(SONG)?.track_ids();
    while tracks.len() <= MOST_FLUIDSYNTH_TRACKS {
        tracks.push(add_track(&mut set, TrackType::Normal)?);
    }
    let (more, full) = tracks.split_last()?;
    for track in full {
        give_engine(&mut set, *track, SoundEngine::Fluidsynth).ok()?;
    }
    Some((set, *full.first()?, *more))
}

/// A track's instrument given an engine, as its Engine field stores a choice.
fn give_engine(set: &mut Setlist, track: TrackId, engine: SoundEngine) -> Result<(), Refused> {
    let instrument = InstrumentRef { name: InstrumentOwner { song: SONG, track }.key() };
    let chosen = SOUND_ENGINE.kind().to_plain(&engine).into_data();
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    instrument.write(&mut scope, SOUND_ENGINE.id(), chosen)
}

/// A person's edit of a track's Engine field, such as `]`, stored as the field stores it.
fn edit_engine(set: &mut Setlist, track: TrackId, edit: FieldEdit<'_>) -> Result<(), Refused> {
    let instrument = InstrumentRef { name: InstrumentOwner { song: SONG, track }.key() };
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    llamatron_model::addresses::addressed::SettingRows::edit(
        &instrument,
        &mut scope,
        SOUND_ENGINE.id(),
        edit,
    )
}

/// The engine a track's instrument holds itself; None where it leaves it out.
fn engine_of(set: &Setlist, track: TrackId) -> Option<Data> {
    let instrument = InstrumentRef { name: InstrumentOwner { song: SONG, track }.key() };
    instrument.stored_value(ReadScope::new(set, &GLOBAL, SONG)?, SOUND_ENGINE.id())
}

/// An engine as a track's instrument holds it.
fn held(engine: SoundEngine) -> Option<Data> {
    SOUND_ENGINE.kind().to_plain(&engine).into_data()
}

/// A track's Mute field given a value, as the field stores it.
fn store_mute(set: &mut Setlist, track: TrackId, muted: Data) -> Result<(), Refused> {
    let mut global = GlobalSettings::new();
    let mut scope = EditScope::new(set, &mut global, SONG.to_string());
    TrackRef { id: track }.write(&mut scope, MUTE.id(), Some(muted))
}

/// A track muted.
fn mute(set: &mut Setlist, track: TrackId) -> Result<(), Refused> {
    store_mute(set, track, Data::Bool(true))
}

/// A track unmuted.
fn unmute(set: &mut Setlist, track: TrackId) -> Result<(), Refused> {
    store_mute(set, track, Data::Bool(false))
}

/// Paste of a copy of a track, after it.
fn copy_of(set: &Setlist, track: TrackId) -> Option<Target> {
    let place = ArrangePlace::Track(track);
    let item = ArrangeItem::of(set.song(SONG)?, place)?;
    Some(Target::Paste { item, taking: Taking::Copy, after: place })
}

#[test]
fn fluidsynth_given_to_one_more_melodic_track_is_refused_under_the_limits_title() {
    let (mut set, _, more) = full_set().expect("a full set");
    let refused = give_engine(&mut set, more, SoundEngine::Fluidsynth);
    let title = refused.as_ref().err().and_then(|refusal| refusal.title);
    assert_eq!(title, Some(ERR_FLUIDSYNTH_LIMIT_TITLE));
    assert_eq!(refused, Err(fluidsynth_limit()));
}

/// The engine just before FluidSynth in the Engine field's order, by name: Plugin where the system hosts plugins, else
/// MIDI where it has external MIDI, else Off.
fn engine_before_fluidsynth() -> SoundEngine {
    if HOSTS_PLUGINS {
        SoundEngine::Plugin
    } else if HAS_EXTERNAL_MIDI {
        SoundEngine::Midi
    } else {
        SoundEngine::Off
    }
}

#[test]
fn stepping_the_engine_up_steps_over_fluidsynth_while_it_has_no_channel_left() {
    let (mut set, _, more) = full_set().expect("a full set");
    assert_eq!(give_engine(&mut set, more, engine_before_fluidsynth()), Ok(()));
    let up = 1;
    assert_eq!(edit_engine(&mut set, more, FieldEdit::Step(up)), Ok(()));
    assert_eq!(engine_of(&set, more), held(SoundEngine::Synth));
}

#[test]
fn stepping_the_engine_down_steps_over_fluidsynth_while_it_has_no_channel_left() {
    let (mut set, _, more) = full_set().expect("a full set");
    assert_eq!(give_engine(&mut set, more, SoundEngine::Synth), Ok(()));
    let down = -1;
    assert_eq!(edit_engine(&mut set, more, FieldEdit::Step(down)), Ok(()));
    assert_eq!(engine_of(&set, more), held(engine_before_fluidsynth()));
}

#[test]
fn stepping_the_engine_takes_fluidsynth_while_it_has_a_channel_free() {
    let (mut set, first, more) = full_set().expect("a full set");
    assert_eq!(mute(&mut set, first), Ok(()));
    assert_eq!(give_engine(&mut set, more, engine_before_fluidsynth()), Ok(()));
    let up = 1;
    assert_eq!(edit_engine(&mut set, more, FieldEdit::Step(up)), Ok(()));
    assert_eq!(engine_of(&set, more), held(SoundEngine::Fluidsynth));
}

#[test]
fn choosing_fluidsynth_in_the_engine_picker_with_no_channel_left_is_refused_under_the_limits_title()
{
    let (mut set, _, more) = full_set().expect("a full set");
    assert_eq!(give_engine(&mut set, more, SoundEngine::Midi), Ok(()));
    let fluidsynth = SoundEngineWords::FLUIDSYNTH;
    let refused = edit_engine(&mut set, more, FieldEdit::Choose(Some(fluidsynth)));
    let title = refused.as_ref().err().and_then(|refusal| refusal.title);
    assert_eq!(title, Some(ERR_FLUIDSYNTH_LIMIT_TITLE));
    assert_eq!(refused, Err(fluidsynth_limit()));
    assert_eq!(engine_of(&set, more), held(SoundEngine::Midi));
}

#[test]
fn fluidsynth_is_given_once_a_track_using_it_is_muted() {
    let (mut set, first, more) = full_set().expect("a full set");
    assert_eq!(mute(&mut set, first), Ok(()));
    assert_eq!(give_engine(&mut set, more, SoundEngine::Fluidsynth), Ok(()));
}

#[test]
fn unmuting_one_more_melodic_fluidsynth_track_is_refused_under_the_limits_title() {
    let (mut set, first, more) = full_set().expect("a full set");
    assert_eq!(mute(&mut set, first), Ok(()));
    assert_eq!(give_engine(&mut set, more, SoundEngine::Fluidsynth), Ok(()));
    assert_eq!(unmute(&mut set, first), Err(fluidsynth_limit()));
    assert_eq!(mute(&mut set, more), Ok(()));
    assert_eq!(unmute(&mut set, first), Ok(()));
}

#[test]
fn a_copy_of_a_fluidsynth_track_past_the_limit_is_refused_before_its_question_and_on_paste() {
    let (mut set, first, _) = full_set().expect("a full set");
    let paste = copy_of(&set, first).expect("the track copied");
    let asked = first_prompt(&set, &PASTE, paste.clone());
    assert_eq!(asked, Err(fluidsynth_limit()));
    let tracks_before = set.song(SONG).map(|song| song.track_ids().len());
    let answers = vec![Answer::Word(CopiedPatterns::Same.label())];
    let pasted = apply(&mut set, &PASTE, paste, answers);
    assert_eq!(pasted.map(|_| ()), Err(fluidsynth_limit()));
    assert_eq!(set.song(SONG).map(|song| song.track_ids().len()), tracks_before);
}

#[test]
fn a_copy_of_a_fluidsynth_track_with_a_channel_free_asks_what_its_clips_play_and_is_pasted() {
    let (mut set, first, _) = full_set().expect("a full set");
    let second = set.song(SONG).and_then(|song| song.track_ids().get(1).copied());
    assert_eq!(mute(&mut set, second.expect("a second track")), Ok(()));
    let paste = copy_of(&set, first).expect("the track copied");
    let asked = first_prompt(&set, &PASTE, paste.clone());
    let input = asked.ok().flatten().and_then(|dialog| dialog.inputs.into_iter().next());
    assert!(matches!(input, Some(DialogInput::Choice(_))));

    let tracks_before = set.song(SONG).map_or(0, |song| song.track_ids().len());
    let answers = vec![Answer::Word(CopiedPatterns::Same.label())];
    assert!(apply(&mut set, &PASTE, paste, answers).is_ok());
    let one_more = 1;
    let tracks_after = set.song(SONG).map_or(0, |song| song.track_ids().len());
    assert_eq!(tracks_after, tracks_before + one_more);
}

/// A FluidSynth track cut frees its channel; another track given the channel leaves none for the cut one, whose Paste
/// is then refused as a copy's is, and taken once a channel is free again.
#[test]
fn a_cut_fluidsynth_track_is_pasted_back_only_while_a_channel_is_free() {
    let (mut set, first, more) = full_set().expect("a full set");
    let place = ArrangePlace::Track(first);
    let item = ArrangeItem::of(set.song(SONG).expect("the song"), place).expect("the track");
    let cut = Target::Arranged { place, is_playing: false };
    apply(&mut set, &CUT, cut, Vec::new()).expect("the track cut");
    assert_eq!(give_engine(&mut set, more, SoundEngine::Fluidsynth), Ok(()));
    let paste = Target::Paste { item, taking: Taking::Cut, after: ArrangePlace::Track(more) };
    let refused = apply(&mut set, &PASTE, paste.clone(), Vec::new());
    assert_eq!(refused.map(|_| ()), Err(fluidsynth_limit()));
    assert_eq!(mute(&mut set, more), Ok(()));
    assert!(apply(&mut set, &PASTE, paste, Vec::new()).is_ok(), "a channel is free");
}
