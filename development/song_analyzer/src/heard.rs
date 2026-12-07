// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song as it is heard: the General MIDI export read back into parts, with where each section starts and ends.

use llamatron_engine::error::RenderError;
use llamatron_engine::realizer::grid::Grid;
use llamatron_exporters::midi::{file_row_starts, song_file, SongFileKind};
use llamatron_importers::reading::{read_midi, MidiPart, PartNote};
use llamatron_math::rational::Rational;
use llamatron_model::objects::song::Song;
use llamatron_names::units::PAIR;
use llamatron_tracker::document::Document;

use crate::roles::declared_tune;

/// One section as it is heard: its scene's name, the kind it is marked as, and its start and end in whole notes.
pub(crate) struct Section {
    pub(crate) name: String,
    pub(crate) kind: Option<String>,
    pub(crate) start: Rational,
    pub(crate) end: Rational,
}

impl Section {
    pub(crate) fn holds(&self, time: Rational) -> bool {
        time >= self.start && time < self.end
    }

    pub(crate) fn length(&self) -> Rational {
        self.end - self.start
    }

    /// The part of the section between two times, the end held inside the section.
    pub(crate) fn between(&self, start: Rational, end: Rational) -> Section {
        Section {
            name: self.name.clone(),
            kind: self.kind.clone(),
            start,
            end: if end < self.end { end } else { self.end },
        }
    }

    pub(crate) fn is_kind(&self, kind: &str) -> bool {
        self.kind.as_deref() == Some(kind)
    }

    /// The notes of a part that start in the section.
    pub(crate) fn notes_of(&self, part: &MidiPart) -> Vec<PartNote> {
        part.notes
            .iter()
            .filter(|note| self.holds(note.start))
            .copied()
            .collect()
    }
}

/// A song as it is heard: its name, tempo, bar and beat in whole notes, its parts and its sections.
pub(crate) struct HeardSong {
    pub(crate) name: String,
    pub(crate) tempo: f64,
    pub(crate) bar: Rational,
    pub(crate) beat: Rational,
    pub(crate) time_signature_beats: i64,
    pub(crate) parts: Vec<MidiPart>,
    pub(crate) sections: Vec<Section>,
    /// The track a Musician of the song names as its tune, where one does.
    pub(crate) declared_tune: Option<String>,
    /// The Energy the wizard planned for each section, for a song the wizard made here.
    pub(crate) planned_energy: Option<Vec<i64>>,
}

impl HeardSong {
    /// The bars a section lasts.
    pub(crate) fn bars_in(&self, section: &Section) -> f64 {
        (section.length() / self.bar).to_float()
    }

    /// Whether a time from the song's start falls on a bar line.
    pub(crate) fn starts_bar(&self, time: Rational) -> bool {
        (time / self.bar).is_whole()
    }

    /// The bars a section lasts, a part bar counted whole.
    pub(crate) fn whole_bars_in(&self, section: &Section) -> usize {
        (section.length() / self.bar).ceil().max(0) as usize
    }

    /// The first section marked as a kind.
    pub(crate) fn first_of_kind(&self, kind: &str) -> Option<&Section> {
        self.sections.iter().find(|section| section.is_kind(kind))
    }
}

/// The document's current song, played and read back as it is heard, with the Energy planned for it where known.
pub(crate) fn hear(
    document: &Document,
    planned_energy: Option<Vec<i64>>,
) -> Result<HeardSong, String> {
    let grid = document.rendered()?;
    let name = document.current_song_name().to_string();
    let (_, bytes) = song_file(&grid, &name, SongFileKind::GeneralMidi).map_err(refusal)?;
    let contents = read_midi(&bytes).map_err(|problem| problem.0)?;
    let parts = contents
        .parts
        .into_iter()
        .filter(|part| !part.notes.is_empty())
        .collect();
    Ok(HeardSong {
        name,
        tempo: grid.tempo,
        bar: grid.time_signature.bar_length(),
        beat: grid.time_signature.beat_length(),
        time_signature_beats: grid.time_signature.beats(),
        parts,
        sections: sections_of(&grid, document.song())?,
        declared_tune: declared_tune(document.setlist(), document.song()),
        planned_energy,
    })
}

fn refusal(error: RenderError) -> String {
    match error {
        RenderError::Refused(problem) => problem,
    }
}

/// Each row of the grid as a section, its kind read from the song's scene of that name.
fn sections_of(grid: &Grid, song: &Song) -> Result<Vec<Section>, String> {
    let starts = file_row_starts(grid).map_err(refusal)?;
    let sections = grid
        .rows
        .iter()
        .zip(starts.windows(PAIR))
        .map(|(row, bounds)| Section {
            name: row.name.clone(),
            kind: section_kind(song, &row.name),
            start: bounds[0],
            end: bounds[1],
        })
        .collect();
    Ok(sections)
}

fn section_kind(song: &Song, scene: &str) -> Option<String> {
    song.scenes()
        .iter()
        .find(|found| found.name().as_deref() == Some(scene))
        .and_then(|found| found.section_kind())
}
