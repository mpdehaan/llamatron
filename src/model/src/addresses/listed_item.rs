// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one Rename, Copy, Delete and Move of an item a list shows, which is an item of one of the set's sections by its
//! name, or a track or a scene of the song by its id, each an operation: the box asking the new name, the question
//! before a deletion or why it is refused, and where the focus goes after.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::{ListActionKind, ListActionRequest};
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{errors, legends, messages, named};

use crate::addresses::addressed::SettingRows as _;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::SceneRef;
use crate::commands::dialog::{Answer, Check, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome, Renamed, Status};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::generators::registry::section_label;
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::naming::check_name;
use crate::objects::setlist::uses::{clips_playing, counted, uses_of};
use crate::objects::setlist::{Setlist, UsedItemDeletion};
use crate::objects::song::clipboard::{take_out, ArrangePlace};
use crate::objects::song::Song;
use crate::objects::{clip, scene};

/// An item a list shows, by what reaches it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListedItem {
    Named { section: &'static str, name: String },
    Track(TrackId),
    Scene(SceneId),
}

impl ListedItem {
    /// A song of the set, by its name.
    pub fn song(name: &str) -> ListedItem {
        ListedItem::Named { section: SetSectionWords::SONGS, name: name.to_string() }
    }

    /// The item's own name, as its rename's box first shows it; none where the song has no such track or scene.
    pub fn own_name(&self, scope: ReadScope<'_>) -> Option<String> {
        let song = scope.song();
        match self {
            ListedItem::Named { name, .. } => Some(name.clone()),
            ListedItem::Track(id) => song.track(*id).map(|_| song.track_own_name(*id)),
            ListedItem::Scene(id) => song.scene_index(*id).map(|at| song.scene_own_name(at)),
        }
    }

    /// Whether a name is the item's own already, so that renaming it to the name changes nothing.
    pub fn has_own_name(&self, scope: ReadScope<'_>, name: &str) -> bool {
        self.own_name(scope).as_deref() == Some(name)
    }

    /// The name a person sees the item by: a track's or a scene's display name.
    pub fn shown_name(&self, scope: ReadScope<'_>) -> Option<String> {
        let song = scope.song();
        match self {
            ListedItem::Named { name, .. } => Some(name.clone()),
            ListedItem::Track(id) => song.track(*id).map(|_| song.track_name(*id)),
            ListedItem::Scene(id) => song.scene_index(*id).map(|at| song.scene_name(at)),
        }
    }

    /// The list's edits offered on the item as the set holds it: a named item's as its section offers them; none on a
    /// track or a scene, which Arrange's headers rename and delete.
    pub fn actions(&self, scope: ReadScope<'_>) -> Vec<ListActionKind> {
        match self {
            ListedItem::Named { section, name } => scope.setlist().actions_on(section, name),
            _ => Vec::new(),
        }
    }

    /// Renames the item, refused, nothing changed, where the name is: a named item's where it is empty, too long or
    /// another's of its section; a track's or a scene's where its Name setting refuses it. A track's patterns grouped
    /// under its name follow it, and so does the scope's song, renamed.
    pub fn rename(&self, scope: &mut EditScope<'_>, new: &str) -> Result<(), Refused> {
        match self {
            ListedItem::Named { section, name } => {
                let mut taken = scope.setlist.names_taken(section);
                taken.retain(|each| each != name);
                check_name(new, &taken)?;
                let request = ListActionRequest::Rename { name, new };
                scope.setlist.perform(section, request)?;
                if self.is_song(&scope.song) {
                    scope.song = new.to_string();
                }
                Ok(())
            }
            ListedItem::Track(id) => Ok(scope.setlist.rename_track(&scope.song, *id, new)?),
            ListedItem::Scene(id) => {
                let Some(index) = scope.read_scope().and_then(|read| read.song().scene_index(*id))
                else {
                    return Ok(());
                };
                SceneRef { index }.write(scope, scene::NAME.id(), Some(Data::text(new)))
            }
        }
    }

