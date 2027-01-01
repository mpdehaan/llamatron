// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists that sort the set's patterns for a person to find one, by their groups or by the tracks that play them, and
//! where one pattern is used.

use std::collections::{HashMap, HashSet};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::named;
use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::MSG_CLIPS_COUNTED;
use llamatron_strings::text::window::{
    MSG_ALL_OF_KIND, MSG_ALL_PATTERNS, MSG_PATTERNS_BY_GROUP, MSG_PATTERNS_BY_TRACK,
    MSG_PATTERNS_IN_OTHER_SONGS, MSG_PATTERNS_NOT_USED, MSG_PATTERN_NOT_USED, MSG_PATTERN_USED,
    MSG_SCENE_OF_SONG, MSG_WINDOW_UNGROUPED,
};

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::ids::TrackId;
use crate::objects::pattern::GROUP;
use crate::objects::setlist::uses::{clip_slots_naming, counted};
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::objects::track_type::TrackType;
use crate::pages::lists::ListGroupKind;

/// What sorts the patterns into the rows of a list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PatternListView {
    #[default]
    ByGroup,
    ByTrack,
}

/// Which patterns a row of a list shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PatternFilter {
    #[default]
    All,
    Group(ListGroupKind),
    Track(TrackId),
    /// Those that only clips of songs other than the current one play.
    OtherSongs,
    NotUsed,
}

/// A row of a list: its title, and the patterns it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternListRow {
    pub title: String,
    pub filter: PatternFilter,
    pub names: Vec<String>,
}

impl PatternListRow {
    fn new(title: &str, filter: PatternFilter, names: Vec<String>) -> PatternListRow {
        PatternListRow { title: title.to_string(), filter, names }
    }
}

/// The patterns that the clips of a song play, by the track of the clip, and all of them together.
#[derive(Default)]
struct SongPatterns {
    by_track: HashMap<TrackId, HashSet<String>>,
    all: HashSet<String>,
}

impl SongPatterns {
    fn of(song: &Song) -> SongPatterns {
        let mut played = SongPatterns::default();
        for (track, clip) in song.scenes().iter().flat_map(|scene| scene.clip_slots()) {
            let names = clip.played_patterns();
            played.all.extend(names.iter().cloned());
            played.by_track.entry(*track).or_default().extend(names);
        }
        played
    }
}

impl PatternListView {
    pub const ALL: [PatternListView; 2] = [PatternListView::ByGroup, PatternListView::ByTrack];

    pub fn label(self) -> &'static str {
        match self {
            PatternListView::ByGroup => MSG_PATTERNS_BY_GROUP,
            PatternListView::ByTrack => MSG_PATTERNS_BY_TRACK,
        }
    }

    /// The rows of the list, each with those of the given patterns, which are of some kinds, that it shows, in their
    /// order; of the tracks, those of these kinds.
    pub fn rows(
        self,
        scope: ReadScope<'_>,
        patterns: &[String],
        kinds: &[TrackType],
    ) -> Vec<PatternListRow> {
        let all = PatternListRow::new(&all_title(kinds), PatternFilter::All, patterns.to_vec());
        let sorted = match self {
            PatternListView::ByGroup => rows_by_group(scope.setlist(), patterns),
            PatternListView::ByTrack => rows_by_track(scope, patterns, kinds),
        };
        [all].into_iter().chain(sorted).collect()
    }
}

/// The title of the row that shows every pattern of some kinds, which names the kind where it is one.
fn all_title(kinds: &[TrackType]) -> String {
    match kinds {
        [kind] => named(MSG_ALL_OF_KIND, &[(fill::KIND, kind.name_in_text().into())]),
        _ => MSG_ALL_PATTERNS.to_string(),
    }
}

