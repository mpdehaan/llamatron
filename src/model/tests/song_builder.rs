// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song built through the model's own operations, as the song wizard builds one, is a song the set holds whole: its
//! scale, its tracks with their instruments, its patterns with their steps, its scenes marked as sections, and its
//! clips playing their patterns through their chains.

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::edits::NewTrack;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::named::{Chain, GeneratorSettings, NamedScale};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song_builder::{NewClip, SongBuilder};
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::file_format::{
    ClipSlotSetting, InstrumentSetting, Row, ScaleKind, SceneSetting, Section, SectionKind,
    SongSetting,
};
use llamatron_names::generator_names;

const SONG: &str = "a made song";
const SCALE: &str = "home key";
const ROOT: &str = "E";
const TEMPO: i64 = 128;
const BASS: &str = "low line";
const KICK: &str = "kick drum";
const SNARE: &str = "snare drum";
const BASS_SOUND: i64 = 34;
const RIFF: &str = "main riff";
const BEAT: &str = "main beat";
const VERSE: &str = "verse 1";
const CHORUS: &str = "chorus 1";
const BASSIST: &str = "the bassist";
const EIGHTHS_IN_A_BAR: i128 = 8;
const BASS_PLAYER: &str = "bass player";
const GENRE: &str = "Rock";
const SUBGENRE: &str = "arena rock";

/// A song of a bass and a split drum kit, two scenes and a riff whose first step is the scale's first degree.
#[cfg(test)]
fn made_song() -> Setlist {
    let set = Setlist::empty().expect("an empty set");
    let mut builder = SongBuilder::start(&set, SONG, TEMPO).expect("the song is added");
    let scale = NamedScale::of(ROOT, ScaleKind::MAJOR).expect("the scale is one the set takes");
    builder.add_scale(SCALE, scale).expect("the scale is added");
    builder.set_song_value(SongSetting::SCALE, Some(Data::text(SCALE)));
    let tracks = [
        (
            BASS,
            TrackKind::Normal,
            Instrument::general_midi(Some(BASS_SOUND)),
        ),
        (KICK, TrackKind::Drum, Instrument::general_midi(None)),
        (SNARE, TrackKind::Drum, Instrument::through_track(KICK)),
    ];
    for (name, kind, instrument) in &tracks {
        let track = NewTrack {
            name,
            place: None,
            kind: *kind,
        };
        builder
            .add_track(&track, instrument)
            .expect("the track is added");
    }
    let steps = EIGHTHS_IN_A_BAR as i64;
    let eighth = Rational::new(1, EIGHTHS_IN_A_BAR);
    let mut riff = Pattern::blank(steps, Some(BASS), TrackKind::Normal, eighth).expect("a riff");
    let first_degree = 1;
    riff.set_value(Row::DEGREE, 0, Some(Data::whole(first_degree)))
        .expect("the step takes a degree");
    builder.add_pattern(RIFF, riff).expect("the riff is added");
    let beat = Pattern::blank(steps, Some(KICK), TrackKind::Drum, eighth).expect("a beat");
    builder.add_pattern(BEAT, beat).expect("the beat is added");
    let bassist = GeneratorSettings::of_kind(generator_names::MUSICIAN).expect("a musician");
    builder
        .add_generator(generator_names::MUSICIANS, BASSIST, bassist)
        .expect("the musician is added");
    let mut chain = Chain::default();
    chain.add_step(generator_names::MUSICIAN, BASSIST);
    builder
        .add_chain(BASS_PLAYER, chain)
        .expect("the chain is added");
    builder.set_style(GENRE, SUBGENRE);
    let times = 4;
    for (scene, section) in [(VERSE, SectionKind::VERSE), (CHORUS, SectionKind::CHORUS)] {
        let index = builder
            .add_scene(scene, Some(section))
            .expect("the scene is added");
        let riff_clip = NewClip {
            pattern: RIFF,
            repeat: times,
            chains: &[BASS_PLAYER],
        };
        builder
            .put_clip(index, BASS, &riff_clip)
            .expect("the clip is put");
        let beat_clip = NewClip {
            pattern: BEAT,
            repeat: times,
            chains: &[],
        };
        builder
            .put_clip(index, KICK, &beat_clip)
            .expect("the clip is put");
    }
    builder.finish().expect("the set holds the song")
}