    /// Whether the item is the song of a name.
    fn is_song(&self, song: &str) -> bool {
        matches!(self, ListedItem::Named { section: SetSectionWords::SONGS, name } if name == song)
    }

    /// Deletes the item: a named item out of its section and of everything that uses it, where the set takes it out,
    /// the scope's song, deleted, giving way to the one before it; a track or a scene with its clips.
    pub fn delete(&self, scope: &mut EditScope<'_>) -> Result<(), Refused> {
        match self {
            ListedItem::Named { section, name } => {
                let songs = scope.setlist.names_of(SetSectionWords::SONGS);
                let current = songs.iter().position(|each| *each == scope.song);
                let request = ListActionRequest::Delete { name };
                scope.setlist.perform(section, request)?;
                if let Some(at) = current.filter(|_| self.is_song(&scope.song)) {
                    let songs = scope.setlist.names_of(SetSectionWords::SONGS);
                    let before = at.saturating_sub(1).min(songs.len().saturating_sub(1));
                    if let Some(chosen) = songs.get(before) {
                        scope.song = chosen.clone();
                    }
                }
                Ok(())
            }
            ListedItem::Track(id) => {
                if let Some(song) = scope.song() {
                    song.remove_track(*id);
                }
                Ok(())
            }
            ListedItem::Scene(id) => {
                let song = scope.song();
                if let Some((index, song)) =
                    song.and_then(|song| Some((song.scene_index(*id)?, song)))
                {
                    song.remove_scene(index);
                }
                Ok(())
            }
        }
    }

    /// The header of Arrange a track or a scene stands at, where the cursor goes after an edit of it; none for an item
    /// of a section.
    fn header(&self) -> Option<FocusAfter> {
        match self {
            ListedItem::Track(id) => Some(FocusAfter::Track(*id)),
            ListedItem::Scene(id) => Some(FocusAfter::Scene(*id)),
            ListedItem::Named { .. } => None,
        }
    }

    /// Whether the item, moved onto another, lands after it: it stands before it in the song now, so that it takes its
    /// place with the ones between closing up behind it; else it lands before it.
    pub fn lands_after(&self, song: &Song, onto: &ListedItem) -> bool {
        let place = |item: &ListedItem| match item {
            ListedItem::Scene(id) => song.scene_index(*id),
            ListedItem::Track(id) => song.track_ids().iter().position(|each| each == id),
            ListedItem::Named { .. } => None,
        };
        place(self) < place(onto)
    }

    /// Whether the item moves onto another, as one dragged onto another's header takes its place: a scene onto another
    /// scene, a track onto another track.
    fn moves_onto(&self, onto: &ListedItem) -> bool {
        let is_same_kind = matches!(
            (self, onto),
            (ListedItem::Scene(_), ListedItem::Scene(_))
                | (ListedItem::Track(_), ListedItem::Track(_))
        );
        is_same_kind && self != onto
    }

    /// Moves a scene or a track to the place of another of its kind; refused, nothing moved, for a track among tracks
    /// of the other kind.
    fn move_onto(&self, scope: &mut EditScope<'_>, onto: &ListedItem) -> Result<(), Refused> {
        let Some(song) = scope.song() else { return Ok(()) };
        match (self, onto) {
            (ListedItem::Scene(from), ListedItem::Scene(to)) => {
                if let (Some(from), Some(to)) = (song.scene_index(*from), song.scene_index(*to)) {
                    song.move_scene_to(from, to);
                }
                Ok(())
            }
            (ListedItem::Track(from), ListedItem::Track(to)) => {
                Ok(song.move_track_onto(*from, *to)?)
            }
            _ => Ok(()),
        }
    }
}

/// Rename: the new name asked in a box, the item's own first; the cursor then on the item.
pub static RENAME: Operation =
    Operation::asks_once(ActionTitle::RENAME, rename_box, Change::Edit(apply_rename));

