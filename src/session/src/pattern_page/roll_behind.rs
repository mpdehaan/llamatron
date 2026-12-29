// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What is behind the notes of a pattern's piano roll and where it is from: the chords under the pattern, from a track of
//! the scene of the clip its page is opened from, and the notes of another pattern compared with it; what a person chose
//! for each pattern, for as long as the set is open; and both worked out again as the set changes.

use std::sync::Arc;

use llamatron_document::history::Renames;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::constants::tabs;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::ids::{ClipId, TrackId};
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::pattern::playing_clips::PlayingClips;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::roll_backdrop::{NoteBehind, RollBackdrop};
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::chords_under::ChordTrack;

use crate::navigation::open_pages::VisitId;
use crate::set_session::SetSession;

/// The two fields over a piano roll that say where what is behind its notes is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollSource {
    ChordsFrom,
    CompareWith,
}

/// A choice of one of those fields: none, a track of the scene, or a pattern of the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RollSourceChoice {
    Nothing,
    Track(TrackId),
    Pattern(String),
}

/// What a piano roll shows behind its notes: the clip whose scene the chords are read from, the track they are read
/// from and those they could be, the pattern compared and those it could be, and the chords and the notes themselves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RollBehind {
    clip: Option<ClipId>,
    track: Option<TrackId>,
    tracks: Vec<TrackId>,
    compared: Option<String>,
    comparable: Vec<String>,
    backdrop: RollBackdrop,
}

impl RollBehind {
    pub fn backdrop(&self) -> &RollBackdrop {
        &self.backdrop
    }

    /// The scene the chords are read in, by its place in the song.
    pub fn scene_index(&self, scope: ReadScope<'_>) -> Option<usize> {
        let clip = self.clip?;
        scope.song().clip_scene(clip.scene, clip.track)
    }

    /// What a field shows as chosen.
    pub fn chosen(&self, source: RollSource) -> RollSourceChoice {
        let track = || self.track.map(RollSourceChoice::Track);
        let pattern = || self.compared.clone().map(RollSourceChoice::Pattern);
        let chosen = match source {
            RollSource::ChordsFrom => track(),
            RollSource::CompareWith => pattern(),
        };
        chosen.unwrap_or(RollSourceChoice::Nothing)
    }

    /// The choices of a field over the roll, none first: the other tracks of the clip's scene that are no drum's, in
    /// Arrange's order; or the set's other patterns that are no kit's, by name.
    pub fn choices(&self, source: RollSource) -> Vec<RollSourceChoice> {
        let mut choices = vec![RollSourceChoice::Nothing];
        match source {
            RollSource::ChordsFrom => {
                choices.extend(self.tracks.iter().copied().map(RollSourceChoice::Track));
            }
            RollSource::CompareWith => {
                choices.extend(self.comparable.iter().cloned().map(RollSourceChoice::Pattern));
            }
        }
        choices
    }
}

/// The tracks of a clip's scene that have a clip there, the clip's own and the drums' left out, in Arrange's order.
fn tracks_beside(scope: ReadScope<'_>, clip: ClipId) -> Vec<TrackId> {
    let song = scope.song();
    let has_clip = |track: &TrackId| song.clip_scene(clip.scene, *track).is_some();
    let melodic = song.shown_tracks().into_iter().filter(|track| !track.is_drum());
    melodic.map(Track::id).filter(|track| *track != clip.track).filter(has_clip).collect()
}

/// The patterns of a set that a pattern can be compared with, by name.
fn comparable_patterns(scope: ReadScope<'_>, pattern: &str) -> Vec<String> {
    let setlist = scope.setlist();
    let mut names = setlist.names_of(SetSectionWords::PATTERNS);
    names.retain(|name| name != pattern && setlist.pattern_type(name) != Some(TrackType::Kit));
    names.sort_by_cached_key(|name| name_order(name));
    names
}

/// What a person chose for the patterns' piano rolls while the set is open: for a pattern opened from a clip the track
/// its chords are from, and for a pattern the one compared with it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RollChoices {
    chords_from: Vec<(String, Option<ClipId>, ChordTrack)>,
    compared: Vec<(String, String)>,
}

impl RollChoices {
    /// Where the chords under a pattern opened from a clip are from: as chosen, else from the first track that plays
    /// chords.
    fn chords_from(&self, pattern: &str, clip: Option<ClipId>) -> ChordTrack {
        let is_it =
            |(name, at, _): &&(String, Option<ClipId>, ChordTrack)| name == pattern && *at == clip;
        self.chords_from.iter().find(is_it).map(|(_, _, from)| *from).unwrap_or_default()
    }

    /// The pattern a pattern is compared with; none where none is chosen.
    fn compared(&self, pattern: &str) -> Option<&str> {
        let is_it = |(name, _): &&(String, String)| name == pattern;
        self.compared.iter().find(is_it).map(|(_, other)| other.as_str())
    }

    fn choose_chords_from(&mut self, pattern: &str, clip: Option<ClipId>, from: ChordTrack) {
        self.chords_from.retain(|(name, at, _)| name != pattern || *at != clip);
        self.chords_from.push((pattern.to_string(), clip, from));
    }

    fn choose_compared(&mut self, pattern: &str, other: Option<String>) {
        self.compared.retain(|(name, _)| name != pattern);
        self.compared.extend(other.map(|other| (pattern.to_string(), other)));
    }

    /// Every pattern named under its new name, where a change of the set renamed it.
    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
        let shown = self.chords_from.iter_mut().map(|(name, _, _)| name);
        let compared = self.compared.iter_mut().flat_map(|(name, other)| [name, other]);
        shown.chain(compared).for_each(|name| renames.follow(name, SetSectionWords::PATTERNS));
    }
}