#[test]
fn the_made_song_holds_its_tracks_in_order_with_their_instruments() {
    let set = made_song();
    let song = set.song(SONG).expect("the song");
    assert_eq!(song.track_names(), vec![BASS, KICK, SNARE]);
    let snare = song.track(SNARE).expect("the snare track").own_instrument();
    assert_eq!(
        snare.stored_value(InstrumentSetting::TRACK),
        Some(&Data::text(KICK))
    );
    let bass = song.track(BASS).expect("the bass track").own_instrument();
    assert_eq!(
        bass.stored_value(InstrumentSetting::GM_SOUND),
        Some(&Data::whole(BASS_SOUND))
    );
}

#[test]
fn the_made_song_marks_each_scene_as_its_section_and_plays_its_clips() {
    let set = made_song();
    let song = set.song(SONG).expect("the song");
    let sections: Vec<Option<&Data>> = song
        .scenes()
        .iter()
        .map(|scene| scene.stored_value(SceneSetting::SECTION))
        .collect();
    let verse = Data::text(SectionKind::VERSE);
    let chorus = Data::text(SectionKind::CHORUS);
    assert_eq!(sections, vec![Some(&verse), Some(&chorus)]);
    let first = &song.scenes()[0];
    let clip = first.clip_slot(BASS).expect("the bass clip");
    assert_eq!(clip.pattern_names(), vec![RIFF.to_string()]);
    let chains = Data::List(vec![Data::text(BASS_PLAYER)]);
    assert_eq!(clip.stored_value(ClipSlotSetting::CHAINS), Some(&chains));
}

#[test]
fn the_made_song_holds_its_style_and_its_players_chain() {
    let set = made_song();
    let song = set.song(SONG).expect("the song");
    assert_eq!(
        song.stored_value(SongSetting::SUBGENRE),
        Some(&Data::text(SUBGENRE))
    );
    let chain = set.chain(BASS_PLAYER).expect("the chain");
    let step = (generator_names::MUSICIAN.to_string(), BASSIST.to_string());
    assert_eq!(chain.steps(), &[step]);
    let musician = set.generator(generator_names::MUSICIANS, BASSIST);
    assert!(musician.is_some());
}

#[test]
fn the_made_song_keeps_its_patterns_steps_and_its_scale() {
    let set = made_song();
    let riff = set.pattern(RIFF).expect("the riff");
    let degrees = riff.row(Row::DEGREE).expect("the riff's degrees");
    assert_eq!(degrees[0], Data::whole(1));
    let song = set.song(SONG).expect("the song");
    assert_eq!(song.scale_name().as_deref(), Some(SCALE));
}

#[test]
fn a_second_song_finds_every_name_taken_and_is_given_the_next_free_one() {
    let set = made_song();
    assert!(SongBuilder::start(&set, SONG, TEMPO).is_err());
    let second = SongBuilder::free_song_name(&set, SONG);
    assert_eq!(second, format!("{SONG}-2"));
    let mut builder = SongBuilder::start(&set, &second, TEMPO).expect("the second song is added");
    let eighth = Rational::new(1, EIGHTHS_IN_A_BAR);
    let steps = EIGHTHS_IN_A_BAR as i64;
    let riff = Pattern::blank(steps, Some(BASS), TrackKind::Normal, eighth).expect("a riff");
    assert!(builder.add_pattern(RIFF, riff.clone()).is_err());
    let free = builder.free_name(Section::PATTERNS, RIFF);
    assert_eq!(free, format!("{RIFF}-2"));
    builder
        .add_pattern(&free, riff)
        .expect("the riff is added under its free name");
    let made = builder.finish().expect("the set holds both songs");
    assert_eq!(made.song_names(), vec![SONG, second.as_str()]);
}