/// Delete, of an item a list shows or of what Arrange's cursor is on: asked first, saying what else goes, or refused,
/// saying why; the cursor then on the header now at a track's or a scene's place.
pub static DELETE: Operation =
    Operation::asks_once(ActionTitle::DELETE, delete_question, Change::Edit(apply_delete));

/// Copy (Ctrl+C on a list): the item of a section copied under a name made from its own, the status saying the copy's name
/// and the cursor on its row.
pub static COPY: Operation = Operation::immediate(ActionTitle::COPY, Change::Edit(apply_copy));

/// A scene or a track dragged onto another of its kind takes its place, the cursor then on its header; nothing for an
/// item dragged onto itself or one of the other kind.
pub static MOVE: Operation = Operation::on_cell(apply_move);

/// The most uses a question or a refusal about a deletion lists before saying how many more there are.
const MAX_LISTED_USES: usize = 5;

/// The item a request acts on, and whether the song is playing.
fn listed(request: &Request) -> Option<(&ListedItem, bool)> {
    match &request.target {
        Target::Listed { item, is_playing } => Some((item, *is_playing)),
        _ => None,
    }
}

/// The title of the box that renames an item, naming it by the name given, such as "Rename scale (minor)".
pub fn rename_title(item: &ListedItem, name: &str) -> String {
    let title = match item {
        ListedItem::Named { section, .. } => section_words(section).0,
        ListedItem::Track(_) => messages::MSG_RENAME_TRACK_PROMPT.to_string(),
        ListedItem::Scene(_) => messages::MSG_RENAME_SCENE_PROMPT.to_string(),
    };
    named(&title, &[(fill::NAME, name.into())])
}

/// The title renaming an item of a section and the words for one, each to be filled with its name: a scale's, a
/// pattern's, a groove's, a song's, or a generator's by its kind's label.
fn section_words(section: &str) -> (String, String) {
    match section {
        SetSectionWords::SCALES => {
            (messages::MSG_RENAME_SCALE_PROMPT.to_string(), legends::MSG_SCALE_WHAT.to_string())
        }
        SetSectionWords::PATTERNS => {
            (messages::MSG_RENAME_PATTERN_PROMPT.to_string(), legends::MSG_PATTERN_WHAT.to_string())
        }
        SetSectionWords::GROOVES => {
            (messages::MSG_RENAME_GROOVE_PROMPT.to_string(), legends::MSG_GROOVE_WHAT.to_string())
        }
        SetSectionWords::SONGS => {
            (messages::MSG_RENAME_SONG_PROMPT.to_string(), legends::MSG_SONG_WHAT.to_string())
        }
        _ => {
            let label = [(fill::LABEL, section_label(section).into())];
            (
                named(messages::MSG_RENAME_GENERATOR_PROMPT, &label),
                named(legends::MSG_GENERATOR_WHAT, &label),
            )
        }
    }
}

/// The new name asked, the item's own in the box first, the title naming it as a person sees it; nothing for an item
/// the set does not hold.
fn rename_box(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Listed { item, .. } = target else { return Ok(None) };
    let (Some(shown), Some(own)) = (item.shown_name(scope), item.own_name(scope)) else {
        return Ok(None);
    };
    let title = rename_title(item, &shown);
    Ok(Some(Dialog::text_input(title, own, Check::Name)))
}

/// The item renamed by the name typed, the cursor on it: a track's or a scene's header, or a list's row, every page
/// open on it following; nothing for the name it has.
fn apply_rename(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some((item, _)), Some(Answer::Text(typed))) = (listed(request), request.answers.first())
    else {
        return Ok(Outcome::default());
    };
    let new = typed.trim();
    if scope.read_scope().is_some_and(|read| item.has_own_name(read, new)) {
        return Ok(Outcome::default());
    }
    item.rename(scope, new)?;
    Ok(match (item, item.header()) {
        (ListedItem::Named { section, name }, _) => Outcome {
            renamed: Some(Renamed { section, old: name.clone(), new: new.to_string() }),
            ..Outcome::at(FocusAfter::SidebarRow(new.to_string()))
        },
        (_, header) => header.map_or_else(Outcome::default, Outcome::at),
    })
}

