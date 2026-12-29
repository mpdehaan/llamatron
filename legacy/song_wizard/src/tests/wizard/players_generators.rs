// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every part of a made song plays through llamatron's own generators, as the set shows them: a guitar's strums and
//! riffs through an Accompaniment in guitar mode, its bar one of the ready-made bars; every other player's figures
//! through an Accompaniment, or one chord through the bar; every track through a Musician; the tune and the lead through
//! Phrasing; every part written over the home chord reads the muted chords track; and the lead's own lines, which are
//! written over the song's chords, read none, so that they sound the notes they are written in.
//!
//! Two cases are not asked for an Accompaniment: the drums, whose bars the wizard writes, and a lead on a synth that
//! stands in for a guitar, which has no strings to finger. Both play through a Musician as every track does.

use std::collections::BTreeSet;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::choices::musician::Activity;
use llamatron_model::objects::clip::PATTERNS;
use llamatron_model::objects::generators::accompaniment::{bar_name, AccompanimentMode, MODE};
use llamatron_model::objects::generators::constants::generators::{
    ACCOMPANIMENT, MUSICIAN, PHRASING,
};
use llamatron_model::objects::generators::musician::ACTIVITY;
use llamatron_model::objects::generators::{GeneratorSettings, CHORDS_FROM};
use llamatron_model::objects::instrument::GM_SOUND;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::{Track, MUTE};
use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_song_writing::testing::asked_songs;
use llamatron_strings::labels::MSG_OWN_BAR;
use llamatron_strings::named;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_RIFF_PATTERN, MSG_WIZARD_SECTION_PATTERN,
    MSG_WIZARD_TUNE_TRACK,
};
use llamatron_strings::text::fill;
use llamatron_synthesis::dsp::threads::map_on_threads;

use super::known_faults::{assert_faults_are_known, StyleCheck};

const SONG: &str = "made to read";
/// The General MIDI sounds that are guitars, counted from 1.
const GUITARS: std::ops::RangeInclusive<i64> = 25..=32;

/// A clip of a made song that plays: its track, what the wizard's style has the track do, its pattern, by name, and
/// the generators it plays through.
struct PlayedClip<'s> {
    track: String,
    role: Option<PlayerRole>,
    is_guitar: bool,
    pattern_name: String,
    pattern: &'s Pattern,
    /// Whether the pattern is one section's own, as the lead's solo is, and not a part any section plays.
    is_own_line: bool,
    generators: Vec<(&'static str, GeneratorSettings)>,
}

impl PlayedClip<'_> {
    fn generator(&self, kind: &str) -> Option<&GeneratorSettings> {
        self.generators.iter().find(|(each, _)| *each == kind).map(|(_, settings)| settings)
    }

    /// The Accompaniment in guitar mode the clip plays through.
    fn guitar_mode(&self) -> Option<&GeneratorSettings> {
        let is_guitar =
            |settings: &&GeneratorSettings| settings.get(&MODE) == AccompanimentMode::Guitar;
        self.generator(ACCOMPANIMENT).filter(is_guitar)
    }

    /// Whether a member of the band plays the clip as a part any chord may be under.
    fn is_written_over_the_home_chord(&self) -> bool {
        self.role.is_some() && !self.is_own_line
    }

    fn is_riff(&self) -> bool {
        self.pattern_name
            == named(MSG_WIZARD_RIFF_PATTERN, &[(fill::NAME, self.track.as_str().into())])
    }

    /// The steps the clip's pattern sounds.
    fn sounded(&self) -> Vec<usize> {
        let steps = 0..self.pattern.step_count().max(0) as usize;
        steps.filter(|step| self.pattern.has_sound(*step)).collect()
    }

    /// Whether the clip sounds one chord or note at its start, which rings through.
    fn is_one_chord(&self) -> bool {
        self.sounded() == [0]
    }

    /// Whether the clip's pattern is the rest a player has before it comes in.
    fn is_rest(&self) -> bool {
        self.sounded().is_empty()
    }

    /// What is wrong with how the clip is played.
    fn faults(&self) -> Vec<String> {
        let mut faults = Vec::new();
        if self.generator(MUSICIAN).is_none() {
            faults.push(format!("{}: no Musician", self.track));
        }
        let is_the_tune = self.track == MSG_WIZARD_TUNE_TRACK;
        if (is_the_tune || self.role == Some(PlayerRole::LeadFills))
            && self.generator(PHRASING).is_none()
        {
            faults.push(format!("{}: no Phrasing", self.track));
        }
        match self.role {
            Some(PlayerRole::LeadFills) | None => {}
            Some(_) if self.is_rest() => {}
            Some(_) if self.is_guitar => faults.extend(self.guitar_faults()),
            Some(_) => faults.extend(self.figure_faults()),
        }
        faults
    }

    fn guitar_faults(&self) -> Option<String> {
        let Some(accompaniment) = self.guitar_mode() else {
            return Some(format!("{}: not through guitar mode", self.pattern_name));
        };
        let is_own = !self.is_riff() && bar_name(accompaniment) == MSG_OWN_BAR;
        is_own.then(|| format!("{}: its bar is no ready-made bar", self.pattern_name))
    }

    /// A riff is notes a Musician moves, on any player but a guitar.
    fn figure_faults(&self) -> Option<String> {
        let is_through_a_generator = self.generator(ACCOMPANIMENT).is_some();
        let is_right = is_through_a_generator || self.is_one_chord() || self.is_riff();
        (!is_right).then(|| format!("{}: a figure written as notes", self.pattern_name))
    }
}

