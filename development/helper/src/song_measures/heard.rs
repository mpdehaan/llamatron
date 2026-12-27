// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song of the song wizard as it is heard: its sections in order, each with the chords and the tune its chart wrote
//! and every note its tracks play, and the questions the measures ask of them.

use std::collections::BTreeSet;

use llamatron_math::Rational;
use llamatron_music_theory::numeral::{KeyScale, Numeral, ScaleOrigin};
use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::chart::SectionKind;
use llamatron_song_writing::drums::DrumTrack;
use llamatron_song_writing::song_type::SongType;
use llamatron_song_writing::subgenre::TICKS_IN_A_BAR;

use crate::sound_levels::drums::DrumHits;
use crate::sound_levels::levels::{BandLevels, SceneLevels};
use crate::sound_levels::limiter_use::LimiterUse;
use crate::sound_levels::low_end::SongLowEnd;

/// The bars of a line of the tune, its ticks, and the ticks of a beat.
pub(super) const LINE_BARS: usize = 2;
pub(super) const LINE_TICKS: usize = LINE_BARS * TICKS_IN_A_BAR;
pub(super) const BEAT_TICKS: usize = TICKS_IN_A_BAR / BEATS_A_BAR;
/// The seconds in a minute, and the beats of a bar.
const SECONDS_A_MINUTE: f64 = 60.0;
pub(super) const BEATS_A_BAR: usize = 4;
/// A strong bar is every other one, from a section's first.
pub(super) const STRONG_BARS: usize = 2;
/// How many times the time a strum takes fits in a bar.
const STRUMS_IN_A_BAR: i128 = 32;
/// The half steps of an octave.
pub(super) const OCTAVE: i64 = 12;

/// A note as it sounds: its start and end in bars from its section's start, how far its player leans after the beat (less
/// than 0 where the player is ahead), its MIDI note number and its loudness.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SongNote {
    pub(super) start: Rational,
    pub(super) end: Rational,
    pub(super) lean: Rational,
    pub(super) pitch: i64,
    pub(super) velocity: i64,
}

impl SongNote {
    /// The tick, 48 to a bar, the note was written on: the nearest to its start with its player's lean taken off, or 0
    /// for one at the section's very start, which cannot be played early.
    pub(super) fn tick(&self) -> usize {
        if self.start.numerator() <= 0 {
            return 0;
        }
        nearest_tick(self.start - self.lean)
    }

    /// The tick the note was written to end on.
    pub(super) fn end_tick(&self) -> usize {
        nearest_tick(self.end - self.lean).max(self.tick())
    }

    /// The bar the note was written in, counted from 0.
    pub(super) fn bar(&self) -> usize {
        self.tick() / TICKS_IN_A_BAR
    }

    /// Where in its bar the note was written, in ticks.
    pub(super) fn place(&self) -> usize {
        self.tick() % TICKS_IN_A_BAR
    }

    /// How long the note sounds, in beats.
    pub(super) fn beats(&self) -> f64 {
        (self.end - self.start).to_float() * BEATS_A_BAR as f64
    }

    /// How far after its tick the note sounds, in bars; less than 0 where it is early.
    pub(super) fn lateness(&self) -> f64 {
        self.start.to_float() - self.tick() as f64 / TICKS_IN_A_BAR as f64
    }
}

fn nearest_tick(at: Rational) -> usize {
    (at * Rational::whole(TICKS_IN_A_BAR as i128))
        .round()
        .max(0) as usize
}

/// What a track of a made song is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TrackRole {
    /// The muted CHORDS track every player reads.
    Guide,
    Tune,
    Player(PlayerRole),
    Drum(DrumTrack),
}

/// What a track plays in a section: the track's name, what it is for, its General MIDI sound where it has one, and its
/// notes in the order they start.
#[derive(Clone, Debug)]
pub(super) struct HeardClip {
    pub(super) track: String,
    pub(super) role: TrackRole,
    pub(super) sound: Option<i64>,
    pub(super) notes: Vec<SongNote>,
    /// How loud the track is alone, where the song was played offline.
    pub(super) played: Option<ClipSound>,
}

/// A clip as its track alone plays it offline: the sound's name, how loud it is, and its hits where it is a drum's.
#[derive(Clone, Debug)]
pub(super) struct ClipSound {
    pub(super) sound: String,
    pub(super) levels: SceneLevels,
    pub(super) hits: Vec<DrumHits>,
}

