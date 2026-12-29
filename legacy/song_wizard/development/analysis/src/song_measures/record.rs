// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of a style's songs, every note each track plays, as a text that is read back: each different bar once,
//! by its number, and each song's tempo and sections, with every track's sound and the numbers of the bars it plays
//! there.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::Rational;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::constants::{BAR, SECTION, SONG, TRACK};
use super::heard::{HeardClip, HeardSection, StyleSongs, TrackRole};
use super::text::MSG_RECORD_LINE;

/// The signs between the parts of a line and of a note.
const AFTER_NAME: &str = ": ";
const BEFORE_LENGTH: char = '+';
const BEFORE_PITCH: char = ' ';
const BEFORE_VELOCITY: char = '@';
const BETWEEN_NOTES: &str = ", ";
/// What stands in the place of the sound of a track that has no General MIDI sound.
const NO_SOUND: &str = "-";

/// A note a track plays: its start in bars from its bar's, its length in bars, its MIDI note number and its loudness.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct RecordedNote {
    start: Rational,
    length: Rational,
    pitch: i64,
    velocity: i64,
}

impl RecordedNote {
    fn to_text(&self) -> String {
        let RecordedNote {
            start,
            length,
            pitch,
            velocity,
        } = self;
        format!("{start}{BEFORE_LENGTH}{length}{BEFORE_PITCH}{pitch}{BEFORE_VELOCITY}{velocity}")
    }

    fn from_text(text: &str) -> Option<RecordedNote> {
        let (start, rest) = text.split_once(BEFORE_LENGTH)?;
        let (length, rest) = rest.split_once(BEFORE_PITCH)?;
        let (pitch, velocity) = rest.split_once(BEFORE_VELOCITY)?;
        Some(RecordedNote {
            start: Rational::parse(start).ok()?,
            length: Rational::parse(length).ok()?,
            pitch: Rational::parse_whole(pitch).ok()?,
            velocity: Rational::parse_whole(velocity).ok()?,
        })
    }
}

/// The notes a track plays in one bar, in order.
pub(super) type RecordedBar = Vec<RecordedNote>;

/// What a track plays in a section: its General MIDI sound, where it has one, and its bars.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct RecordedTrack {
    pub(super) sound: Option<i64>,
    pub(super) bars: Vec<RecordedBar>,
}

/// A section of a recorded song: its kind, and what each track plays in it, by the track's name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct RecordedSection {
    pub(super) part: String,
    pub(super) bars: usize,
    pub(super) tracks: BTreeMap<String, RecordedTrack>,
}

/// A recorded song, by the seed it was made from, and its tempo.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct RecordedSong {
    pub(super) seed: i64,
    pub(super) tempo: f64,
    pub(super) sections: Vec<RecordedSection>,
}

/// A style's songs as recorded.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SongRecord {
    pub(super) songs: Vec<RecordedSong>,
}

impl SongRecord {
    pub(super) fn from_songs(style: &StyleSongs) -> SongRecord {
        let songs = style.songs.iter().map(|song| RecordedSong {
            seed: song.seed,
            tempo: song.tempo,
            sections: song.sections.iter().map(recorded_section).collect(),
        });
        SongRecord {
            songs: songs.collect(),
        }
    }

    pub(super) fn to_text(&self) -> String {
        let (mut numbers, mut bars, mut songs) = (BTreeMap::new(), String::new(), String::new());
        for song in &self.songs {
            songs.push_str(&format!("{SONG} {} {}\n", song.seed, song.tempo));
            for section in &song.sections {
                songs.push_str(&format!("{SECTION} {} {}\n", section.bars, section.part));
                for (track, played) in &section.tracks {
                    let numbers: Vec<String> = played
                        .bars
                        .iter()
                        .map(|bar| bar_number(bar, &mut numbers, &mut bars))
                        .collect();
                    let sound = played
                        .sound
                        .map_or(NO_SOUND.to_string(), |sound| sound.to_string());
                    let numbers = numbers.join(" ");
                    songs.push_str(&format!("{TRACK} {track} {sound}{AFTER_NAME}{numbers}\n"));
                }
            }
        }
        bars + &songs
    }

    /// The record a text holds; or which line of it cannot be read.
    pub(super) fn from_text(text: &str) -> Result<SongRecord, String> {
        let (mut bars, mut record) = (BTreeMap::new(), SongRecord::default());
        for (place, line) in text.lines().enumerate() {
            record.read_line(line, &mut bars).ok_or_else(|| {
                named(
                    MSG_RECORD_LINE,
                    &[
                        (fill::NUMBER, (place + 1).into()),
                        (fill::TEXT, line.into()),
                    ],
                )
            })?;
        }
        Ok(record)
    }

