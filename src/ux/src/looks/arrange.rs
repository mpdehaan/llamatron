// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange, worked out from the open set's song each time it is described: the tracks in Arrange's order, the melodic
//! group then the drums, each group ending in the place that adds a track of its kind; a row a scene, with its number,
//! name and length; a cell a track, with its clip's name and marks where it has one; and the place that adds a scene.
//! Every place is numbered in that order, from the corner on, as is every light. The pictures its clips show are a
//! part of their own, one for each pattern.

use std::ops::RangeInclusive;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::realizer::lengths::Lengths;
use llamatron_model::objects::clip::{ClipSlot, LOOP, REPEAT};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::setlist::shown::exact_text;
use llamatron_model::objects::song::{Song, TEMPO};
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_playback::clock::clock;
use llamatron_strings::named;
use llamatron_strings::text::window::MSG_WINDOW_ARRANGE_ADD;
use llamatron_strings::text::{fill, marks};

use crate::description::arrange::{
    UiAddSceneDrops, UiArrangeCell, UiArrangeCorner, UiArrangeDescription, UiClipSummary,
    UiSceneHeader, UiSceneRow, UiTrackGroup, UiTrackHalf, UiTrackHeader,
};
use crate::lights::UiLightId;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The passes a clip shows a box each for, more than one and no more than can be counted at a glance.
const COUNTED_PASSES: RangeInclusive<u32> = 2..=16;

/// The next number of each kind Arrange gives out: its places' and its lights'.
#[derive(Default)]
struct UiArrangeNumbers {
    target: u32,
    light: u32,
}

impl UiArrangeNumbers {
    fn target(&mut self) -> UiTargetId {
        let target = UiTargetId(UiTargetRange::Page.first() + self.target);
        self.target += 1;
        target
    }

    fn light(&mut self) -> UiLightId {
        self.light += 1;
        UiLightId(self.light)
    }
}

/// Arrange as the open set's current song shows it, and the song's length as the clock shows it while nothing plays,
/// both from one estimate of the song's lengths.
pub struct UiArrangement {
    pub arrange: UiArrangeDescription,
    pub length_text: String,
}

/// Arrange as the open set's current song shows it, the cursor on the first scene, with the song's length.
pub fn describe_arrange(document: &Document) -> UiArrangement {
    let song = document.song();
    let mut numbers = UiArrangeNumbers::default();
    let corner = UiArrangeCorner { target: numbers.target(), tempo_text: tempo_text(song) };
    let track_groups = track_groups(song, &mut numbers);
    let tracks: Vec<TrackId> =
        track_groups.iter().flat_map(|group| &group.tracks).map(|track| track.id).collect();
    let lengths = Lengths::estimate(document.setlist(), song);
    let length_text = clock(lengths.song_seconds());
    let arranged = UiArrangedSong { song, lengths, tracks, groups: track_groups.len() };
    let scenes: Vec<UiSceneRow> =
        (0..song.scenes().len()).map(|index| arranged.scene_row(index, &mut numbers)).collect();
    // On the first scene, else on the corner, as the text UI's cursor started.
    let cursor = Some(scenes.first().map_or(corner.target, |row| row.header.target));
    let arrange = UiArrangeDescription {
        song_name: document.current_song_name().to_string(),
        add_text: MSG_WINDOW_ARRANGE_ADD.to_string(),
        play_hint: None,
        looping_mark: marks::MSG_LOOPING_MARK.to_string(),
        corner,
        track_groups,
        scenes,
        add_scene: numbers.target(),
        add_scene_drops: arranged.add_scene_drops(&mut numbers),
        cursor,
        song_settings: None,
    };
    UiArrangement { arrange, length_text }
}

/// A song's tempo, such as "156 BPM".
fn tempo_text(song: &Song) -> String {
    named(marks::MSG_TEMPO_SHOWN, &[(fill::TEMPO, exact_text(song.get(&TEMPO)).as_str().into())])
}

/// How many times a clip plays through before it is done: its repeats, and once where it loops.
fn passes(clip: &ClipSlot) -> u32 {
    let repeat = if clip.get(&LOOP) { 1 } else { clip.get(&REPEAT) };
    u32::try_from(repeat).unwrap_or(1)
}