/// What a roll's backdrop is worked out from: the set as it was then, the page's visit, the choices, and the seed of
/// the play.
#[derive(PartialEq)]
pub(crate) struct RollBehindFrom {
    revision: u64,
    visit: VisitId,
    choices: RollChoices,
    seed: i64,
}

impl SetSession {
    /// What is behind the notes of the piano roll of the page on top worked out again, where the page shows a roll and
    /// the set, the choices or the play differ from what it was last worked out from.
    pub fn refresh_roll_behind(&mut self) {
        let visit = self.navigation.trail().top();
        let is_on_roll = visit.tab.is_none_or(|tab| tab == tabs::ROLL);
        let Some(name) = visit.address.pattern_name().filter(|_| is_on_roll) else { return };
        let from = RollBehindFrom {
            revision: self.document.revision(),
            visit: visit.id,
            choices: self.navigation.roll_choices().clone(),
            seed: self.playback.chords_seed(),
        };
        if self.roll_behind_from.as_ref() == Some(&from) {
            return;
        }
        let Some(behind) = self.roll_behind(name, visit.context.clip()) else { return };
        self.navigation.trail_mut().top_mut().pattern.put_behind(Arc::new(behind));
        self.roll_behind_from = Some(from);
    }

    /// What is behind a pattern's notes, its page opened from a clip or from none: the chords of the clip's scene, or,
    /// where the clip does not play the pattern, of the first clip of the song that does; none where the set has no such
    /// pattern.
    fn roll_behind(&self, name: &str, opened: Option<ClipId>) -> Option<RollBehind> {
        let (document, choices) = (&self.document, self.navigation.roll_choices());
        let scope = document.scope();
        document.setlist().pattern(name)?;
        let clips = PlayingClips::of(document.setlist(), name);
        let clip = opened.filter(|clip| clips.has_clip(scope, *clip));
        let clip = clip.or_else(|| clips.first_clip(scope));
        let tracks = clip.map(|clip| tracks_beside(scope, clip)).unwrap_or_default();
        let from = match choices.chords_from(name, clip) {
            ChordTrack::Track(track) if !tracks.contains(&track) => ChordTrack::FirstTrack,
            from => from,
        };
        let under = clip.map(|clip| self.playback.chords_under(document, (name, clip), from));
        let under = under.unwrap_or_default();
        let comparable = comparable_patterns(scope, name);
        let is_listed = |other: &&str| comparable.iter().any(|it| it == other);
        let compared = choices.compared(name).filter(is_listed);
        let notes = compared
            .map(|other| NoteBehind::compared(&Roll::of(scope, name), &Roll::of(scope, other)));
        Some(RollBehind {
            clip,
            track: under.track,
            tracks,
            compared: compared.map(str::to_string),
            backdrop: RollBackdrop::new(under.chords, notes.unwrap_or_default()),
            comparable,
        })
    }

    /// Choose what one of the fields over the piano roll of the page on top is from; nothing on another page.
    pub fn choose_roll_source(&mut self, source: RollSource, choice: RollSourceChoice) {
        let visit = self.navigation.trail().top();
        let Some(name) = visit.address.pattern_name().map(str::to_string) else { return };
        let clip = visit.pattern.behind().clip;
        let choices = self.navigation.roll_choices_mut();
        match (source, choice) {
            (RollSource::ChordsFrom, RollSourceChoice::Track(track)) => {
                choices.choose_chords_from(&name, clip, ChordTrack::Track(track));
            }
            (RollSource::ChordsFrom, _) => {
                choices.choose_chords_from(&name, clip, ChordTrack::Nowhere);
            }
            (RollSource::CompareWith, RollSourceChoice::Pattern(other)) => {
                choices.choose_compared(&name, Some(other));
            }
            (RollSource::CompareWith, _) => choices.choose_compared(&name, None),
        }
        self.refresh_roll_behind();
    }

    /// The choice of a field over the piano roll at a row of its list chosen; nothing past the list's last row.
    pub fn choose_roll_source_at(&mut self, source: RollSource, row: usize) {
        let choices = self.roll_source_choices(source);
        if let Some(choice) = choices.get(row) {
            self.choose_roll_source(source, choice.clone());
        }
    }

    /// The choice so many rows after the one chosen, going round from either end of the list to the other as every row
    /// of choices does.
    pub fn step_roll_source(&mut self, source: RollSource, by: i64) {
        let choices = self.roll_source_choices(source);
        let chosen = self.navigation.trail().top().pattern.behind().chosen(source);
        let at = choices.iter().position(|choice| *choice == chosen).unwrap_or(0) as i64;
        let count = choices.len().max(1) as i64;
        self.choose_roll_source_at(source, (at + by).rem_euclid(count) as usize);
    }

    /// Give a field over the piano roll back to what it starts on: the first track that plays chords, or no pattern.
    pub fn clear_roll_source(&mut self, source: RollSource) {
        let visit = self.navigation.trail().top();
        let Some(name) = visit.address.pattern_name().map(str::to_string) else { return };
        let clip = visit.pattern.behind().clip;
        let choices = self.navigation.roll_choices_mut();
        match source {
            RollSource::ChordsFrom => {
                choices.choose_chords_from(&name, clip, ChordTrack::FirstTrack);
            }
            RollSource::CompareWith => choices.choose_compared(&name, None),
        }
        self.refresh_roll_behind();
    }

    /// The choices of a field over the piano roll of the page on top; none on another page.
    pub(crate) fn roll_source_choices(&self, source: RollSource) -> Vec<RollSourceChoice> {
        let visit = self.navigation.trail().top();
        if visit.address.pattern_name().is_none() {
            return Vec::new();
        }
        visit.pattern.behind().choices(source)
    }
}
