// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A record of songs is read back as it was written, and says what changed in the songs since.

use super::constants::STYLE;
use super::sketch::sketched_songs;
use crate::song_measures::changes::SongChanges;
use crate::song_measures::record::SongRecord;

/// A verse and a chorus the guitar plays, with drums, which have no General MIDI sound; the same with another chorus;
/// and the same with no chorus and another sound, for another tempo.
const RECORDED: &str = "verse 1 | guitar sound 31 0+12x4=60 | hats 0+12x4=42 \
// chorus 1 | guitar sound 31 0+12x4=60";
const ANOTHER_CHORUS: &str = "verse 1 | guitar sound 31 0+12x4=60 | hats 0+12x4=42 \
// chorus 1 | guitar sound 31 0+12=60 | bass 0+12x4=60";
const NO_CHORUS: &str = "verse 1 | guitar sound 28 0+12x4=60 | hats 0+12x4=42";
const ANOTHER_TEMPO: f64 = 100.0;

fn record(song: &str) -> SongRecord {
    SongRecord::from_songs(&sketched_songs(song))
}

/// What the report says of the recorded song where it is now another.
fn report_of(now: &SongRecord) -> Vec<String> {
    let recorded = SongRecord::from_text(&record(RECORDED).to_text()).expect("the record");
    let report = SongChanges::between(&recorded, now).to_text(STYLE);
    report.lines().map(str::to_string).collect()
}

#[test]
fn a_record_is_read_back_as_it_was_written() {
    let written = record(RECORDED);
    assert_eq!(SongRecord::from_text(&written.to_text()), Ok(written));
}

#[test]
fn a_record_that_cannot_be_read_names_its_line() {
    let problem = SongRecord::from_text("song 1 120\nsection four verse\n").unwrap_err();
    assert_eq!(
        problem,
        "line 2 of the record cannot be read: section four verse"
    );
}

#[test]
fn the_report_says_that_nothing_changed() {
    let report = report_of(&record(RECORDED));
    assert_eq!(
        report,
        ["sketch: songs changed since they were recorded: 0 of 1"]
    );
}

#[test]
fn the_report_names_the_track_the_sections_and_the_notes_that_changed() {
    assert_eq!(
        report_of(&record(ANOTHER_CHORUS)),
        [
            "sketch: songs changed since they were recorded: 1 of 1",
            "  bass, songs changed: 1 (notes gone 0, new 4; in chorus)",
            "  guitar, songs changed: 1 (notes gone 3, new 0; in chorus)",
        ]
    );
}

#[test]
fn the_report_says_that_the_tempo_the_sections_and_the_sound_changed() {
    let mut now = sketched_songs(NO_CHORUS);
    for song in &mut now.songs {
        song.tempo = ANOTHER_TEMPO;
    }
    assert_eq!(
        report_of(&SongRecord::from_songs(&now)),
        [
            "sketch: songs changed since they were recorded: 1 of 1",
            "  songs at another tempo: 1",
            "  songs with other sections, or sections of another length: 1",
            "  guitar, songs on another sound: 1",
            "  guitar, songs changed: 1 (notes gone 4, new 0; in chorus)",
        ]
    );
}