/// The name of what a track plays through, its own instrument or another track's.
fn instrument_name(song: &Song, track: &Track) -> String {
    let played = song.track_instrument(track.id()).unwrap_or_else(|| track.own_instrument());
    played.shown_name(track.get(&TRACK_TYPE))
}

/// The melodic tracks, then the drum tracks, each group in the file's order.
fn track_groups(song: &Song, numbers: &mut UiArrangeNumbers) -> Vec<UiTrackGroup> {
    let shown = song.shown_tracks();
    [false, true]
        .into_iter()
        .map(|is_drums| {
            let tracks = shown
                .iter()
                .filter(|track| track.is_drum() == is_drums)
                .map(|track| {
                    let kind = track.get(&TRACK_TYPE);
                    let mut half = |half: TrackHalf| UiTrackHalf {
                        target: numbers.target(),
                        icon: half.icon(kind),
                    };
                    UiTrackHeader {
                        upper: half(TrackHalf::Track),
                        lower: half(TrackHalf::Instrument),
                        name: song.track_name(track.id()),
                        instrument: instrument_name(song, track),
                        light: numbers.light(),
                        id: track.id(),
                    }
                })
                .collect();
            UiTrackGroup { tracks, is_drums, add_track: numbers.target() }
        })
        .collect()
}

/// The song as Arrange lays it out: its scenes' lengths, its tracks in Arrange's order and how many groups they stand
/// in.
struct UiArrangedSong<'a> {
    song: &'a Song,
    lengths: Lengths,
    tracks: Vec<TrackId>,
    groups: usize,
}

