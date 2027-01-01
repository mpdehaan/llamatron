// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists that sort the set's patterns for a person to find one, by their groups or by the tracks that play them, and
//! the facts told of one pattern.

use std::collections::{HashMap, HashSet};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::MSG_CLIPS_COUNTED;
use llamatron_strings::text::window::{
    MSG_ALL_PATTERNS, MSG_PATTERNS_BY_GROUP, MSG_PATTERNS_BY_TRACK, MSG_PATTERNS_IN_OTHER_SONGS,
    MSG_PATTERNS_NOT_USED, MSG_PATTERN_FACTS, MSG_PATTERN_IN_GROUP, MSG_PATTERN_IN_NO_GROUP,
    MSG_PATTERN_NOT_USED, MSG_PATTERN_USED, MSG_USE_TRACK_IN_SCENE, MSG_USE_TRACK_IN_SCENE_OF_SONG,
    MSG_WINDOW_UNGROUPED,
};
use llamatron_strings::{named, shown};

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::ids::TrackId;
use crate::objects::pattern::{GROUP, STEP_SIZE, TIME_SIGNATURE};
use crate::objects::setlist::uses::{clip_slots_naming, counted};
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::objects::track_type::TRACK_TYPE;
use crate::pages::lists::ListGroupKind;

/// The most clips named after the count of those that play a pattern.
const MOST_USES_NAMED: usize = 3;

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

    /// The rows of the list, each with those of the given patterns that it shows, in their order.
    pub fn rows(self, scope: ReadScope<'_>, patterns: &[String]) -> Vec<PatternListRow> {
        let all = PatternListRow::new(MSG_ALL_PATTERNS, PatternFilter::All, patterns.to_vec());
        let sorted = match self {
            PatternListView::ByGroup => rows_by_group(scope.setlist(), patterns),
            PatternListView::ByTrack => rows_by_track(scope, patterns),
        };
        [all].into_iter().chain(sorted).collect()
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

/// A row for each track of the current song in Arrange's order, then one for the patterns that only other songs play,
/// and one for those that no clip plays.
fn rows_by_track(scope: ReadScope<'_>, patterns: &[String]) -> Vec<PatternListRow> {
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
    let mut rows: Vec<PatternListRow> =
        song.shown_tracks().into_iter().map(|track| of_track(track.id())).collect();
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

/// A pattern's kind, its length and its group, such as "Melodic · 2 bars of 1/16 · no group"; none where the set has no
/// such pattern.
pub fn pattern_facts(setlist: &Setlist, name: &str) -> Option<String> {
    let pattern = setlist.pattern(name)?;
    let bars = pattern.length() / pattern.get(&TIME_SIGNATURE).bar_length();
    let group = match pattern.own(&GROUP) {
        Some(group) => named(MSG_PATTERN_IN_GROUP, &[(fill::NAME, group.into())]),
        None => MSG_PATTERN_IN_NO_GROUP.to_string(),
    };
    Some(named(
        MSG_PATTERN_FACTS,
        &[
            (fill::KIND, pattern.get(&TRACK_TYPE).label().into()),
            (fill::LENGTH, shown::bars(bars).into()),
            (fill::SIZE, pattern.get(&STEP_SIZE).to_string().into()),
            (fill::GROUP, group.into()),
        ],
    ))
}

/// The clips that play a pattern or morph into it, counted and the first of them named by their tracks and scenes, a
/// clip of a song other than the current one by its song too.
pub fn pattern_uses(scope: ReadScope<'_>, name: &str) -> String {
    let clips = clip_slots_naming(scope.setlist(), SetSectionWords::PATTERNS, name);
    if clips.is_empty() {
        return MSG_PATTERN_NOT_USED.to_string();
    }
    let place = |(song_name, scene, track): &(String, usize, TrackId)| {
        let song = scope.setlist().song(song_name)?;
        let is_current = song_name == scope.song_name();
        let words =
            if is_current { MSG_USE_TRACK_IN_SCENE } else { MSG_USE_TRACK_IN_SCENE_OF_SONG };
        let places = [
            (fill::TRACK, song.track_name(*track).into()),
            (fill::SCENE, song.scene_own_name(*scene).into()),
            (fill::SONG, song_name.as_str().into()),
        ];
        Some(named(words, &places))
    };
    let places: Vec<String> = clips.iter().filter_map(place).collect();
    named(
        MSG_PATTERN_USED,
        &[
            (fill::CLIPS, counted(clips.len(), MSG_CLIPS_COUNTED).into()),
            (fill::USES, shown::first_names(&places, MOST_USES_NAMED).into()),
        ],
    )
}