/// The item of a section copied under a name made from its own, the cursor on the copy's row; refused where the set
/// refuses the copy.
fn apply_copy(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some((ListedItem::Named { section, name }, _)) = listed(request) else {
        return Ok(Outcome::default());
    };
    let new = scope.setlist.copy_listed(section, name)?;
    let said = named(messages::MSG_COPIED_TO, &[(fill::NAME, new.as_str().into())]);
    Ok(Outcome { status: Some(Status::Told(said)), ..Outcome::at(FocusAfter::SidebarRow(new)) })
}

/// The dragged scene or track moved to the place of the one it was dropped on, the cursor on its header.
fn apply_move(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::Moving { item, onto } = &request.target else { return Ok(Outcome::default()) };
    if !item.moves_onto(onto) {
        return Ok(Outcome::default());
    }
    item.move_onto(scope, onto)?;
    Ok(item.header().map_or_else(Outcome::default, Outcome::at))
}

/// Asked first, saying what else goes, of an item a list shows or what Arrange's cursor is on, an item of a section
/// nothing uses deleted without a question; refused where the set refuses it, and under the title of a deletion refused
/// where it cannot go for reasons it lists, such as the things still using it or a scene's being the song's last.
fn delete_question(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let song = scope.song();
    let (title, lines) = match target {
        Target::Listed { item: ListedItem::Named { section, name }, .. } => {
            let Some(question) = named_question(scope.setlist(), section, name)? else {
                return Ok(None);
            };
            question
        }
        Target::Listed { item, is_playing } => arranged_question(song, item, *is_playing)?,
        Target::Arranged { place: ArrangePlace::Cell { track, .. }, .. } => {
            let name = song.track_name(*track);
            (named(messages::MSG_DELETE_CLIP_QUESTION, &[(fill::TRACK, name.into())]), Vec::new())
        }
        Target::Arranged { place, is_playing } => {
            let Some(item) = place.listed_item() else { return Ok(None) };
            arranged_question(song, &item, *is_playing)?
        }
        _ => return Ok(None),
    };
    Ok(Some(Dialog::yes_no(title, lines)))
}

/// A refusal of a deletion under its dialog's title, with lines saying why.
fn cannot_delete(lines: Vec<String>) -> Refused {
    Refused::shown(errors::ERR_CANT_DELETE_TITLE, lines)
}

/// Refused, under the title of a deletion refused, where a scene or a track cannot go now: the song's last scene, or a
/// scene or a track with clips while the song plays.
pub(crate) fn check_deletable(
    song: &Song,
    item: &ListedItem,
    is_playing: bool,
) -> Result<(), Refused> {
    match song.deletion_refusal(item, is_playing) {
        Some(refusal) => Err(cannot_delete(vec![refusal.to_string()])),
        None => Ok(()),
    }
}

/// Refused where the scene or the track cannot go now; else the question, saying how many clips go with it and, for a
/// track, how many clips stop grabbing it.
fn arranged_question(
    song: &Song,
    item: &ListedItem,
    is_playing: bool,
) -> Result<(String, Vec<String>), Refused> {
    check_deletable(song, item, is_playing)?;
    Ok(match item {
        ListedItem::Scene(id) => {
            let index = song.scene_index(*id).unwrap_or_default();
            let name = song.scene_name(index);
            let question = named(messages::MSG_DELETE_SCENE_QUESTION, &[(fill::NAME, name.into())]);
            let count = song.scenes().get(index).map_or(0, |scene| scene.clip_slots().len());
            (question, also_deleted(count))
        }
        ListedItem::Track(id) => {
            let name = song.track_name(*id);
            let question = named(messages::MSG_DELETE_TRACK_QUESTION, &[(fill::NAME, name.into())]);
            let mut lines = also_deleted(song.track_clip_count(*id));
            let grabbing = (song.scenes().iter().flat_map(|scene| scene.clip_slots()))
                .filter(|(_, clip)| clip.own(&clip::GRAB_TRACK) == Some(*id))
                .count();
            if grabbing > 0 {
                lines.push(named(messages::MSG_GRABBERS_STOP, &[(fill::COUNT, grabbing.into())]));
            }
            (question, lines)
        }
        ListedItem::Named { .. } => (String::new(), Vec::new()),
    })
}

