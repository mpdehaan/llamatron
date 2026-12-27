// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Makes a style's songs from seeds as the song wizard's Apply does, every choice left to the style, and reads each as
//! it is heard: the chart the song was written from beside every note the engine plays.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::time::TimeUnit;
use llamatron_document::Document;
use llamatron_engine::realizer::grid::{ExportedSong, ExportedTrack};
use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::timing::timed_events;
use llamatron_math::Rational;
use llamatron_model::objects::generators::constants::generators::TIMING;
use llamatron_model::objects::generators::timing::TimingPart;
use llamatron_model::objects::scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_model::values::note::semitones_above_c;
use llamatron_song_writing::band::{Intensity, MemberStyle, RhythmPlayer, STATES};
use llamatron_song_writing::band_choices::BandMember;
use llamatron_song_writing::chart::{Chart, Section};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_song_writing::writing::drummer::tracks_needed;
use llamatron_strings::named;
use llamatron_strings::song_wizard::MSG_WIZARD_CHORDS_TRACK;
use llamatron_strings::text::fill;

use super::constants::{DRUMMER, SONG_NAME};
use super::heard::{
    ClipSound, DeclaredStates, HeardClip, HeardSection, HeardSong, SongNote, SongPlan, StyleSongs,
    TrackRole,
};
use super::text::{MSG_KEY_AND_SCALE, MSG_NOT_MADE};
use crate::sound_levels::levels::SongLevels;

/// Whether a song's notes are read alone, or its sound too, for which it is played offline.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Listening {
    Notes,
    Sound,
}

/// A style's songs from seeds 1 to a count; or why one was not made.
pub(super) fn songs_of(
    style: &'static Subgenre,
    count: i64,
    listening: Listening,
) -> Result<StyleSongs, String> {
    let songs: Result<Vec<HeardSong>, String> = (1..=count)
        .map(|seed| song_of(style, seed, listening))
        .collect();
    Ok(StyleSongs {
        genre: style.genre,
        name: style.name,
        states: states_of(style),
        songs: songs?,
    })
}

/// The song a style makes from a seed; or why it was not made, with the song's name.
pub(super) fn song_of(
    style: &'static Subgenre,
    seed: i64,
    listening: Listening,
) -> Result<HeardSong, String> {
    song(style, seed, listening).map_err(|problem| {
        let song = [
            (fill::NAME, style.name.into()),
            (fill::NUMBER, seed.into()),
            (fill::PROBLEM, problem.as_str().into()),
        ];
        named(MSG_NOT_MADE, &song)
    })
}

/// The states a style's players and drummer declare.
fn states_of(style: &Subgenre) -> Vec<DeclaredStates> {
    let resting = |player: &MemberStyle| -> Vec<usize> {
        let rests = |state: &&Intensity| player.way_in(**state).is_none();
        let resting = STATES.iter().filter(rests);
        resting.map(|state| state.index()).collect()
    };
    let drummer = DeclaredStates {
        player: DRUMMER.to_string(),
        enters: style.drums.enters.to_vec(),
        resting: Vec::new(),
    };
    let players = style.players.iter().map(|player| DeclaredStates {
        player: player.track.to_string(),
        enters: player.enters.to_vec(),
        resting: resting(player),
    });
    players.chain([drummer]).collect()
}

/// A set that holds the song a style makes from a seed.
pub(super) fn made_set(choices: &WizardChoices) -> Result<Setlist, String> {
    let empty = Setlist::empty().map_err(|error| error.message)?;
    make_song(&empty, choices, SONG_NAME).map_err(|error| error.to_string())
}

/// The song a style makes from a seed.
fn song(style: &'static Subgenre, seed: i64, listening: Listening) -> Result<HeardSong, String> {
    let choices = WizardChoices::new(style, seed);
    let set = made_set(&choices)?;
    let written = set.song(SONG_NAME).ok_or(SONG_NAME)?;
    let realizer = SongRealizer::new(&set, written, Some(seed));
    let played = realizer.render().map_err(|error| error.to_string())?;
    let made = RealizedSong {
        chart: Chart::write(&choices),
        written,
        played,
    };
    let sections: Result<Vec<HeardSection>, String> = (0..made.chart.sections.len())
        .map(|place| made.section(place))
        .collect();
    let mut sections = sections?;
    let mut low_end = None;
    let mut limiter = None;
    if listening == Listening::Sound {
        let document = Document::new(set.clone(), None);
        let levels = SongLevels::of_song(&document, seed)?;
        add_levels(&mut sections, &levels);
        low_end = Some(levels.low_end);
        limiter = Some(levels.limiter);
    }
    let frame = &made.chart.frame;
    let key = [
        (fill::KEY, frame.key.into()),
        (fill::SCALE, frame.scale_kind().into()),
    ];
    Ok(HeardSong {
        seed,
        tempo: frame.tempo as f64,
        plan: SongPlan {
            key: named(MSG_KEY_AND_SCALE, &key),
            raised_key: frame.raised_key,
            song_type: made.chart.song_type,
        },
        hook: made.chart.hook.notes,
        sections,
        low_end,
        limiter,
    })
}

