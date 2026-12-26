// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays a song offline, whole or one track of it alone, as its WAV export plays it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::song_events::{song_seconds, timed_track, TimedNote};
use llamatron_math::constants::units::PAIR;
use llamatron_model::file::constants::file_format::{PatternRowWords, SetSectionWords};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::error::PlaybackError;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, RenderedSound, SongToRender};
use llamatron_synthesis::mixers::{MixerPlace, VOLUME};

/// The seconds in a minute, and the quarter notes of a whole note, in which a tempo counts.
const SECONDS_A_MINUTE: f64 = 60.0;
const QUARTERS_A_WHOLE_NOTE: f64 = 4.0;

/// A copy of a document, on the same song, with a change made to its set.
fn changed_copy(document: &Document, change: impl FnOnce(&mut Setlist, &str)) -> Document {
    let song = document.current_song_name();
    let mut copy = Document::new(document.setlist().clone(), None);
    copy.select_song(song);
    copy.change_set(|set| change(set, song));
    copy
}

/// A scene of a song as it is played: its name, where it starts and ends, and how long two of its bars last, in
/// seconds.
pub(super) struct PlayedScene {
    pub(super) name: String,
    pub(super) start: f64,
    pub(super) end: f64,
    pub(super) two_bars: f64,
}

/// A song's sound as a person hears it, at its master's own Volume and through the guard that holds the output down.
pub(super) fn play_as_heard(document: &Document, seed: i64) -> Result<RenderedSound, String> {
    render_song(
        &SongToRender::new(document, &realized(document, seed)?, seed),
        &ExportProgress::default(),
    )
    .map_err(PlaybackError::into_message)
}

fn realized(document: &Document, seed: i64) -> Result<ExportedSong, String> {
    let realizer = SongRealizer::new(document.setlist(), document.song(), Some(seed));
    realizer.render().map_err(|error| error.to_string())
}

/// A document's song, ready to play from a seed in parts that add up to the whole: played with its master turned down, so
/// that the guard that holds a loud output down never acts, and turned up again after.
pub(super) struct Stems {
    document: Document,
    grid: ExportedSong,
    seed: i64,
    /// How many times louder the song's own Volume is.
    turned_down: f64,
}

/// How many times the master's Volume is turned down, and the quietest it is turned.
const TURNED_DOWN: i64 = 10;
const QUIETEST_VOLUME: i64 = 1;

impl Stems {
    pub(super) fn new(document: &Document, seed: i64) -> Result<Stems, String> {
        let mut master = document.song().mixer(MixerPlace::Master);
        let volume = master.get(&VOLUME);
        let quiet = (volume / TURNED_DOWN).max(QUIETEST_VOLUME);
        master
            .set(&VOLUME, Some(quiet))
            .map_err(|error| error.into_message())?;
        let changed = changed_copy(document, |set, song| {
            if let Some(song) = set.song_mut(song) {
                song.set_mixer(MixerPlace::Master, &master);
            }
        });
        let grid = realized(&changed, seed)?;
        Ok(Stems {
            document: changed,
            grid,
            seed,
            turned_down: volume as f64 / quiet as f64,
        })
    }

    /// The song with every note at its track's own velocity, whatever its patterns write.
    pub(super) fn at_one_velocity(document: &Document, seed: i64) -> Result<Stems, String> {
        let changed = changed_copy(document, |set, _| {
            let patterns = set.items(SetSectionWords::PATTERNS);
            let names: Vec<String> = patterns.iter().map(|(name, _)| name.clone()).collect();
            for name in names {
                if let Some(pattern) = set.pattern_mut(&name) {
                    pattern.clear_rows(&[PatternRowWords::VELOCITY]);
                }
            }
        });
        Stems::new(&changed, seed)
    }

    /// The tracks that sound: those not muted that play a clip and whose instrument plays here, in the song's order.
    pub(super) fn sounding(&self) -> Vec<TrackId> {
        let plays_clip = |track: &TrackId| {
            self.grid
                .rows
                .iter()
                .any(|row| row.clip_of(*track).is_some())
        };
        let columns = self.grid.columns.iter().filter(|column| !column.mute);
        columns
            .map(|column| column.id)
            .filter(|track| plays_clip(track) && self.instrument(*track).is_some())
            .collect()
    }

    /// The instrument a track plays through, where it plays here and not on a MIDI port.
    pub(super) fn instrument(&self, track: TrackId) -> Option<&Instrument> {
        let instrument = self.document.song().track_instrument(track)?;
        (instrument.uses_fluidsynth() || instrument.is_built_in()).then_some(instrument)
    }

    /// Whether a drum track's sound is one drum whatever its note, as a built-in drum's is and a kit's is not.
    pub(super) fn is_one_drum(&self, track: TrackId) -> bool {
        let is_built_in = |instrument: &Instrument| instrument.is_built_in();
        self.instrument(track).is_some_and(is_built_in)
            && self.document.song().track_type(track) != TrackType::Kit
    }

    pub(super) fn song(&self) -> &ExportedSong {
        &self.grid
    }

    /// The scenes that play, in order.
    pub(super) fn scenes(&self) -> Result<Vec<PlayedScene>, String> {
        let mut starts = Vec::new();
        for column in &self.grid.columns {
            let track = timed_track(&self.grid, column.id).map_err(|error| error.to_string())?;
            starts.extend(track.into_iter().flat_map(|track| track.scene_starts));
        }
        starts.sort_by(f64::total_cmp);
        starts.dedup();
        let end = song_seconds(&self.grid).map_err(|error| error.to_string())?;
        let ends = starts.iter().skip(1).copied().chain([end]);
        let bar = self.grid.time_signature.bar_length().to_float() * QUARTERS_A_WHOLE_NOTE;
        let rows = self.grid.rows.iter().filter(|row| !row.clips.is_empty());
        let scenes = rows
            .zip(starts.iter().zip(ends))
            .map(|(row, (start, end))| PlayedScene {
                name: row.name.clone(),
                start: *start,
                end,
                two_bars: PAIR as f64 * bar * SECONDS_A_MINUTE
                    / row.tempo.unwrap_or(self.grid.tempo),
            });
        Ok(scenes.collect())
    }

    /// The notes a track strikes, in seconds from the song's start.
    pub(super) fn strikes(&self, track: TrackId) -> Result<Vec<TimedNote>, String> {
        let played = timed_track(&self.grid, track).map_err(|error| error.to_string())?;
        let notes = played.into_iter().flat_map(|track| track.notes);
        Ok(notes.filter(|note| note.velocity > 0).collect())
    }

    /// The whole song's sound, before the guard.
    pub(super) fn mix(&self) -> Result<RenderedSound, String> {
        let mut sound = render_song(
            &SongToRender::new(&self.document, &self.grid, self.seed),
            &ExportProgress::default(),
        )
        .map_err(PlaybackError::into_message)?;
        for sample in &mut sound.samples {
            *sample *= self.turned_down;
        }
        Ok(sound)
    }

    /// The sound of one track alone.
    pub(super) fn alone(&mut self, track: TrackId) -> Result<RenderedSound, String> {
        let mutes: Vec<bool> = self.grid.columns.iter().map(|column| column.mute).collect();
        for column in &mut self.grid.columns {
            column.mute = column.id != track;
        }
        let sound = self.mix();
        for (column, mute) in self.grid.columns.iter_mut().zip(mutes) {
            column.mute = mute;
        }
        sound
    }
}