impl HeardClip {
    pub(super) fn is_player(&self) -> bool {
        matches!(self.role, TrackRole::Player(_))
    }

    /// Whether the track plays the song's chords: the chords, the color and the voices.
    pub(super) fn is_chord_player(&self) -> bool {
        matches!(
            self.role,
            TrackRole::Player(
                PlayerRole::Chords | PlayerRole::Texture | PlayerRole::BackingHarmony
            )
        )
    }

    pub(super) fn is_drum(&self) -> bool {
        matches!(self.role, TrackRole::Drum(_))
    }

    /// Whether the track is one of the band: a player or a drum, not the tune and not the muted chords.
    pub(super) fn is_of_the_band(&self) -> bool {
        self.is_player() || self.is_drum()
    }

    /// The clip's notes by the tick they start on, those struck together as one, a strummed chord too.
    pub(super) fn strikes(&self) -> Vec<(usize, Vec<&SongNote>)> {
        let mut strikes: Vec<(usize, Vec<&SongNote>)> = Vec::new();
        for note in &self.notes {
            match strikes.last_mut() {
                Some((_, struck)) if note.start - struck[0].start < strum() => struck.push(note),
                _ => strikes.push((note.tick(), vec![note])),
            }
        }
        strikes
    }

    /// What the clip plays in a bar, as places, lengths and pitches, for comparing one bar with another; how loud each
    /// note is left out.
    pub(super) fn bar_notes(&self, bar: usize) -> BarNotes {
        let notes = self.notes.iter().filter(|note| note.bar() == bar);
        notes
            .map(|note| (note.place(), note.end_tick() - note.tick(), note.pitch))
            .collect()
    }
}

/// The time in bars that the notes of one strum all start within: that of a thirty-second note.
fn strum() -> Rational {
    Rational::new(1, STRUMS_IN_A_BAR)
}

/// The notes of one bar, each its place, its length in ticks and its pitch, in order.
pub(super) type BarNotes = BTreeSet<(usize, usize, i64)>;

/// A section of the song.
#[derive(Clone, Debug)]
pub(super) struct HeardSection {
    pub(super) part: SectionKind,
    pub(super) bars: usize,
    pub(super) energy: i64,
    pub(super) chords: Vec<Numeral>,
    /// The section's home note as half steps above C, and its scale as half steps above the home note.
    pub(super) home: i64,
    pub(super) scale: &'static [i64],
    /// The tune as its chart wrote it, in steps of the scale.
    pub(super) tune: Vec<TuneNote>,
    pub(super) clips: Vec<HeardClip>,
    /// How loud the band is, where the song was played offline.
    pub(super) levels: Option<BandLevels>,
    /// The place of the state each player and the drummer play it in, those out of it left out.
    pub(super) states: Vec<(String, usize)>,
}

impl HeardSection {
    /// The place of the state a player plays the section in; None where it is out.
    pub(super) fn state_of(&self, player: &str) -> Option<usize> {
        let of_player = self.states.iter().find(|(name, _)| name == player);
        of_player.map(|(_, place)| *place)
    }

    /// The notes of every clip a question picks.
    pub(super) fn notes_of(&self, picks: fn(&HeardClip) -> bool) -> Vec<&SongNote> {
        self.clips
            .iter()
            .filter(|clip| picks(clip))
            .flat_map(|clip| &clip.notes)
            .collect()
    }

    /// The mean velocity of the band's notes.
    pub(super) fn band_velocity(&self) -> Option<f64> {
        let notes = self.notes_of(HeardClip::is_of_the_band);
        mean(notes.into_iter().map(|note| note.velocity as f64))
    }

    /// What plays a role in the section, where something does.
    pub(super) fn clip_of(&self, role: TrackRole) -> Option<&HeardClip> {
        self.clips.iter().find(|clip| clip.role == role)
    }

    /// The notes a role plays in the section, none where it is silent.
    pub(super) fn played_by(&self, role: TrackRole) -> &[SongNote] {
        self.clip_of(role).map_or(&[], |clip| &clip.notes)
    }

    /// The clips that sound in the section, in the song's order of tracks, the muted chords left out.
    pub(super) fn sounding_clips(&self) -> impl Iterator<Item = &HeardClip> {
        let sounds = |clip: &&HeardClip| clip.role != TrackRole::Guide && !clip.notes.is_empty();
        self.clips.iter().filter(sounds)
    }