/// The clips of a track of a made song, one for each different pattern the track plays.
fn clips_of<'s>(
    (set, song): (&'s Setlist, &'s Song),
    track: &Track,
    style: &Subgenre,
) -> Vec<PlayedClip<'s>> {
    let player = style.players.iter().find(|player| player.track == track.name());
    let sound = song.instrument_of(track).and_then(|instrument| instrument.own(&GM_SOUND));
    let mut clips: Vec<PlayedClip<'s>> = Vec::new();
    for (scene, held) in song.scenes().iter().enumerate() {
        let Some(slot) = held.clip_slot(track.id()) else { continue };
        let own_line = own_line_name(&track.name(), &song.scene_name(scene));
        let is_new = |name: &String| clips.iter().all(|clip| clip.pattern_name != *name);
        let names: Vec<String> = slot.get(&PATTERNS).into_iter().filter(is_new).collect();
        clips.extend(names.into_iter().filter_map(|name| {
            Some(PlayedClip {
                track: track.name(),
                role: player.map(|player| player.role),
                is_guitar: sound.is_some_and(|sound| GUITARS.contains(&sound)),
                pattern: set.pattern(&name)?,
                is_own_line: name == own_line,
                pattern_name: name,
                generators: slot.built_ins_played(track),
            })
        }));
    }
    clips
}

/// The name of the pattern a track's own line in a scene is written in.
fn own_line_name(track: &str, scene: &str) -> String {
    let fills = [(fill::NAME, track.into()), (fill::SCENE, scene.into())];
    named(MSG_WIZARD_SECTION_PATTERN, &fills)
}

/// What is wrong with the chords track and with what reads it, in one song.
fn chords_faults(song: &Song, clips: &[PlayedClip<'_>]) -> Vec<String> {
    let guide = song.tracks().iter().find(|track| track.name() == MSG_WIZARD_CHORDS_TRACK);
    let Some(guide) = guide.filter(|guide| guide.get(&MUTE)) else {
        return vec!["no muted chords track".to_string()];
    };
    let mut faults = Vec::new();
    for clip in clips {
        let settings = || clip.generators.iter().map(|(_, settings)| settings);
        let reads = |settings: &GeneratorSettings| settings.own(&CHORDS_FROM);
        let follows = settings().filter_map(reads).next().is_some();
        if settings().filter_map(reads).any(|track| track != guide.id()) {
            faults.push(format!("{}: reads its chords from another track", clip.pattern_name));
        } else if clip.is_written_over_the_home_chord() && !follows {
            faults.push(format!("{}: follows no chords", clip.pattern_name));
        } else if clip.is_own_line && follows {
            faults.push(format!("{}: its notes are moved onto the chords again", clip.track));
        }
    }
    faults
}

/// What would change the tune's notes when a person has changed nothing.
fn tune_faults(clips: &[PlayedClip<'_>]) -> Vec<String> {
    let tune = clips.iter().filter(|clip| clip.track == MSG_WIZARD_TUNE_TRACK);
    let changes = |musician: &GeneratorSettings| {
        musician.get(&ACTIVITY) != Activity::AsWritten || musician.own(&CHORDS_FROM).is_some()
    };
    let changed = tune.filter(|clip| clip.generator(MUSICIAN).is_some_and(changes));
    changed.map(|clip| format!("{}: its Musician changes the tune", clip.track)).collect()
}

/// What is wrong with how a style's songs are played, each fault once.
fn style_faults(style: &'static Subgenre) -> BTreeSet<(String, String)> {
    let mut faults = BTreeSet::new();
    for asked in asked_songs(style) {
        let empty = Setlist::empty().expect("an empty set");
        let choices = asked.choices(style).expect("a type of song the style lists");
        let set = make_song(&empty, &choices, SONG).expect("the made song");
        let song = set.song(SONG).expect("the made song in its set");
        let heard = song.tracks().iter().filter(|track| track.name() != MSG_WIZARD_CHORDS_TRACK);
        let clips: Vec<PlayedClip<'_>> =
            heard.flat_map(|track| clips_of((&set, song), track, style)).collect();
        let found = clips.iter().flat_map(PlayedClip::faults);
        let found = found.chain(chords_faults(song, &clips)).chain(tune_faults(&clips));
        faults.extend(found.map(|fault| (style.name.to_string(), fault)));
    }
    faults
}

#[test]
fn every_part_of_every_made_song_plays_through_its_generators() {
    let faults = map_on_threads(&SUBGENRES, |style| style_faults(style));
    let found: BTreeSet<(String, String)> = faults.into_iter().flatten().collect();
    assert_faults_are_known(StyleCheck::PlayedThroughGenerators, &found);
}
