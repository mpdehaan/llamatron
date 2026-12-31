// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's Cut and Paste as operations: what the clipboard contains, Cut taking a scene, a track or a clip out, and
//! Paste putting one back, or a copy of a scene or a track after asking what its clips play; and a clip moved from its
//! cell to another by a drag.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::labels::MSG_COPY_PATTERNS_CHOICES;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, messages, named};

use crate::addresses::listed_item::{check_deletable, delete_item, ListedItem};
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome, Status};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::clip::{self, ClipSlot};
use crate::objects::fluidsynth_tracks::fluidsynth_limit;
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::naming::copy_name;
use crate::objects::scene::{self, Scene};
use crate::objects::setlist::Setlist;
use crate::objects::song::track_uses::TrackUses;
use crate::objects::song::Song;
use crate::objects::track::{self, Track};
use crate::objects::track_type::TrackType;

/// Cut: the scene, track or clip taken out at once, refused for a scene or a track as its deletion is.
pub static CUT: Operation = Operation::immediate(ActionTitle::CUT, Change::Edit(apply_cut));

/// Paste: what the clipboard holds put back at a place, a copy of a scene or a track after asking what its clips play.
pub static PASTE: Operation =
    Operation::asks_once(ActionTitle::PASTE, copied_patterns_choice, Change::Edit(apply_paste));

/// A clip dragged onto an empty cell of a track of its kind moves there, its old cell left empty; refused onto a track
/// of another kind; nothing where the cell has a clip.
pub static MOVE_CLIP: Operation = Operation::on_cell(move_clip);

/// What is on Arrange's clipboard: a scene with its clips and the name it was shown by, a track with its clip in each
/// scene by the scene's place, or a clip.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrangeItem {
    Scene { scene: Scene, name: String },
    Track { track: Box<Track>, clips: Vec<(usize, ClipSlot)>, uses: TrackUses },
    Clip(ClipSlot),
}

/// How an item came to the clipboard: cut, taken out of the song, or copied, left in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taking {
    Cut,
    Copy,
}

/// What Arrange's cursor is on that Cut, Paste and Delete act on: a scene's header, a track's header, or a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrangePlace {
    Scene(SceneId),
    Track(TrackId),
    Cell { scene: SceneId, track: TrackId },
}

/// The refusal of a pattern put on a track of another kind, or on the `+` of tracks of other kinds, naming the
/// pattern's kind and the tracks' name in a sentence, such as "melodic patterns cannot be applied to drum kit tracks".
pub(crate) fn pattern_kind_refused(pattern: TrackType, tracks: &str) -> Refused {
    kinds_refused(messages::MSG_PATTERN_KIND_REFUSED, pattern, tracks)
}

