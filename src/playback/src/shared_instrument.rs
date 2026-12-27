// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tracks that play one instrument play on it together, as one person would: a note that several play at once
//! ends when the last of them ends it, and the instrument is as loud as the quietest of their fades says.

use std::collections::HashMap;

use llamatron_engine::error::Rendered;
use llamatron_engine::fades::gain_changes;
use llamatron_engine::realizer::grid::{ExportedScene, ExportedSong};
use llamatron_engine::song_events::{timed_track, TimedTrack};
use llamatron_math::Rational;
use llamatron_model::objects::ids::TrackId;
use llamatron_strings::utils::pairs::lookup;

use crate::realtime::timeline::TrackOutput;

/// A gain and the moment it is set at.
pub(crate) type GainChange<Moment> = (Moment, f64);

/// The gain of an instrument at each change of any of its tracks' own: the quietest that they have then.
fn quietest_gains<Moment: Copy + PartialOrd>(
    tracks: &[Vec<GainChange<Moment>>],
) -> Vec<GainChange<Moment>> {
    let mut moments: Vec<Moment> = tracks.iter().flatten().map(|(moment, _)| *moment).collect();
    moments.sort_by(|one, other| one.partial_cmp(other).unwrap_or(std::cmp::Ordering::Equal));
    moments.dedup();
    let quietest_at = |moment: Moment| {
        let gain_of = |track: &Vec<GainChange<Moment>>| {
            track.iter().rev().find(|(changed, _)| *changed <= moment).map(|(_, gain)| *gain)
        };
        (moment, tracks.iter().filter_map(gain_of).fold(f64::INFINITY, f64::min))
    };
    moments.into_iter().map(quietest_at).collect()
}

/// The gain that the fades of a row's clips set on the instrument of a track's route, in whole notes from the row's
/// start: those of every track of a grid that is not muted and plays that instrument.
pub(crate) fn instrument_gains(
    grid: &ExportedSong,
    row: &ExportedScene,
    routes: &[(TrackId, TrackOutput)],
    track: TrackId,
) -> Rendered<Vec<GainChange<Rational>>> {
    let owner_of = |each: TrackId| lookup(routes, &each).and_then(|route| route.owner);
    let shares = |each: TrackId| {
        each == track || owner_of(each).is_some_and(|owner| Some(owner) == owner_of(track))
    };
    let mut tracks = Vec::new();
    for column in grid.columns.iter().filter(|column| !column.mute && shares(column.id)) {
        if let Some(clip) = row.clip_of(column.id) {
            tracks.push(gain_changes(&clip.fades, clip.total_length()?));
        }
    }
    Ok(quietest_gains(&tracks))
}

/// What some tracks play together on one instrument, in seconds as an export lays the song out; none where the grid has
/// none of them.
pub(crate) fn timed_instrument(
    grid: &ExportedSong,
    tracks: &[TrackId],
) -> Rendered<Option<TimedTrack>> {
    let mut played = Vec::new();
    for track in tracks {
        played.extend(timed_track(grid, *track)?);
    }
    let gains = timed_gains(&played);
    end_notes_with_the_last(&mut played);
    let together = played.into_iter().reduce(add_track);
    Ok(together.map(|together| TimedTrack { gains, ..together }))
}

/// The gain that some tracks' fades set on the instrument they play, in seconds: in each row, that of the tracks with a
/// clip there.
fn timed_gains(tracks: &[TimedTrack]) -> Vec<GainChange<f64>> {
    let mut starts: Vec<f64> =
        tracks.iter().flat_map(|track| track.scene_starts.iter().copied()).collect();
    starts.sort_by(f64::total_cmp);
    starts.dedup();
    let mut gains = Vec::new();
    for (place, start) in starts.iter().enumerate() {
        let end = starts.get(place + 1).copied().unwrap_or(f64::INFINITY);
        let in_row = |track: &TimedTrack| -> Vec<GainChange<f64>> {
            track.gains.iter().filter(|(at, _)| (*start..end).contains(at)).copied().collect()
        };
        let playing = tracks.iter().filter(|track| track.scene_starts.contains(start));
        gains.extend(quietest_gains(&playing.map(in_row).collect::<Vec<_>>()));
    }
    gains
}

/// Where a note is among several tracks' notes: its track's place, and its own in that track.
type NotePlace = (usize, usize);

/// A pitch that sounds: the places of the tracks that sound it, and the ends of it that wait for the last of them.
#[derive(Default)]
struct SharedNote {
    tracks: Vec<usize>,
    waiting_ends: Vec<NotePlace>,
}

/// Delay each end of a note that another of the tracks still sounds at that pitch to the end of the last of them; a line
/// of Words, which has no pitch of its own, ends as it is.
fn end_notes_with_the_last(tracks: &mut [TimedTrack]) {
    let mut places: Vec<NotePlace> = tracks
        .iter()
        .enumerate()
        .flat_map(|(track, timed)| (0..timed.notes.len()).map(move |note| (track, note)))
        .filter(|(track, note)| tracks[*track].notes[*note].details.words_line.is_none())
        .collect();
    // At one moment the notes that end come before those that start, as the sound engine plays them.
    let order = |(track, note): &NotePlace| {
        let timed = &tracks[*track].notes[*note];
        (timed.seconds, timed.velocity > 0)
    };
    places.sort_by(|one, other| {
        let ((seconds, starts), (other_seconds, other_starts)) = (order(one), order(other));
        seconds.total_cmp(&other_seconds).then(starts.cmp(&other_starts))
    });
    let mut sounding: HashMap<i64, SharedNote> = HashMap::new();
    for (track, note) in places {
        let timed = &tracks[track].notes[note];
        let (seconds, starts) = (timed.seconds, timed.velocity > 0);
        let shared = sounding.entry(timed.pitch).or_default();
        shared.tracks.retain(|each| *each != track);
        if starts {
            shared.tracks.push(track);
        } else if shared.tracks.is_empty() {
            for (waiting_track, waiting_note) in shared.waiting_ends.drain(..) {
                tracks[waiting_track].notes[waiting_note].seconds = seconds;
            }
        } else {
            shared.waiting_ends.push((track, note));
        }
    }
}

/// One track's notes and controllers with another's after them, played at the same tempos.
fn add_track(mut one: TimedTrack, other: TimedTrack) -> TimedTrack {
    let is_new = |start: &f64| !one.scene_starts.contains(start);
    let starts: Vec<f64> = other.scene_starts.into_iter().filter(is_new).collect();
    one.scene_starts.extend(starts);
    one.notes.extend(other.notes);
    one.endings.extend(other.endings);
    one.controls.extend(other.controls);
    one
}