    /// The names of the tracks that sound in the section, the muted chords left out.
    pub(super) fn sounding(&self) -> BTreeSet<&str> {
        self.sounding_before(self.bars)
    }

    /// The names of the tracks that sound before a bar of the section.
    pub(super) fn sounding_before(&self, bar: usize) -> BTreeSet<&str> {
        let heard = self
            .clips
            .iter()
            .filter(|clip| clip.role != TrackRole::Guide);
        let sounds = heard.filter(|clip| clip.notes.iter().any(|note| note.bar() < bar));
        sounds.map(|clip| clip.track.as_str()).collect()
    }

    /// The names of the section's melodic players that sound.
    pub(super) fn players(&self) -> BTreeSet<&str> {
        let sounding = self
            .clips
            .iter()
            .filter(|clip| clip.is_player() && !clip.notes.is_empty());
        sounding.map(|clip| clip.track.as_str()).collect()
    }

    /// The tune in lines of two bars, each note's start counted from its line's; a line of no notes is empty.
    pub(super) fn lines(&self) -> Vec<Vec<TuneNote>> {
        let mut lines = vec![Vec::new(); self.bars / LINE_BARS];
        for note in &self.tune {
            if let Some(line) = lines.get_mut(note.start / LINE_TICKS) {
                line.push(TuneNote {
                    start: note.start % LINE_TICKS,
                    ..*note
                });
            }
        }
        lines
    }

    /// The lines of the tune that have notes.
    pub(super) fn sung_lines(&self) -> Vec<Vec<TuneNote>> {
        self.lines()
            .into_iter()
            .filter(|line| !line.is_empty())
            .collect()
    }

    /// The chord a tick of the section is in.
    pub(super) fn chord_at(&self, tick: usize) -> Option<Numeral> {
        self.chords
            .get(tick / TICKS_IN_A_BAR)
            .or(self.chords.last())
            .copied()
    }

    /// Whether a note of the tune is in the chord it starts over.
    pub(super) fn is_on_its_chord(&self, note: &TuneNote) -> bool {
        self.chord_at(note.start)
            .is_some_and(|chord| chord.tones_in_key().contains(&note.degree()))
    }

    /// The pitches the tune sounds in the section, in order.
    pub(super) fn tune_pitches(&self) -> Vec<i64> {
        self.played_by(TrackRole::Tune)
            .iter()
            .map(|note| note.pitch)
            .collect()
    }

    /// Whether the lead or the voices sound in the section, a second line under its tune.
    pub(super) fn has_second_line(&self) -> bool {
        let lines = [PlayerRole::LeadFills, PlayerRole::BackingHarmony].map(TrackRole::Player);
        lines
            .into_iter()
            .any(|role| !self.played_by(role).is_empty())
    }

    /// The share of the section's time in which the tune is silent.
    pub(super) fn tune_rest(&self) -> Option<f64> {
        let sung: usize = self.tune.iter().map(|note| note.length).sum();
        share_of(sung, self.bars * TICKS_IN_A_BAR).map(|share| (1.0 - share).max(0.0))
    }

    /// The half steps a chord's root is above the section's home note.
    pub(super) fn root_above_home(&self, chord: Numeral) -> i64 {
        let scale = match chord.side() {
            ScaleOrigin::Diatonic => self.scale,
            ScaleOrigin::BorrowedFromMinor => KeyScale::Minor.shape(),
        };
        scale
            .get((chord.degree() - 1) as usize)
            .copied()
            .unwrap_or(0)
    }

    /// Whether a sounding pitch is the root of a chord.
    pub(super) fn is_root(&self, pitch: i64, chord: Numeral) -> bool {
        (pitch - self.home - self.root_above_home(chord)).rem_euclid(OCTAVE) == 0
    }
}

/// What the wizard chose for a whole song beside its tempo: its key with its scale, the key its last chorus rises to
/// where it does, and its type.
#[derive(Clone, Debug)]
pub(super) struct SongPlan {
    pub(super) key: String,
    pub(super) raised_key: Option<&'static str>,
    pub(super) song_type: SongType,
}

/// A song made by the wizard from a seed.
#[derive(Clone, Debug)]
pub(super) struct HeardSong {
    pub(super) seed: i64,
    pub(super) tempo: f64,
    pub(super) plan: SongPlan,
    /// The song's hook as its chart wrote it.
    pub(super) hook: Vec<TuneNote>,
    pub(super) sections: Vec<HeardSection>,
    /// The song's low end, where it was played offline.
    pub(super) low_end: Option<SongLowEnd>,
    /// How much of the song the output's limiter turns down, where it was played offline.
    pub(super) limiter: Option<LimiterUse>,
}