/// Refused where the set refuses it, or where things use it and the set refuses deleting a used item; none where
/// nothing uses it, so that it goes without a question (3456), but for a song; else the question, naming the uses it
/// is taken out of, or for a pattern counting the clips that play it (3455 A).
fn named_question(
    setlist: &Setlist,
    section: &str,
    name: &str,
) -> Result<Option<(String, Vec<String>)>, Refused> {
    if let Some(refusal) = setlist.refusal(section, ListActionKind::Delete, Some(name)) {
        return Err(refusal.into());
    }
    let uses = uses_of(setlist, section, name);
    if uses.is_empty() && !Setlist::asks_before_deleting(section) {
        return Ok(None);
    }
    let what = named(&section_words(section).1, &[(fill::NAME, name.into())]);
    let lines = match (uses.is_empty(), Setlist::deletion_of_used(section)) {
        (true, _) => Vec::new(),
        (false, UsedItemDeletion::Refused) => {
            let heading = named(errors::ERR_STILL_USED, &[(fill::WHAT, what.as_str().into())]);
            return Err(cannot_delete(uses_lines(heading, &uses)));
        }
        (false, UsedItemDeletion::TakenOut) => {
            uses_lines(messages::MSG_TAKEN_OUT_OF.to_string(), &uses)
        }
        (false, UsedItemDeletion::TakenOutOfClips) => {
            let clips = clips_playing(setlist, &[name.to_string()]);
            vec![counted(clips, messages::MSG_USED_IN_CLIPS)]
        }
    };
    let question = named(messages::MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())]);
    Ok(Some((question, lines)))
}

/// A line saying what the uses are, then the first of them, then how many more there are.
fn uses_lines(heading: String, uses: &[String]) -> Vec<String> {
    let mut lines = vec![heading];
    lines.extend(uses.iter().take(MAX_LISTED_USES).cloned());
    if uses.len() > MAX_LISTED_USES {
        let more = uses.len() - MAX_LISTED_USES;
        lines.push(named(errors::ERR_AND_MORE, &[(fill::COUNT, more.into())]));
    }
    lines
}

/// The line saying how many clips a deletion takes with it; none where it takes none.
fn also_deleted(count: usize) -> Vec<String> {
    (count > 0)
        .then(|| named(messages::MSG_ALSO_DELETES_CLIPS, &[(fill::COUNT, count.into())]))
        .into_iter()
        .collect()
}

/// The item deleted, answered YES: a list's, or what Arrange's cursor is on, taken out as Cut takes it.
fn apply_delete(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let focus_after = match &request.target {
        Target::Listed { item, .. } => delete_item(scope, item)?,
        Target::Arranged { place, is_playing } => take_out(scope, *place, *is_playing)?,
        _ => None,
    };
    Ok(Outcome { focus_after, ..Outcome::default() })
}

/// An item deleted, and where the focus goes after: on the header now at a track's or a scene's place, the song's own
/// cell where no track is left; nowhere for an item of a section.
pub fn delete_item(
    scope: &mut EditScope<'_>,
    item: &ListedItem,
) -> Result<Option<FocusAfter>, Refused> {
    let place = scope.read_scope().and_then(|read| match item {
        ListedItem::Track(id) => read.song().shown_place(*id),
        ListedItem::Scene(id) => read.song().scene_index(*id),
        ListedItem::Named { .. } => None,
    });
    item.delete(scope)?;
    let (Some(at), Some(song)) = (place, scope.song()) else { return Ok(None) };
    Ok(match item {
        ListedItem::Track(_) => Some(song.track_near(at)),
        _ => song.scene_near(at),
    })
}