impl UiArrangedSong<'_> {
    /// A scene's row: its header, then a cell for each track in Arrange's order, and its cell of each group's `+`
    /// column.
    fn scene_row(&self, index: usize, numbers: &mut UiArrangeNumbers) -> UiSceneRow {
        let scene = &self.song.scenes()[index];
        let header = UiSceneHeader {
            target: numbers.target(),
            play: numbers.target(),
            number: u32::try_from(index + 1).unwrap_or(u32::MAX),
            name: self.song.scene_name(index),
            length_text: clock(self.lengths.scene_seconds(index)),
            light: numbers.light(),
            id: scene.id(),
        };
        let cells = self
            .tracks
            .iter()
            .map(|track| {
                let target = numbers.target();
                let clip = scene.clip_slot(*track).map(|clip| UiClipSummary {
                    name: clip.first_name(),
                    more_patterns: clip.more_patterns_text(),
                    marks: clip.marks(None),
                    picture: clip.first_pattern_name(),
                    passes: passes(clip),
                    has_pass_boxes: COUNTED_PASSES.contains(&passes(clip)),
                    play: numbers.target(),
                    light: numbers.light(),
                });
                UiArrangeCell { target, clip }
            })
            .collect();
        let add_tracks = (0..self.groups).map(|_| numbers.target()).collect();
        UiSceneRow { header, cells, add_tracks }
    }

    /// The row that adds a scene's cells a drag lands on: one under each track in Arrange's order, then one under each
    /// group's `+` column.
    fn add_scene_drops(&self, numbers: &mut UiArrangeNumbers) -> UiAddSceneDrops {
        let cells = self.tracks.iter().map(|_| numbers.target()).collect();
        let add_tracks = (0..self.groups).map(|_| numbers.target()).collect();
        UiAddSceneDrops { cells, add_tracks }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::Path;

    use llamatron_core::editing::icon::Icon;
    use llamatron_core::editing::word::ClosedSet as _;
    use llamatron_model::addresses::listed_item::ListedItem;
    use llamatron_model::commands::dialog::Answer;
    use llamatron_model::commands::operation::{Request, Target};
    use llamatron_model::objects::song::ADD_TRACK;
    use llamatron_model::objects::track_type::TrackType;
    use llamatron_strings::marks::MSG_LOOP_MARK;

    use super::*;
    use crate::testing::constants::TEST_SET;

    fn test_set() -> Document {
        Document::open(Path::new(TEST_SET)).expect("the tests' set opens")
    }

    /// Arrange shows the song as the set holds it: every scene in order, numbered from 1 and named, every track in
    /// Arrange's order, and in each cell the clip the scene holds for the track, by its name, a looping clip marked.
    #[test]
    fn arrange_shows_every_scene_track_and_clip_the_song_holds() {
        let document = test_set();
        let song = document.song();
        let arrange = describe_arrange(&document).arrange;
        let shown: Vec<(TrackId, String)> =
            arrange.tracks().map(|track| (track.id, track.name.clone())).collect();
        let held: Vec<(TrackId, String)> = song
            .shown_tracks()
            .into_iter()
            .map(|track| (track.id(), song.track_name(track.id())))
            .collect();
        assert_eq!(shown, held);
        assert_eq!(arrange.scenes.len(), song.scenes().len());
        for (index, row) in arrange.scenes.iter().enumerate() {
            assert_eq!(row.header.number as usize, index + 1);
            assert_eq!(row.header.name, song.scene_name(index));
            let clips = shown.iter().map(|(track, _)| song.scenes()[index].clip_slot(*track));
            for (cell, clip) in row.cells.iter().zip(clips) {
                let summary = cell
                    .clip
                    .as_ref()
                    .map(|clip| (clip.name.clone(), clip.marks.contains(MSG_LOOP_MARK)));
                let expected = clip.map(|clip| (clip.first_name(), clip.get(&LOOP)));
                assert_eq!(summary, expected);
            }
        }
    }

    /// Every place on Arrange and every light has a number of its own, the cursor starting on the first scene.
    #[test]
    fn every_place_and_light_on_arrange_is_numbered_apart() {
        let arrange = describe_arrange(&test_set()).arrange;
        let places: Vec<UiTargetId> =
            arrange.places().into_iter().map(|(target, _)| target).collect();
        assert_eq!(places.iter().collect::<HashSet<_>>().len(), places.len());
        let mut lights: Vec<UiLightId> = arrange.tracks().map(|track| track.light).collect();
        for row in &arrange.scenes {
            lights.push(row.header.light);
            lights.extend(
                row.cells.iter().filter_map(|cell| cell.clip.as_ref()).map(|clip| clip.light),
            );
        }
        assert_eq!(lights.iter().map(|light| light.0).collect::<HashSet<_>>().len(), lights.len());
        assert_eq!(arrange.cursor, arrange.scenes.first().map(|row| row.header.target));
    }

    /// Each track's header carries the music symbol on its upper half and its kind's own on its lower half, a melodic
    /// track's, a drum voice's and a kit's each its own, on a new set given a track of every kind.
    #[test]
    fn each_track_header_carries_the_music_symbol_above_its_kinds_own() {
        let mut document = Document::new_set().expect("a new set");
        for kind in TrackType::ALL {
            let target = Target::NewTrack { after: None, is_drums: kind.is_drum() };
            let answers = kind.is_drum().then(|| Answer::Word(kind.label())).into_iter().collect();
            let request = Request { target, answers };
            document
                .change_whole_set(|scope, random| ADD_TRACK.apply(scope, &request, random))
                .expect("a track of the kind is added");
        }
        let song = document.song();
        let arrange = describe_arrange(&document).arrange;
        let mut kinds = HashSet::new();
        for header in arrange.tracks() {
            let kind = song.track_type(header.id);
            let icons = [header.upper.icon, header.kind_icon()];
            assert_eq!(icons, [Icon::Music, kind.icon()], "{}", header.name);
            kinds.insert(kind.word());
        }
        assert_eq!(kinds.len(), TrackType::ALL.len(), "a new set shows a track of every kind");
    }

    /// A new set's song of no tracks still offers a place to add a track of each kind and one to add a scene.
    #[test]
    fn a_song_of_no_tracks_offers_to_add_a_track_of_each_kind() {
        let mut document = Document::new_set().expect("a new set");
        for track in document.song().track_ids() {
            let deleted = ListedItem::Track(track);
            document
                .change_whole_set(|scope, _| deleted.delete(scope))
                .expect("the track is deleted");
        }
        let arrange = describe_arrange(&document).arrange;
        assert_eq!(arrange.tracks().count(), 0);
        let kinds: Vec<bool> = arrange.track_groups.iter().map(|group| group.is_drums).collect();
        assert_eq!(kinds, [false, true]);
        assert!(arrange.scenes.iter().all(|row| row.cells.is_empty()));
    }
}