fn kinds_refused(message: &str, pattern: TrackType, tracks: &str) -> Refused {
    let fills = [(fill::PATTERN, pattern.name_in_text().into()), (fill::TRACK, tracks.into())];
    Refused::said(named(message, &fills))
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

impl ArrangePlace {
    /// The scene or the track whose header the place is, or the clip of the cell.
    pub fn listed_item(self) -> ListedItem {
        match self {
            ArrangePlace::Scene(id) => ListedItem::Scene(id),
            ArrangePlace::Track(id) => ListedItem::Track(id),
            ArrangePlace::Cell { scene, track } => ListedItem::Clip { scene, track },
        }
    }
}

impl ArrangeItem {
    /// A scene, a track with its clip in each scene, or a cell's clip, as it stands in the song; none where the song
    /// has no such thing.
    pub fn of(song: &Song, place: ArrangePlace) -> Option<ArrangeItem> {
        match place {
            ArrangePlace::Scene(id) => {
                let index = song.scene_index(id)?;
                let scene = song.scene(index)?.clone();
                Some(ArrangeItem::Scene { scene, name: song.scene_own_name(index) })
            }
            ArrangePlace::Track(id) => {
                let track = song.track(id).cloned()?;
                let clips = (song.scenes().iter().enumerate())
                    .filter_map(|(index, scene)| Some((index, scene.clip_slot(id)?.clone())))
                    .collect();
                let uses = TrackUses::of(song, id);
                Some(ArrangeItem::Track { track: Box::new(track), clips, uses })
            }
            ArrangePlace::Cell { scene, track } => {
                let found = song.scene(song.scene_index(scene)?)?;
                found.clip_slot(track).cloned().map(ArrangeItem::Clip)
            }
        }
    }
}

impl Song {
    /// Why a scene or a track cannot be deleted, as the dialog saying so words it: a scene that is the song's last,
    /// or a track with clips while the song plays; none where it can be, and for any other item.
    pub fn deletion_refusal(&self, item: &ListedItem, is_playing: bool) -> Option<&'static str> {
        match item {
            ListedItem::Scene(_) => {
                (self.scenes().len() <= 1).then_some(errors::ERR_LAST_SCENE_SHOWN)
            }
            ListedItem::Track(id) => (self.track_clip_count(*id) > 0 && is_playing)
                .then_some(errors::ERR_TRACK_PLAYING_SHOWN),
            ListedItem::Named { .. } | ListedItem::Clip { .. } => None,
        }
    }

    /// Takes the clip of a cell out of it, where it has one.
    pub(crate) fn empty_cell(&mut self, scene: SceneId, track: TrackId) {
        if let Some(index) = self.scene_index(scene) {
            self.take_clip(index, track);
        }
    }

    /// Name a scene, by its index, as a copy of a name, unlike the name any other scene is shown by.
    fn name_scene_as_copy(&mut self, index: usize, name: &str) {
        let others = (0..self.scenes().len()).filter(|other| *other != index);
        let taken: Vec<String> = others.map(|other| self.scene_own_name(other)).collect();
        if let Some(scene) = self.scene_mut(index) {
            scene.put(&scene::NAME, Some(copy_name(name, &taken)));
        }
    }

    /// How many scenes hold a clip of a track.
    pub fn track_clip_count(&self, id: TrackId) -> usize {
        self.scenes().iter().filter(|scene| scene.clip_slot(id).is_some()).count()
    }

    /// Where the focus goes once a scene at a place has gone: the scene now there, or the last.
    pub fn scene_near(&self, index: usize) -> Option<FocusAfter> {
        let last = self.scenes().len().saturating_sub(1);
        self.scene(index.min(last)).map(|scene| FocusAfter::Scene(scene.id()))
    }

    /// Where the focus goes once a track at a place in Arrange's order has gone: the track now there, or the last; the
    /// song itself where no track is left.
    pub fn track_near(&self, at: usize) -> FocusAfter {
        let shown = self.shown_tracks();
        let near = shown.get(at.min(shown.len().saturating_sub(1)));
        near.map_or(FocusAfter::Song, |track| FocusAfter::Track(track.id()))
    }

    /// The place of a track in Arrange's order.
    pub(crate) fn shown_place(&self, id: TrackId) -> Option<usize> {
        self.shown_tracks().iter().position(|track| track.id() == id)
    }

    /// Checks that a clip's patterns are of a track's kind; refused onto a track of the other kind.
    pub(crate) fn check_clip_kind(
        &self,
        setlist: &Setlist,
        clip: &ClipSlot,
        track: TrackId,
    ) -> Result<(), Refused> {
        match self.clip_kind_mismatch(setlist, clip, track) {
            Some((kind, track_kind)) => Err(pattern_kind_refused(kind, &track_kind.name_in_text())),
            None => Ok(()),
        }
    }

    /// The kind of a clip's patterns and the kind of a track, where the two differ.
    fn clip_kind_mismatch(
        &self,
        setlist: &Setlist,
        clip: &ClipSlot,
        track: TrackId,
    ) -> Option<(TrackType, TrackType)> {
        let kind = setlist.pattern_type(&clip.first_pattern_name())?;
        let track_kind = self.track_type(track);
        (kind != track_kind).then_some((kind, track_kind))
    }

    /// Refuses a scene with a clip of another kind than the song's track that would play it. A clip of a track that the
    /// song does not have is refused where the set's references are checked.
    fn check_scene_kinds(&self, setlist: &Setlist, scene: &Scene) -> Result<(), Refused> {
        let mut clips = scene.clip_slots().iter().filter(|(track, _)| self.track(*track).is_some());
        match clips.find_map(|(track, clip)| self.clip_kind_mismatch(setlist, clip, *track)) {
            Some((kind, track_kind)) => {
                let tracks = track_kind.name_in_text();
                Err(kinds_refused(messages::MSG_SCENE_KIND_REFUSED, kind, &tracks))
            }
            None => Ok(()),
        }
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

/// Asked of a scene or a track copied, before it is pasted: what its clips play. Refused for a scene with a clip on a
/// track of another kind here, and, under its title, for a track FluidSynth has no channel for.
fn copied_patterns_choice(
    scope: ReadScope<'_>,
    target: &Target,
) -> Result<Option<Dialog>, Refused> {
    let Target::Paste { item, taking: Taking::Copy, .. } = target else { return Ok(None) };
    let (title, name) = match item {
        ArrangeItem::Scene { scene: copied, name } => {
            scope.song().check_scene_kinds(scope.setlist(), copied)?;
            (messages::MSG_COPY_SCENE_TITLE, name.clone())
        }
        ArrangeItem::Track { track, .. } => {
            check_track_added(scope.song(), track)?;
            (messages::MSG_COPY_TRACK_TITLE, track.name())
        }
        ArrangeItem::Clip(_) => return Ok(None),
    };
    let title = named(title, &[(fill::NAME, name.into())]);
    Ok(Some(Dialog::of_words(&title, CopiedPatterns::ALL.map(CopiedPatterns::label))))
}

/// A track pasted refused, under its title, where FluidSynth has no channel for it.
fn check_track_added(song: &Song, track: &Track) -> Result<(), Refused> {
    match song.can_add_track(track) {
        true => Ok(()),
        false => Err(fluidsynth_limit()),
    }
}

/// The scene, track or clip at the place taken out, as Delete takes it out.
fn apply_cut(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::Arranged { place, is_playing } = request.target else {
        return Ok(Outcome::default());
    };
    take_out(scope, place, is_playing)
}

/// The scene, track or clip at a place on Arrange taken out, and where the focus goes after: on the header now where a
/// scene or a track was; refused, nothing changed, under the title of a deletion refused, where a scene or a track
/// cannot go now.
pub(crate) fn take_out(
    scope: &mut EditScope<'_>,
    place: ArrangePlace,
    is_playing: bool,
) -> Result<Outcome, Refused> {
    let Some(song) = scope.song() else { return Ok(Outcome::default()) };
    let item = place.listed_item();
    check_deletable(song, &item, is_playing)?;
    delete_item(scope, &item)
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
    edit_song(scope, |paste| match (item, after) {
        (ArrangeItem::Scene { scene, name }, ArrangePlace::Scene(after)) => {
            paste.scene((scene, name), after, copies)
        }
        (ArrangeItem::Track { track, clips, uses }, ArrangePlace::Track(after)) => {
            paste.track((track, clips, uses), after, copies)
        }
        (ArrangeItem::Clip(clip), ArrangePlace::Cell { scene, track }) => {
            paste.clip(clip, scene, track)
        }
        _ => Ok(Outcome::default()),
    })
}

/// The clip of a cell put in the cell it was dragged onto.
fn move_clip(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::MovingClip { from, onto } = request.target else { return Ok(Outcome::default()) };
    edit_song(scope, |paste| paste.moved_clip(from, onto))
}

/// A paste made on a copy of the current song, which the set takes once it is made; refused, nothing changed, where the
/// paste is, or where the set would name something it does not contain.
fn edit_song(
    scope: &mut EditScope<'_>,
    edit: impl FnOnce(&mut Paste<'_>) -> Result<Outcome, Refused>,
) -> Result<Outcome, Refused> {
    let Some(mut song) = scope.setlist.song(&scope.song).cloned() else {
        return Ok(Outcome::default());
    };
    let outcome = edit(&mut Paste { setlist: scope.setlist, song: &mut song })?;
    if let Some(current) = scope.setlist.song_mut(&scope.song) {
        *current = song;
    }
    scope.setlist.check_references()?;
    Ok(outcome)
}

/// A paste into the set and a copy of the song pasted into, which the set takes back once it is made.
struct Paste<'a> {
    setlist: &'a mut Setlist,
    song: &'a mut Song,
}

impl Paste<'_> {
    /// A scene put just after another, a copy named after the name the scene was shown by; the focus on it. Refused
    /// where one of its clips is of another kind than the track here that would play it.
    fn scene(
        &mut self,
        (scene, name): (&Scene, &str),
        after: SceneId,
        copies: Option<CopiedPatterns>,
    ) -> Result<Outcome, Refused> {
        self.song.check_scene_kinds(self.setlist, scene)?;
        let song = &mut *self.song;
        let at = song.scene_index(after).map_or(0, |index| index + 1).min(song.scenes().len());
        song.insert_scene(at, scene.clone());
        if copies.is_some() {
            song.name_scene_as_copy(at, name);
        }
        if copies == Some(CopiedPatterns::Own) {
            let cells: Vec<(usize, TrackId)> =
                scene.clip_slots().iter().map(|(track, _)| (at, *track)).collect();
            self.give_own_patterns(&cells)?;
        }
        Ok(Outcome { focus_after: self.song.scene_near(at), ..Outcome::default() })
    }

    /// A track put, with its clips, just after another of its kind in the file's order, a copy under a name of its
    /// own; the focus on it. Refused after a track of the other kind, and, under its title, where FluidSynth has no
    /// channel left for it.
    fn track(
        &mut self,
        (track, clips, uses): (&Track, &[(usize, ClipSlot)], &TrackUses),
        after: TrackId,
        copies: Option<CopiedPatterns>,
    ) -> Result<Outcome, Refused> {
        let song = &mut *self.song;
        if track.is_drum() != song.is_drum_track(after) {
            return Err(Refused::said(messages::MSG_PASTE_TRACK_AMONG_ITS_KIND.to_string()));
        }
        let is_cut = copies.is_none();
        if is_cut {
            song.give_back_instrument(track, uses);
        }
        check_track_added(song, track)?;
        let mut pasted = track.clone();
        if copies.is_some() {
            pasted.put(&track::NAME, Some(copy_name(&track.name(), &song.track_names())));
        }
        let place = song.place_after_track(after).unwrap_or_default();
        let id = song.insert_track(place, &pasted);
        for (index, clip) in clips {
            song.put_clip(*index, id, clip.clone());
        }
        if is_cut {
            song.give_back_uses(uses, id);
        }
        let outcome = Outcome::at(FocusAfter::Track(id));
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
        self.song.check_clip_kind(self.setlist, clip, track)?;
        let Some(index) = self.song.scene_index(scene) else { return Ok(Outcome::default()) };
        let (clip, said) = self.song.landed(clip.clone(), index, track);
        self.song.replace_or_add_clip(index, track, clip);
        Ok(Outcome { status: said.map(Status::Told), ..Outcome::default() })
    }

    /// The clip of a cell taken out of it and put in another; refused onto a track of another kind, and nothing where
    /// the other cell has a clip.
    fn moved_clip(&mut self, from: ArrangePlace, onto: ArrangePlace) -> Result<Outcome, Refused> {
        let (
            Some(ArrangeItem::Clip(clip)),
            ArrangePlace::Cell { scene: from_scene, track: from_track },
            ArrangePlace::Cell { scene, track },
        ) = (ArrangeItem::of(self.song, from), from, onto)
        else {
            return Ok(Outcome::default());
        };
        self.song.check_clip_kind(self.setlist, &clip, track)?;
        if ArrangeItem::of(self.song, onto).is_some() {
            return Ok(Outcome::default());
        }
        self.song.empty_cell(from_scene, from_track);
        self.clip(&clip, scene, track)
    }

    /// Gives the clips of cells, by their scene's place and their track, copies of their own of every pattern they
    /// play, each pattern copied once.
    fn give_own_patterns(&mut self, cells: &[(usize, TrackId)]) -> Result<(), Refused> {
        let mut copies: Vec<(String, String)> = Vec::new();
        for (index, track) in cells {
            let Some(clip) = self.clip_at(*index, *track) else { continue };
            for name in clip.pattern_names() {
                if !copies.iter().any(|(old, _)| *old == name) {
                    let new = self.setlist.copy_listed(SetSectionWords::PATTERNS, &name)?;
                    copies.push((name, new));
                }
            }
        }
        for (index, track) in cells {
            let Some(mut clip) = self.clip_at(*index, *track) else { continue };
            let renamed =
                |name: &str| lookup(&copies, name).map_or(name.to_string(), String::clone);
            clip.play_renamed_patterns(&renamed)?;
            self.song.replace_or_add_clip(*index, *track, clip);
        }
        Ok(())
    }

    /// The clip of a cell, by its scene's place and its track.
    fn clip_at(&self, index: usize, track: TrackId) -> Option<ClipSlot> {
        self.song.scene(index)?.clip_slot(track).cloned()
    }
}
