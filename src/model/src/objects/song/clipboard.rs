// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's Cut and Paste as operations: what the clipboard holds, Cut taking a scene, a track or a clip out, and Paste
//! putting one back, or a copy of a scene or a track after asking what its clips play.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::labels::MSG_COPY_PATTERNS_CHOICES;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{errors, messages, named, names};

use crate::addresses::listed_item::ListedItem;
use crate::addresses::scope::EditScope;
use crate::commands::operation::{Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome, Status};
use crate::commands::prompt::{Answer, ChoiceRow, Prompt};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::choices::sound_engine::SoundEngine;
use crate::objects::clip::{self, ClipSlot};
use crate::objects::fluidsynth_tracks::fluidsynth_full;
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::instrument::SOUND_ENGINE;
use crate::objects::naming::copy_name;
use crate::objects::scene::{self, Scene};
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::objects::track::{self, Track};
use crate::objects::track_type::TRACK_TYPE;

/// Cut: the scene, track or clip taken out at once, refused for a scene or a track as its deletion is.
pub static CUT: Operation = Operation::new(ActionTitle::CUT, |_, _| Ok(None), apply_cut);

/// Paste: what the clipboard holds put back at a place, a copy of a scene or a track after asking what its clips play.
pub static PASTE: Operation = Operation::new(ActionTitle::PASTE, paste_prompt, apply_paste);

/// What is on Arrange's clipboard: a scene with its clips, a track with its clip in each scene by the scene's place,
/// or a clip.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrangeItem {
    Scene(Scene),
    Track { track: Box<Track>, clips: Vec<(usize, ClipSlot)> },
    Clip(ClipSlot),
}

/// How an item came to the clipboard: cut, taken out of the song, or copied, left in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taking {
    Cut,
    Copy,
}

/// What Arrange's cursor is on that Cut and Paste act on: a scene's header, a track's header, or a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrangePlace {
    Scene(SceneId),
    Track(TrackId),
    Cell { scene: SceneId, track: TrackId },
}

/// What a copied scene's or track's clips play: the same patterns as the original's, or copies of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopiedPatterns {
    Same,
    Own,
}

impl CopiedPatterns {
    /// The choices, in the order the question lists them.
    pub const ALL: [CopiedPatterns; 2] = [CopiedPatterns::Same, CopiedPatterns::Own];

    /// The choice as the question words it.
    pub fn label(self) -> &'static str {
        MSG_COPY_PATTERNS_CHOICES[self as usize]
    }

    /// The choice an answer chose, by its label.
    fn chosen(answer: &Answer) -> Option<CopiedPatterns> {
        CopiedPatterns::ALL.into_iter().find(|copies| *answer == Answer::Word(copies.label()))
    }
}

impl ArrangeItem {
    /// A scene, a track with its clip in each scene, or a cell's clip, as it stands in the song; none where the song
    /// has no such thing.
    pub fn of(song: &Song, place: ArrangePlace) -> Option<ArrangeItem> {
        match place {
            ArrangePlace::Scene(id) => {
                song.scenes().get(song.scene_index(id)?).cloned().map(ArrangeItem::Scene)
            }
            ArrangePlace::Track(id) => {
                let track = song.track(id).cloned()?;
                let clips = (song.scenes().iter().enumerate())
                    .filter_map(|(index, scene)| Some((index, scene.clip_slot(id)?.clone())))
                    .collect();
                Some(ArrangeItem::Track { track: Box::new(track), clips })
            }
            ArrangePlace::Cell { scene, track } => {
                let found = song.scenes().get(song.scene_index(scene)?)?;
                found.clip_slot(track).cloned().map(ArrangeItem::Clip)
            }
        }
    }
}