impl HeardSong {
    /// Every section of a kind, in order.
    pub(super) fn sections_of(&self, part: SectionKind) -> Vec<&HeardSection> {
        self.sections
            .iter()
            .filter(|section| section.part == part)
            .collect()
    }

    /// The kind of section that carries the song's main tune: its chorus, or where it has none its verse, which then
    /// carries the refrain.
    pub(super) fn main_part(&self) -> SectionKind {
        if self.sections_of(SectionKind::Chorus).is_empty() {
            SectionKind::Verse
        } else {
            SectionKind::Chorus
        }
    }

    /// The sections that carry the song's main tune, in order.
    pub(super) fn main_sections(&self) -> Vec<&HeardSection> {
        self.sections_of(self.main_part())
    }

    /// The first verse and the first chorus, where the song has both.
    pub(super) fn verse_and_chorus(&self) -> Option<(&HeardSection, &HeardSection)> {
        let verse = self.sections_of(SectionKind::Verse).first().copied()?;
        let chorus = self.sections_of(SectionKind::Chorus).first().copied()?;
        Some((verse, chorus))
    }

    /// How many bars come before a section, by its place.
    pub(super) fn bars_before(&self, place: usize) -> usize {
        self.sections[..place]
            .iter()
            .map(|section| section.bars)
            .sum()
    }

    /// How long some bars last, in seconds.
    pub(super) fn seconds(&self, bars: f64) -> f64 {
        bars * BEATS_A_BAR as f64 * SECONDS_A_MINUTE / self.tempo
    }
}

/// The states a player or the drummer declares: the level each of the four is entered at, a state entered where the next
/// is having no level of its own.
#[derive(Clone, Debug)]
pub(super) struct DeclaredStates {
    pub(super) player: String,
    pub(super) enters: Vec<i64>,
    /// The places of the states in which the player rests.
    pub(super) resting: Vec<usize>,
}

impl DeclaredStates {
    /// The places of the states with a level of their own in which the player plays something.
    pub(super) fn played(&self) -> impl Iterator<Item = usize> + '_ {
        let has_a_level = |place: &usize| self.enters.get(*place) != self.enters.get(*place + 1);
        let places = (0..self.enters.len()).filter(has_a_level);
        places.filter(|place| !self.resting.contains(place))
    }
}

/// A style's songs, and what the style declares that the measures read beside them.
pub(super) struct StyleSongs {
    pub(super) genre: &'static str,
    pub(super) name: &'static str,
    pub(super) states: Vec<DeclaredStates>,
    pub(super) songs: Vec<HeardSong>,
}

impl StyleSongs {
    /// The names of the tracks that sound in any of the songs.
    pub(super) fn sounding_tracks(&self) -> BTreeSet<&str> {
        let sections = self.songs.iter().flat_map(|song| &song.sections);
        sections.flat_map(HeardSection::sounding).collect()
    }
}

/// A count as a share of a whole; none of nothing.
pub(super) fn share_of(count: usize, whole: usize) -> Option<f64> {
    (whole > 0).then_some(count as f64 / whole as f64)
}

/// The share of things a question is true of; none where there are none.
pub(super) fn share_where<T>(things: &[T], is_so: impl Fn(&T) -> bool) -> Option<f64> {
    share_of(
        things.iter().filter(|thing| is_so(thing)).count(),
        things.len(),
    )
}

/// The mean of some numbers; none where there are none.
pub(super) fn mean(numbers: impl IntoIterator<Item = f64>) -> Option<f64> {
    let (sum, count) = numbers
        .into_iter()
        .fold((0.0, 0.0), |(sum, count), each| (sum + each, count + 1.0));
    (count > 0.0).then_some(sum / count)
}

/// The middle one of some numbers; none where there are none.
pub(super) fn median(mut numbers: Vec<f64>) -> Option<f64> {
    numbers.sort_by(f64::total_cmp);
    numbers.get(numbers.len() / 2).copied()
}

/// A yes or no as a number the songs' share is taken of.
pub(super) fn one_if(is_so: bool) -> f64 {
    f64::from(u8::from(is_so))
}
