// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene's page: the notes of its tracks as they sound, drawn over its bars, under the scene's settings.

use llamatron_document::Document;
use llamatron_drawing::drawn::{TrackColor, TrackSound};
use llamatron_drawing::geometry::Size;
use llamatron_drawing::scene::{SceneSounds, SceneTrack};
use llamatron_engine::error::Rendered;
use llamatron_engine::realizer::scene_notes::{
    scene_notes, SceneNote, SceneNotesRequest, ScenePlays,
};
use llamatron_model::fundamentals::heard_chords::SoundingNote;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::pattern::kit_rows::{drums_of_notes, KitRow};
use llamatron_model::objects::scene::settings::MAX_SCENE_REPEAT;
use llamatron_model::objects::scene::REPEAT;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::page_kind;
use llamatron_model::pages::page_object::PageObject;
use llamatron_session::navigation::focus::FieldId;
use llamatron_strings::labels::{MSG_NO_NOTES_IN_SCENE, MSG_SCENE_NOTES_CAPTION};

use crate::description::details::{UiDetailsDescription, UiFieldDescription};
use crate::description::drawing::UiDrawing;
use crate::looks::bespoke::pattern::{drawing_room, header_room};
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{
    cells, describe_sourced_page, header_group, joined_headers, line_fields, name_field,
    UiDetailsNumbers, UiSourcedPage,
};
use crate::looks::pages::UiShownVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { kind: &page_kind::SCENE, describe };

fn describe(
    document: &Document,
    page: &UiSourcedPage,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let object = shown.visit.address.page_object(document.scope())?;
    let PageObject::Scene(scene) = &object else { return None };
    let mut described = describe_sourced_page(page, None, document)?;
    let numbers = UiDetailsNumbers::from_page(&described);
    let lines = lines_over_notes(page, &object.own_name(document.scope())?, document, numbers);
    let room = header_room(shown.room, least_value_cells);
    let lines = lines.into_iter().map(|line| header_group(line, room.least_value_cells));
    described.groups = joined_headers(lines.collect(), room.cells);
    let remark = match scene_sounds(document, scene.index, shown.seed) {
        Ok(sounds) if !sounds.tracks.is_empty() => {
            let room = drawing_room(shown.room);
            let size = Size { width: room.width, height: room.text_lines };
            let drawing = UiDrawing::new(None, sounds.drawing(size));
            described.grid = Some(drawing.with_caption(MSG_SCENE_NOTES_CAPTION));
            return Some(described);
        }
        Ok(_) => MSG_NO_NOTES_IN_SCENE.to_string(),
        Err(error) => error.to_string(),
    };
    described.tab_box.has_remarks = true;
    described.remarks = vec![remark];
    Some(described)
}

/// The lines of fields over a scene's notes: its name before the first of its page's lines, then each other line.
fn lines_over_notes(
    page: &UiSourcedPage,
    name: &str,
    document: &Document,
    mut numbers: UiDetailsNumbers,
) -> Vec<Vec<UiFieldDescription>> {
    let mut top = vec![name_field(name, numbers.target())];
    let lines = page.tabs.iter().flat_map(|tab| &tab.lines);
    let mut lines = lines.map(|line| line_fields(line, document, &mut numbers));
    top.extend(lines.next().unwrap_or_default());
    [vec![top], lines.collect()].concat()
}

/// The least cells of a value over the notes: of Name the longest name's, and of Repeat the most repeats'.
fn least_value_cells(field: &UiFieldDescription) -> u32 {
    match field.id() {
        Some(FieldId::Name) => MAX_NAME_LENGTH as u32,
        Some(FieldId::Setting { setting, .. }) if *setting == REPEAT.id() => {
            cells(&MAX_SCENE_REPEAT.to_string())
        }
        _ => 0,
    }
}

/// What a scene of the current song plays the first time through, its random parts those of a seed.
fn scene_sounds(document: &Document, index: usize, seed: i64) -> Rendered<SceneSounds> {
    let song = document.song();
    let played = scene_notes(
        document.setlist(),
        SceneNotesRequest {
            song_name: document.current_song_name(),
            index,
            plays: ScenePlays::First,
            written: false,
            seed: Some(seed),
        },
    )?;
    let ids = song.track_ids();
    let (drums, melodic): (Vec<&Track>, Vec<&Track>) =
        song.shown_tracks().into_iter().partition(|track| track.is_drum());
    let colored = |tracks: Vec<&Track>, sound: TrackSound| -> Vec<SceneTrack> {
        let playing = |(number, track): (usize, &Track)| {
            let place = ids.iter().position(|id| *id == track.id())?;
            let notes = notes_of(&played.notes, place);
            let drums = kit_drums(song, track, &notes);
            let (name, color) = (song.track_name(track.id()), TrackColor::new(sound, number));
            (!notes.is_empty()).then_some(SceneTrack { name, color, notes, drums })
        };
        tracks.into_iter().enumerate().filter_map(playing).collect()
    };
    let mut tracks = colored(melodic, TrackSound::Melodic);
    tracks.extend(colored(drums, TrackSound::Drum));
    Ok(SceneSounds { tracks, length: played.length, beat: played.beat, bar: played.bar })
}

/// The notes of the track at a place among the song's.
fn notes_of(notes: &[SceneNote], place: usize) -> Vec<SoundingNote> {
    let sounding = |note: &SceneNote| {
        let (start, end) = (note.start, note.end);
        SoundingNote { start, end, pitch: note.pitch, drum: note.drum }
    };
    notes.iter().filter(|note| note.track == place).map(sounding).collect()
}

/// The drums that a kit's track plays; none for a track of any other type.
fn kit_drums(song: &Song, track: &Track, notes: &[SoundingNote]) -> Vec<KitRow> {
    if song.track_type(track.id()) != TrackType::Kit {
        return Vec::new();
    }
    let pitches: Vec<i64> = notes.iter().map(|note| note.pitch).collect();
    drums_of_notes(song, track, &pitches)
}