impl Song {
    /// Why a scene or a track cannot be deleted, as the dialog saying so words it: a scene that is the song's last,
    /// or a scene or a track with clips while the song plays; none where it can be, and for any other item.
    pub fn deletion_refusal(&self, item: &ListedItem, is_playing: bool) -> Option<&'static str> {
        match item {
            ListedItem::Scene(_) if self.scenes().len() <= 1 => Some(errors::ERR_LAST_SCENE_SHOWN),
            ListedItem::Scene(id) => {
                let scene = self.scene_index(*id).and_then(|index| self.scenes().get(index));
                let has_clips = scene.is_some_and(|scene| !scene.clip_slots().is_empty());
                (has_clips && is_playing).then_some(errors::ERR_SCENE_PLAYING_SHOWN)
            }
            ListedItem::Track(id) => (self.track_clip_count(*id) > 0 && is_playing)
                .then_some(errors::ERR_TRACK_PLAYING_SHOWN),
            ListedItem::Named { .. } => None,
        }
    }

    /// How many scenes hold a clip of a track.
    pub fn track_clip_count(&self, id: TrackId) -> usize {
        self.scenes().iter().filter(|scene| scene.clip_slot(id).is_some()).count()
    }

    /// Where the focus goes once a scene at a place has gone: the scene now there, or the last.
    pub fn scene_near(&self, index: usize) -> Option<FocusAfter> {
        let last = self.scenes().len().saturating_sub(1);
        self.scenes().get(index.min(last)).map(|scene| FocusAfter::Scene(scene.id()))
    }

    /// Where the focus goes once a track at a place in Arrange's order has gone: the track now there, or the last; the
    /// song itself where no track is left.
    pub fn track_near(&self, at: usize) -> FocusAfter {
        let shown = self.shown_tracks();
        let near = shown.get(at.min(shown.len().saturating_sub(1)));
        near.map_or(FocusAfter::Song, |track| FocusAfter::Track(track.id()))
    }

    /// The place of a track in Arrange's order.
    fn shown_place(&self, id: TrackId) -> Option<usize> {
        self.shown_tracks().iter().position(|track| track.id() == id)
    }

    /// Whether a clip's patterns are of a track's kind.
    pub fn suits_track(&self, setlist: &Setlist, clip: &ClipSlot, track: TrackId) -> bool {
        let pattern = setlist.pattern(&clip.first_pattern_name());
        pattern.is_none_or(|pattern| pattern.get(&TRACK_TYPE) == self.track_type(track))
    }

    /// A clip as it lands in a cell, by its scene's place: its grab dropped where it would go round in a circle there,
    /// and what is then said.
    fn landed(
        &self,
        mut clip: ClipSlot,
        index: usize,
        track: TrackId,
    ) -> (ClipSlot, Option<String>) {
        let circles =
            |grab: &TrackId| *grab == track || self.grab_circle(index, track, *grab).is_some();
        let dropped = clip.own(&clip::GRAB_TRACK).filter(circles);
        let said = dropped.map(|grab| {
            clip.unset(&clip::GRAB_TRACK);
            let name = self.track_name(grab);
            named(messages::MSG_PASTED_WITHOUT_GRAB, &[(fill::TRACK, name.as_str().into())])
        });
        (clip, said)
    }
}

/// The item a request pastes, how it came to the clipboard, and the place it goes.
fn pasted(request: &Request) -> Option<(&ArrangeItem, Taking, ArrangePlace)> {
    match &request.target {
        Target::Paste { item, taking, after } => Some((item, *taking, *after)),
        _ => None,
    }
}

/// Asked of a scene or a track copied, before it is pasted: what its clips play.
fn paste_prompt(_: &Setlist, request: &Request) -> Result<Option<Prompt>, Refused> {
    let Some((item, Taking::Copy, _)) = pasted(request) else { return Ok(None) };
    let (title, name) = match item {
        ArrangeItem::Scene(scene) => (messages::MSG_COPY_SCENE_TITLE, scene_name(scene)),
        ArrangeItem::Track { track, .. } => (messages::MSG_COPY_TRACK_TITLE, track.name()),
        ArrangeItem::Clip(_) => return Ok(None),
    };
    if !request.answers.is_empty() {
        return Ok(None);
    }
    let title = named(title, &[(fill::NAME, name.into())]);
    let rows = CopiedPatterns::ALL.map(|copies| ChoiceRow {
        cells: vec![copies.label().to_string()],
        answer: Answer::Word(copies.label()),
    });
    Ok(Some(Prompt::choose(&title, rows.to_vec())))
}

/// A scene's own name, or the word for a scene without one.
fn scene_name(scene: &Scene) -> String {
    scene.own(&scene::NAME).unwrap_or(names::MSG_SCENE_WITHOUT_A_NAME.to_string())
}