/// A row for each group by name, then one for the patterns in none.
fn rows_by_group(setlist: &Setlist, patterns: &[String]) -> Vec<PatternListRow> {
    let mut names_by_group: HashMap<Option<String>, Vec<String>> = HashMap::new();
    for name in patterns {
        let group = setlist.pattern(name).and_then(|pattern| pattern.own(&GROUP));
        names_by_group.entry(group).or_default().push(name.clone());
    }
    let mut take =
        |group: Option<&str>| names_by_group.remove(&group.map(str::to_string)).unwrap_or_default();
    let mut rows = Vec::new();
    for group in setlist.pattern_groups() {
        let names = take(Some(&group));
        let filter = PatternFilter::Group(ListGroupKind::Named(group.clone()));
        rows.push(PatternListRow::new(&group, filter, names));
    }
    let title = MSG_WINDOW_UNGROUPED.to_uppercase();
    rows.push(PatternListRow::new(
        &title,
        PatternFilter::Group(ListGroupKind::Ungrouped),
        take(None),
    ));
    rows
}

/// A row for each track of the current song of some kinds, in Arrange's order, then one for the patterns that only other
/// songs play, and one for those that no clip plays.
fn rows_by_track(
    scope: ReadScope<'_>,
    patterns: &[String],
    kinds: &[TrackType],
) -> Vec<PatternListRow> {
    let (setlist, song) = (scope.setlist(), scope.song());
    let here = SongPatterns::of(song);
    let elsewhere: HashSet<String> = (setlist.song_names().into_iter())
        .filter(|name| *name != scope.song_name())
        .filter_map(|name| setlist.song(name))
        .flat_map(|song| SongPatterns::of(song).all)
        .collect();
    let chosen = |is_shown: &dyn Fn(&String) -> bool| -> Vec<String> {
        patterns.iter().filter(|name| is_shown(name)).cloned().collect()
    };
    let none = HashSet::new();
    let of_track = |track: TrackId| {
        let played = here.by_track.get(&track).unwrap_or(&none);
        let names = chosen(&|name| played.contains(name));
        PatternListRow::new(&song.track_name(track), PatternFilter::Track(track), names)
    };
    let tracks = song.shown_tracks().into_iter().map(|track| track.id());
    let tracks = tracks.filter(|track| kinds.contains(&song.track_type(*track)));
    let mut rows: Vec<PatternListRow> = tracks.map(of_track).collect();
    let only_elsewhere = chosen(&|name| elsewhere.contains(name) && !here.all.contains(name));
    let unused = chosen(&|name| !elsewhere.contains(name) && !here.all.contains(name));
    rows.push(PatternListRow::new(
        MSG_PATTERNS_IN_OTHER_SONGS,
        PatternFilter::OtherSongs,
        only_elsewhere,
    ));
    rows.push(PatternListRow::new(MSG_PATTERNS_NOT_USED, PatternFilter::NotUsed, unused));
    rows
}

/// The clips that play a pattern or morph into it, counted, and the scenes they are in, a scene of a song other than the
/// current one with its song.
pub fn pattern_uses(scope: ReadScope<'_>, name: &str) -> String {
    let clips = clip_slots_naming(scope.setlist(), SetSectionWords::PATTERNS, name);
    if clips.is_empty() {
        return MSG_PATTERN_NOT_USED.to_string();
    }
    let mut scenes: Vec<(&str, usize)> =
        clips.iter().map(|(song, scene, _)| (song.as_str(), *scene)).collect();
    scenes.dedup();
    let shown_scene = |(song_name, scene): &(&str, usize)| {
        let name = scope.setlist().song(song_name)?.scene_name(*scene);
        if *song_name == scope.song_name() {
            return Some(name);
        }
        let words = [(fill::SCENE, name.into()), (fill::SONG, (*song_name).into())];
        Some(named(MSG_SCENE_OF_SONG, &words))
    };
    let scenes: Vec<String> = scenes.iter().filter_map(shown_scene).collect();
    named(
        MSG_PATTERN_USED,
        &[
            (fill::CLIPS, counted(clips.len(), MSG_CLIPS_COUNTED).into()),
            (fill::SCENES, listed(&scenes).into()),
        ],
    )
}
