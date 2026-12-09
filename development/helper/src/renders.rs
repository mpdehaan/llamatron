// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The render steps: the timelines, the clips and the songs rendered, and the MIDI and Live exports.

use llamatron_strings::characters;

use super::players::{is_tempo_message, made_up_routes};
use super::RENDER_SEED;

/// Every song of a set rendered from one seed and laid out as real-time playback's timeline, an event a line.
pub(super) fn timelines(
    setlist: &llamatron_model::objects::setlist::Setlist,
) -> llamatron_engine::error::Rendered<String> {
    let mut texts = Vec::new();
    for name in setlist.song_names() {
        let Some(song) = setlist.song(name) else {
            continue;
        };
        texts.push(format!("song {name}"));
        let grid = llamatron_engine::realizer::SongRealizer::new(setlist, song, Some(RENDER_SEED))
            .render()?;
        let routes = made_up_routes(&song.track_names());
        for event in llamatron_tracker::playback::realtime::timeline::song_timeline(&grid, &routes)?
            .into_iter()
            .filter(|event| !is_tempo_message(event))
        {
            texts.push(format!(
                "{} {} {} {} {} {} {} {} {}",
                event.whole,
                llamatron_math::number::shortest_float_text(event.seconds),
                event.port,
                event.channel,
                event.kind,
                event.number,
                event.value,
                event.tag.scene,
                event.tag.track
            ));
        }
    }
    Ok(texts
        .join("\n")
        .trim_end_matches(characters::NEWLINE)
        .to_string())
}

/// A rendered clip's lines: its length, then each note's start, end, pitch and velocity, then each CC message.
pub(super) fn clip_lines(
    track: &str,
    clip: &llamatron_engine::clip::FinishedClip,
) -> llamatron_engine::error::Rendered<Vec<String>> {
    let (notes, length) = llamatron_engine::timing::timed_events(clip, clip.scale.as_ref())?;
    let mut lines = vec![format!("  {track} length {length}")];
    for note in notes {
        lines.push(format!(
            "    {} {} {} {}",
            note.start, note.end, note.midi_number, note.velocity
        ));
    }
    for control in &clip.controls {
        let slide = if control.slide { "True" } else { "False" };
        lines.push(format!(
            "    cc {} {} {} {slide}",
            control.time, control.number, control.value
        ));
    }
    Ok(lines)
}

pub(super) fn rendered_songs(
    setlist: &llamatron_model::objects::setlist::Setlist,
) -> llamatron_engine::error::Rendered<String> {
    let mut texts = Vec::new();
    for name in setlist.song_names() {
        let Some(song) = setlist.song(name) else {
            continue;
        };
        texts.push(format!("song {name}"));
        let grid = llamatron_engine::realizer::SongRealizer::new(setlist, song, Some(RENDER_SEED))
            .render()?;
        let mut lines = Vec::new();
        for (place, row) in grid.rows.iter().enumerate() {
            let tempo = row
                .tempo
                .map(llamatron_math::number::shortest_float_text)
                .unwrap_or("None".to_string());
            lines.push(format!("scene {place} tempo {tempo}"));
            for (time, tempo) in &row.tempo_changes {
                lines.push(format!(
                    "  tempo {time} {}",
                    llamatron_math::number::shortest_float_text(*tempo)
                ));
            }
            for track in &grid.tracks {
                let Some((_, clip)) = row.clips.iter().find(|(found, _)| found == track) else {
                    continue;
                };
                lines.extend(clip_lines(track, clip)?);
            }
        }
        texts.push(lines.join("\n"));
    }
    Ok(texts.join("\n"))
}

/// Every MIDI file each song of a set exports from one seed, one line a file with its name and its SHA-512.
pub(super) fn exported_midi(
    setlist: &llamatron_model::objects::setlist::Setlist,
    stem: &str,
) -> llamatron_engine::error::Rendered<String> {
    use llamatron_exporters::midi;
    let mut lines = Vec::new();
    for name in setlist.song_names() {
        let Some(song) = setlist.song(name) else {
            continue;
        };
        let grid = llamatron_engine::realizer::SongRealizer::new(setlist, song, Some(RENDER_SEED))
            .render()?;
        let base = format!("{stem}_{name}");
        let mut files = midi::clip_tree(&grid, &base)?;
        files.push(midi::song_file(&grid, &base, midi::SongFileKind::Plain)?);
        files.extend(midi::stems(&grid, &base)?);
        files.push(midi::song_file(
            &grid,
            &base,
            midi::SongFileKind::GeneralMidi,
        )?);
        for (filename, bytes) in files {
            let digest: String = llamatron_math::sha512::sha512(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            lines.push(format!("{filename} {digest}"));
        }
    }
    Ok(lines.join("\n"))
}

/// Each song of a set as a Live set from one seed, the SHA-512 of its XML before it is zipped, or that it is refused.
pub(super) fn exported_live(
    setlist: &llamatron_model::objects::setlist::Setlist,
) -> llamatron_engine::error::Rendered<String> {
    let mut lines = Vec::new();
    for name in setlist.song_names() {
        let Some(song) = setlist.song(name) else {
            continue;
        };
        let grid = llamatron_engine::realizer::SongRealizer::new(setlist, song, Some(RENDER_SEED))
            .render()?;
        match llamatron_exporters::live::live_set(
            &grid,
            llamatron_exporters::live::DEFAULT_TEMPLATE,
        ) {
            Ok(xml) => {
                let digest: String = llamatron_math::sha512::sha512(&xml)
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect();
                lines.push(format!("{name} {digest}"));
            }
            Err(llamatron_engine::error::RenderError::Refused(_)) => {
                lines.push(format!("{name} refused"));
            }
        }
    }
    Ok(lines.join("\n"))
}

/// A new set, as the Python's Setlist.new() makes one.
pub(super) const NEW_SET: &str = include_str!("../../comparisons/sets/new_set.yml");