/// The scene, track or clip at the place taken out, the focus on the header now where a scene or a track was; refused,
/// nothing changed, under the title of a deletion refused, where its deletion would be.
fn apply_cut(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::Arranged { place, is_playing } = request.target else {
        return Ok(Outcome::default());
    };
    let Some(song) = scope.song() else { return Ok(Outcome::default()) };
    let item = match place {
        ArrangePlace::Scene(id) => ListedItem::Scene(id),
        ArrangePlace::Track(id) => ListedItem::Track(id),
        ArrangePlace::Cell { scene, track } => {
            if let Some(index) = song.scene_index(scene) {
                song.take_clip(index, track);
            }
            return Ok(Outcome::default());
        }
    };
    if let Some(refusal) = song.deletion_refusal(&item, is_playing) {
        return Err(Refused::shown(errors::ERR_CANT_DELETE_TITLE, vec![refusal.to_string()]));
    }
    let focus_after = match item {
        ListedItem::Scene(id) => {
            let index = song.scene_index(id).unwrap_or_default();
            song.remove_scene(index);
            song.scene_near(index)
        }
        ListedItem::Track(id) => {
            let at = song.shown_place(id).unwrap_or_default();
            song.remove_track(id);
            Some(song.track_near(at))
        }
        ListedItem::Named { .. } => None,
    };
    Ok(Outcome { focus_after, ..Outcome::default() })
}

/// What the clipboard holds put at the place: a scene after the scene, a track after the track, of its kind, a clip
/// into the cell; a scene or a track copied under a name of its own, its clips playing what the answer chose. Refused,
/// nothing changed, where the set would name something it does not hold, or among things of the other kind.
fn apply_paste(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some((item, _, after)) = pasted(request) else {
        return Ok(Outcome::default());
    };
    let copies = request.answers.first().and_then(CopiedPatterns::chosen);
    let mut changed = scope.setlist.clone();
    let Some(mut song) = changed.song(scope.song).cloned() else {
        return Ok(Outcome::default());
    };
    let mut paste = Paste { setlist: &mut changed, song: &mut song };
    let outcome = match (item, after) {
        (ArrangeItem::Scene(scene), ArrangePlace::Scene(after)) => {
            paste.scene(scene, after, copies)
        }
        (ArrangeItem::Track { track, clips }, ArrangePlace::Track(after)) => {
            paste.track((track, clips), after, copies)
        }
        (ArrangeItem::Clip(clip), ArrangePlace::Cell { scene, track }) => {
            paste.clip(clip, scene, track)
        }
        _ => return Ok(Outcome::default()),
    }?;
    if let Some(held) = changed.song_mut(scope.song) {
        *held = song;
    }
    changed.check_references().map_err(Refused::said)?;
    *scope.setlist = changed;
    Ok(outcome)
}

/// A paste into a copy of the set and of the song pasted into, which the set takes back once it is made.
struct Paste<'a> {
    setlist: &'a mut Setlist,
    song: &'a mut Song,
}