/// Adds to a song's sections how loud each is and each of its clips alone, the scenes being the sections in order.
fn add_levels(sections: &mut [HeardSection], levels: &SongLevels) {
    for (place, section) in sections.iter_mut().enumerate() {
        section.levels = levels.band.get(place).copied();
        for clip in &mut section.clips {
            let track = levels.tracks.iter().find(|track| track.name == clip.track);
            clip.played = track.and_then(|track| {
                let hits = track.hits.iter().filter(|hits| hits.scene == place);
                Some(ClipSound {
                    sound: track.sound.clone(),
                    levels: *track.scenes.get(place)?,
                    hits: hits.cloned().collect(),
                })
            });
        }
    }
}

/// How far after the beat a track's Timing plays every note, in bars; less than 0 where it plays them early.
fn lean_of(track: &Track) -> Rational {
    let timing = track.built_in(TIMING);
    let amount = |part: TimingPart| {
        let (timing, settings) = (timing.as_ref()?, part.settings());
        let step = timing
            .own(settings.step)
            .filter(|step| step.unit() == TimeUnit::WholeNotes)?
            .amount();
        let percent = timing.own(settings.percent?)?;
        Some(step.percent_of(Rational::whole(percent.into())))
    };
    let none = Rational::whole(0);
    amount(TimingPart::Drag).unwrap_or(none) - amount(TimingPart::Rush).unwrap_or(none)
}

/// A song the wizard made: its chart, the song as written into a set, and its tracks and clips as the engine plays
/// them.
struct RealizedSong<'s> {
    chart: Chart,
    written: &'s Song,
    played: ExportedSong,
}

impl RealizedSong<'_> {
    /// A section of the chart with what every track plays in its scene.
    fn section(&self, place: usize) -> Result<HeardSection, String> {
        let section = &self.chart.sections[place];
        let clips: Result<Vec<Option<HeardClip>>, String> = self
            .played
            .columns
            .iter()
            .map(|track| self.clip(track, place))
            .collect();
        Ok(HeardSection {
            part: section.part,
            bars: section.bars(),
            energy: section.energy,
            chords: section.chords.clone(),
            home: self.home_at(place),
            scale: self.chart.frame.shape(),
            tune: section.tune.clone(),
            clips: clips?.into_iter().flatten().collect(),
            levels: None,
            states: self.states_in(section),
        })
    }

    /// The place of the state each player and the drummer play a section in, those out of it left out.
    fn states_in(&self, section: &Section) -> Vec<(String, usize)> {
        let state_of = |(name, player): (&str, RhythmPlayer)| {
            let state = self.chart.level_of(player, section)?;
            Some((name.to_string(), state.index()))
        };
        let named = |(place, member): (usize, &BandMember)| {
            (member.style.track, RhythmPlayer::Member(place))
        };
        let band = &self.chart.band;
        band.iter()
            .enumerate()
            .map(named)
            .chain([(DRUMMER, RhythmPlayer::Drummer)])
            .filter_map(state_of)
            .collect()
    }

    /// What a track plays in a section's scene, where it has a clip there.
    fn clip(&self, track: &ExportedTrack, place: usize) -> Result<Option<HeardClip>, String> {
        let Some(clip) = self
            .played
            .rows
            .get(place)
            .and_then(|row| row.clip_of(track.id))
        else {
            return Ok(None);
        };
        let (events, _) = timed_events(clip).map_err(|error| error.to_string())?;
        let lean = self
            .written
            .track(track.id)
            .map_or(Rational::whole(0), lean_of);
        let sounding = events.iter().filter(|event| event.end > event.start);
        let notes = sounding.map(|event| SongNote {
            start: event.start,
            end: event.end,
            lean,
            pitch: event.midi_number,
            velocity: event.velocity,
        });
        Ok(Some(HeardClip {
            track: track.name.clone(),
            role: self.role_of(track),
            sound: track.gm_sound,
            notes: notes.collect(),
            played: None,
        }))
    }

    /// The home note of a section, as half steps above C: the key the song rises to where the section's scene has a
    /// scale of its own, else the song's.
    fn home_at(&self, place: usize) -> i64 {
        let frame = &self.chart.frame;
        let scene = self.written.scenes().get(place);
        let is_raised = scene.is_some_and(|scene| scene.own(&scene::SCALE).is_some());
        let raised = frame.raised_key.filter(|_| is_raised);
        semitones_above_c(raised.unwrap_or(frame.key)).unwrap_or(0)
    }

    /// What a track is for, by the name the wizard gave it; one that is no drum's, no player's and not the muted chords'
    /// is the tune's.
    fn role_of(&self, track: &ExportedTrack) -> TrackRole {
        let style = self.chart.subgenre;
        let drum = tracks_needed(&self.chart)
            .into_iter()
            .find(|drum| drum.track_name() == track.name);
        let player = style
            .players
            .iter()
            .find(|player| player.track == track.name);
        match (drum, player) {
            (Some(drum), _) => TrackRole::Drum(drum),
            (_, Some(player)) => TrackRole::Player(player.role),
            _ if track.name == MSG_WIZARD_CHORDS_TRACK => TrackRole::Guide,
            _ => TrackRole::Tune,
        }
    }
}