    fn read_line(&mut self, line: &str, bars: &mut BTreeMap<String, RecordedBar>) -> Option<()> {
        let (word, rest) = line.split_once(' ')?;
        match word {
            BAR => {
                let (number, bar) = numbered_bar(rest)?;
                bars.insert(number, bar);
            }
            SONG => self.songs.push(RecordedSong::from_text(rest)?),
            SECTION => {
                let section = RecordedSection::from_text(rest)?;
                self.songs.last_mut()?.sections.push(section);
            }
            TRACK => {
                let (track, numbers) = rest.split_once(AFTER_NAME)?;
                let (track, sound) = track.rsplit_once(' ')?;
                let played = RecordedTrack::from_text(sound, numbers, bars)?;
                let section = self.songs.last_mut()?.sections.last_mut()?;
                section.tracks.insert(track.to_string(), played);
            }
            _ => return None,
        }
        Some(())
    }
}

/// A bar's number and its notes.
fn numbered_bar(text: &str) -> Option<(String, RecordedBar)> {
    let (number, notes) = text.split_once(AFTER_NAME)?;
    let notes = notes.split(BETWEEN_NOTES).filter(|note| !note.is_empty());
    let notes: Option<RecordedBar> = notes.map(RecordedNote::from_text).collect();
    Some((number.to_string(), notes?))
}

impl RecordedSong {
    /// A song's seed and tempo, its sections still to be read.
    fn from_text(text: &str) -> Option<RecordedSong> {
        let (seed, tempo) = text.split_once(' ')?;
        Some(RecordedSong {
            seed: Rational::parse_whole(seed).ok()?,
            tempo: Rational::parse(tempo).ok()?.to_float(),
            sections: Vec::new(),
        })
    }
}

impl RecordedSection {
    /// A section's bars and its kind, its tracks still to be read.
    fn from_text(text: &str) -> Option<RecordedSection> {
        let (bars, part) = text.split_once(' ')?;
        Some(RecordedSection {
            part: part.to_string(),
            bars: Rational::parse_whole(bars).ok()?,
            tracks: BTreeMap::new(),
        })
    }
}

impl RecordedTrack {
    /// A track's sound and the numbers of the bars it plays.
    fn from_text(
        sound: &str,
        numbers: &str,
        bars: &BTreeMap<String, RecordedBar>,
    ) -> Option<RecordedTrack> {
        let sound = if sound == NO_SOUND {
            None
        } else {
            Some(Rational::parse_whole(sound).ok()?)
        };
        let played: Option<Vec<RecordedBar>> = numbers
            .split_whitespace()
            .map(|number| bars.get(number).cloned())
            .collect();
        Some(RecordedTrack {
            sound,
            bars: played?,
        })
    }
}

/// The number of a bar, the next one where the record does not hold it yet, its line then added.
fn bar_number(
    bar: &RecordedBar,
    numbers: &mut BTreeMap<RecordedBar, usize>,
    lines: &mut String,
) -> String {
    let next = numbers.len();
    let number = *numbers.entry(bar.clone()).or_insert_with(|| {
        let notes: Vec<String> = bar.iter().map(RecordedNote::to_text).collect();
        // Writing into a text cannot fail.
        let _ = writeln!(
            lines,
            "{BAR} {next}{AFTER_NAME}{}",
            notes.join(BETWEEN_NOTES)
        );
        next
    });
    number.to_string()
}

fn recorded_section(section: &HeardSection) -> RecordedSection {
    let heard = section
        .clips
        .iter()
        .filter(|clip| clip.role != TrackRole::Guide);
    let tracks = heard.map(|clip| {
        let track = RecordedTrack {
            sound: clip.sound,
            bars: recorded_bars(clip, section.bars),
        };
        (clip.track.clone(), track)
    });
    RecordedSection {
        part: section.part.word().to_string(),
        bars: section.bars,
        tracks: tracks.collect(),
    }
}

/// What a clip plays in each bar of its section, each note in the bar it was written in.
fn recorded_bars(clip: &HeardClip, count: usize) -> Vec<RecordedBar> {
    let mut bars = vec![RecordedBar::new(); count];
    for note in &clip.notes {
        let bar = note.bar().min(count.saturating_sub(1));
        if let Some(played) = bars.get_mut(bar) {
            played.push(RecordedNote {
                start: note.start - Rational::whole(bar as i128),
                length: note.end - note.start,
                pitch: note.pitch,
                velocity: note.velocity,
            });
        }
    }
    for bar in &mut bars {
        bar.sort();
    }
    bars
}