impl Paste<'_> {
    /// A scene put just after another, a copy under a name of its own; the focus on it.
    fn scene(
        &mut self,
        scene: &Scene,
        after: SceneId,
        copies: Option<CopiedPatterns>,
    ) -> Result<Outcome, Refused> {
        let song = &mut *self.song;
        let mut pasted = scene.clone();
        if copies.is_some() {
            let taken: Vec<String> =
                song.scenes().iter().filter_map(|each| each.own(&scene::NAME)).collect();
            pasted.put(&scene::NAME, Some(copy_name(&scene_name(scene), &taken)));
        }
        let at = song.scene_index(after).map_or(0, |index| index + 1).min(song.scenes().len());
        song.insert_scene(at, pasted);
        if copies == Some(CopiedPatterns::Own) {
            let cells: Vec<(usize, TrackId)> =
                scene.clip_slots().iter().map(|(track, _)| (at, *track)).collect();
            self.give_own_patterns(&cells)?;
        }
        Ok(Outcome { focus_after: self.song.scene_near(at), ..Outcome::default() })
    }

    /// A track put, with its clips, just after another of its kind in the file's order, a copy under a name of its
    /// own and switched off where FluidSynth has no channel left for it, as the status then says; the focus on it.
    /// Refused after a track of the other kind.
    fn track(
        &mut self,
        (track, clips): (&Track, &[(usize, ClipSlot)]),
        after: TrackId,
        copies: Option<CopiedPatterns>,
    ) -> Result<Outcome, Refused> {
        let song = &mut *self.song;
        if track.is_drum() != song.track_type(after).is_drum() {
            return Err(Refused::said(messages::MSG_PASTE_TRACK_AMONG_ITS_KIND.to_string()));
        }
        let mut pasted = track.clone();
        if copies.is_some() {
            pasted.put(&track::NAME, Some(copy_name(&track.name(), &song.track_names())));
        }
        let place = song.place_after_track(after).unwrap_or_default();
        let id = song.insert_track(place, pasted);
        for (index, clip) in clips {
            song.put_clip(*index, id, clip.clone());
        }
        let mut outcome = Outcome::at(FocusAfter::Track(id));
        if copies.is_none() {
            return Ok(outcome);
        }
        if song.exceeds_fluidsynth(id) {
            // Off is an engine every instrument may take.
            let _ = song.change_instrument(id, |instrument| {
                instrument.set(&SOUND_ENGINE, Some(SoundEngine::Off))
            });
            let refusal = fluidsynth_full(errors::ERR_NO_FLUIDSYNTH_CHANNEL);
            outcome.status = Some(Status::Refusal(refusal));
        }
        if copies == Some(CopiedPatterns::Own) {
            let cells: Vec<(usize, TrackId)> = (song.scenes().iter().enumerate())
                .filter(|(_, scene)| scene.clip_slot(id).is_some())
                .map(|(index, _)| (index, id))
                .collect();
            self.give_own_patterns(&cells)?;
        }
        Ok(outcome)
    }

    /// A copy of a clip put in a cell in place of the one there, its grab dropped where it would go round in a circle
    /// there, as the status then says; refused onto a track of the other kind.
    fn clip(
        &mut self,
        clip: &ClipSlot,
        scene: SceneId,
        track: TrackId,
    ) -> Result<Outcome, Refused> {
        if !self.song.suits_track(self.setlist, clip, track) {
            return Err(Refused::said(messages::MSG_PASTE_CLIP_AMONG_ITS_KIND.to_string()));
        }
        let Some(index) = self.song.scene_index(scene) else { return Ok(Outcome::default()) };
        let (clip, said) = self.song.landed(clip.clone(), index, track);
        self.song.replace_or_add_clip(index, track, clip);
        Ok(Outcome { status: said.map(Status::Told), ..Outcome::default() })
    }

    /// Gives the clips of cells, by their scene's place and their track, copies of their own of every pattern they
    /// play, each pattern copied once.
    fn give_own_patterns(&mut self, cells: &[(usize, TrackId)]) -> Result<(), Refused> {
        let mut copies: Vec<(String, String)> = Vec::new();
        for (index, track) in cells {
            let Some(clip) = self.clip_at(*index, *track) else { continue };
            for name in clip.get(&clip::PATTERNS) {
                if !copies.iter().any(|(old, _)| *old == name) {
                    let new =
                        self.setlist.copy_listed(SetSectionWords::PATTERNS, &name).map_err(said)?;
                    copies.push((name, new));
                }
            }
        }
        for (index, track) in cells {
            let Some(mut clip) = self.clip_at(*index, *track) else { continue };
            let renamed = |name: &str| {
                let copy = copies.iter().find(|(old, _)| old == name);
                copy.map_or(name.to_string(), |(_, new)| new.clone())
            };
            clip.play_renamed_patterns(&renamed).map_err(said)?;
            self.song.replace_or_add_clip(*index, *track, clip);
        }
        Ok(())
    }

    /// The clip of a cell, by its scene's place and its track.
    fn clip_at(&self, index: usize, track: TrackId) -> Option<ClipSlot> {
        self.song.scenes().get(index)?.clip_slot(track).cloned()
    }
}

/// A refusal said in a line, from the set's.
fn said(error: ValueError) -> Refused {
    Refused::said(error.into_message())
}
