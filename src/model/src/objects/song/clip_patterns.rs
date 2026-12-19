// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The patterns a clip on Arrange plays: a clip of a pattern, or of a new blank one, put in an empty cell, a pattern
//! dragged onto a cell, and a pattern added to or taken out of a clip's list, with the operations that ask for each.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    MSG_ADD_PATTERN_TITLE, MSG_EXISTING_PATTERN_CHOICE, MSG_NEW_PATTERN_SOURCE_CHOICE,
};
use llamatron_strings::text::messages::{
    MSG_NEW_PATTERN_CHOICE, MSG_NEW_PATTERN_PROMPT, MSG_PATTERN_FOR_CLIP_TITLE,
};
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{errors, named};

use crate::addresses::scope::{EditScope, ReadScope};
use crate::addresses::ClipRef;
use crate::commands::dialog::{Answer, Check, ChoiceRow, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::clip::ClipSlot;
use crate::objects::ids::{SceneId, TrackId};
use crate::objects::scene::new_scene::add_named_scene;
use crate::objects::setlist::pattern_groups::BlankPattern;
use crate::objects::setlist::shown::sorted_names;
use crate::objects::setlist::Item;
use crate::objects::song::add_starting_track;
use crate::objects::song::clipboard::{pattern_kind_refused, ArrangePlace};
use crate::objects::track_type::{TrackType, TRACK_TYPE};
use crate::pages::lists::ListRowId;

/// Add clip (ENTER on an empty cell): the clip's pattern chosen, a new blank one first, then those of the track's kind;
/// a new pattern's page then opened.
pub static ADD_CLIP: Operation =
    Operation::asks_once(ActionTitle::ADD_CLIP, clip_pattern_choice, Change::Edit(add_clip));

/// Add pattern (P on an empty cell): the clip's pattern chosen as Add clip chooses it, Arrange staying shown.
pub static ADD_CLIP_HERE: Operation = Operation::asks_once(
    ActionTitle::ADD_PATTERN,
    clip_pattern_choice,
    Change::Edit(add_clip_here),
);

/// Blank pattern (B on an empty cell): a clip of a new blank pattern, its page then opened.
pub static BLANK_CLIP: Operation =
    Operation::immediate(ActionTitle::BLANK_PATTERN, Change::Edit(add_blank_clip));

/// Add pattern, on a clip's page: whether an existing pattern or a new one, then the pattern chosen or the new one's
/// name; the cursor then on its row of the clip's list.
pub static ADD_TO_CLIP: Operation =
    Operation::asks_each(ActionTitle::ADD_PATTERN, added_pattern_prompt, Change::Edit(add_to_clip));

/// A pattern dragged onto a place of Arrange, the pattern given as the answer: a clip playing it where the cell is
/// empty, else the cell's clip plays it alone; on a `+` a new track of the pattern's kind, on the row that adds a scene
/// a new scene, the clip then in that cell, all one undo step; refused onto a track or a `+` of the other kind.
pub static DROP_PATTERN: Operation = Operation::on_cell(drop_pattern);

/// Where a pattern dragged onto Arrange lands: a scene's row, or the row that adds a scene where it names none; and a
/// track's column or a `+` column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropPlace {
    pub scene: Option<SceneId>,
    pub track: DropTrack,
}

/// The column a pattern dragged onto Arrange lands in: a track's, or a `+` column that adds a track among the drums or
/// the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropTrack {
    Existing(TrackId),
    New { is_drums: bool },
}

/// `Bksp` on a row of a clip's Patterns: the pattern of the row taken out of the clip's list; refused for its last
/// pattern, since a clip must play something.
pub static REMOVE_CLIP_PATTERN: Operation = Operation::on_cell(remove_clip_pattern);

/// A pattern dragged onto a row of a clip's Patterns, the pattern given as the answer: put in the clip's list at the
/// row's place, the row a place past its last putting it after them, the cursor then on its row; refused for a pattern
/// of another kind than the track's.
pub static INSERT_CLIP_PATTERN: Operation = Operation::on_cell(insert_clip_pattern);

/// A row of a clip's Patterns dragged to another place of the list, the place it takes given as the answer, counted
/// from 0, the rows between closing up behind it; the cursor then on its row.
pub static MOVE_CLIP_PATTERN: Operation = Operation::on_cell(move_clip_pattern);

/// A row of a clip's Patterns a request acts on: the clip's cell, by its scene's place and its track, the patterns the
/// clip plays, and the row's place among them.
struct ClipRow {
    index: usize,
    track: TrackId,
    names: Vec<String>,
    row: usize,
}

impl ClipRow {
    /// The row of the clip's list a request's target names, with the set read as it stands; none for another target.
    fn of(scope: &EditScope<'_>, request: &Request) -> Option<ClipRow> {
        let Target::Row { list, row } = &request.target else { return None };
        let (index, track) = placed_cell(scope, list)?;
        let names = clip_patterns(scope.read_scope()?, index, track);
        Some(ClipRow { index, track, names, row: *row })
    }

    /// Writes the patterns the clip plays as the row's list now holds them; refused for none.
    fn write(self, scope: &mut EditScope<'_>) -> Result<(), Refused> {
        write_clip_patterns(scope, self.index, self.track, self.names)
    }
}

/// The cell a request acts on: its scene and its track.
fn cell(target: &Target) -> Option<(SceneId, TrackId)> {
    match target {
        Target::Arranged { place: ArrangePlace::Cell { scene, track }, .. } => {
            Some((*scene, *track))
        }
        _ => None,
    }
}

/// The patterns a clip on a track may play, those of the track's kind, in the order of names.
pub fn patterns_for_track(scope: ReadScope<'_>, track: TrackId) -> Vec<String> {
    let kind = scope.song().track_type(track);
    let patterns = scope.setlist().items(SetSectionWords::PATTERNS);
    let names: Vec<String> = patterns
        .iter()
        .filter(
            |(_, item)| matches!(item, Item::Pattern(pattern) if pattern.get(&TRACK_TYPE) == kind),
        )
        .map(|(name, _)| name.clone())
        .collect();
    sorted_names(&names)
}

/// The patterns a clip of a cell plays, by name; none where the cell holds no clip.
fn clip_patterns(scope: ReadScope<'_>, index: usize, track: TrackId) -> Vec<String> {
    ClipRef { scene: index, track }.patterns(scope.song()).unwrap_or_default()
}

/// Puts a clip in a cell, by its scene's place, in place of the one there, or after the scene's others where there is
/// none; refused, nothing changed, where the clip names something the set does not hold.
fn put_clip(
    scope: &mut EditScope<'_>,
    index: usize,
    track: TrackId,
    clip: ClipSlot,
) -> Result<(), Refused> {
    let mut changed = scope.setlist.clone();
    if let Some(song) = changed.song_mut(&scope.song) {
        song.replace_or_add_clip(index, track, clip);
    }
    changed.check_references().map_err(Refused::said)?;
    *scope.setlist = changed;
    Ok(())
}

/// The pattern of a row of the clip's list taken out of it; refused for its last pattern.
fn remove_clip_pattern(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(mut clip) = ClipRow::of(scope, request) else { return Ok(Outcome::default()) };
    if clip.names.len() <= 1 {
        return Err(Refused::said(errors::ERR_CLIP_NEEDS_A_PATTERN.to_string()));
    }
    if clip.row < clip.names.len() {
        clip.names.remove(clip.row);
    }
    clip.write(scope)?;
    Ok(Outcome::default())
}

/// The pattern answered put in the clip's list at the row's place, or after its last; refused for a pattern of another
/// kind than the track's.
fn insert_clip_pattern(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(mut clip), Some(Answer::Name(pattern))) =
        (ClipRow::of(scope, request), request.answers.first())
    else {
        return Ok(Outcome::default());
    };
    let Some(read) = scope.read_scope() else { return Ok(Outcome::default()) };
    read.song().check_clip_kind(read.setlist(), &ClipSlot::playing(pattern)?, clip.track)?;
    let at = clip.row.min(clip.names.len());
    clip.names.insert(at, pattern.clone());
    let outcome = on_row(&clip.names, at);
    clip.write(scope)?;
    Ok(outcome)
}

/// The pattern of the row moved to the place answered, or to the last place where the answer is past it.
fn move_clip_pattern(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Some(mut clip), Some(&Answer::Number(to))) =
        (ClipRow::of(scope, request), request.answers.first())
    else {
        return Ok(Outcome::default());
    };
    if clip.row >= clip.names.len() {
        return Ok(Outcome::default());
    }
    let moved = clip.names.remove(clip.row);
    let to = usize::try_from(to).unwrap_or_default().min(clip.names.len());
    clip.names.insert(to, moved);
    let outcome = on_row(&clip.names, to);
    clip.write(scope)?;
    Ok(outcome)
}

/// The pattern answered put where it was dropped, the scene and the track made first where it names new ones: a clip
/// of it in an empty cell, else the cell's clip playing it alone, the cursor then on the cell; refused onto a track or a
/// `+` of the other kind, or where the set holds no such pattern.
fn drop_pattern(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let (Target::Dropped(place), Some(Answer::Name(pattern))) =
        (&request.target, request.answers.first())
    else {
        return Ok(Outcome::default());
    };
    let clip = ClipSlot::playing(pattern)?;
    let kind = scope.setlist.pattern(pattern).map(|pattern| pattern.get(&TRACK_TYPE));
    let Some(song) = scope.song() else { return Ok(Outcome::default()) };
    let scene = place.scene.unwrap_or_else(|| add_named_scene(song, None));
    let track = match (place.track, kind) {
        (DropTrack::Existing(track), _) => track,
        (DropTrack::New { is_drums }, Some(kind)) if kind.is_drum() == is_drums => {
            add_starting_track(song, kind, None)
        }
        (DropTrack::New { is_drums }, Some(kind)) => {
            return Err(pattern_kind_refused(kind, &TrackType::added_at_name(is_drums)))
        }
        (DropTrack::New { .. }, None) => {
            let name = [(fill::NAME, pattern.as_str().into())];
            return Err(Refused::said(named(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &name)));
        }
    };
    let Some(read) = scope.read_scope() else { return Ok(Outcome::default()) };
    let Some(index) = read.song().scene_index(scene) else { return Ok(Outcome::default()) };
    read.song().check_clip_kind(read.setlist(), &clip, track)?;
    if clip_patterns(read, index, track).is_empty() {
        put_clip(scope, index, track, clip)?;
    } else {
        write_clip_patterns(scope, index, track, vec![pattern.clone()])?;
    }
    Ok(Outcome::at(FocusAfter::Clip { scene, track }))
}

/// Writes the patterns the clip of a cell, by its scene's place, plays; refused for none.
fn write_clip_patterns(
    scope: &mut EditScope<'_>,
    index: usize,
    track: TrackId,
    names: Vec<String>,
) -> Result<(), Refused> {
    let song = scope.song();
    let clip =
        song.and_then(|song| song.scene_mut(index)).and_then(|scene| scene.clip_slot_mut(track));
    match clip {
        Some(clip) => Ok(clip.set_patterns(Some(names))?),
        None => Ok(()),
    }
}

/// The scene's place and the track of the cell a request acts on, with the set read as it stands.
fn placed_cell(scope: &EditScope<'_>, target: &Target) -> Option<(usize, TrackId)> {
    let (scene, track) = cell(target)?;
    Some((scope.read_scope()?.song().scene_index(scene)?, track))
}

/// The clip's pattern to choose: a new blank one first, then each of the track's kind.
fn clip_pattern_choice(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Some((_, track)) = cell(target) else { return Ok(None) };
    let new = ChoiceRow {
        cells: vec![MSG_NEW_PATTERN_CHOICE.to_string()],
        answer: Answer::Word(MSG_NEW_PATTERN_CHOICE),
    };
    let named = patterns_for_track(scope, track)
        .into_iter()
        .map(|name| ChoiceRow { cells: vec![name.clone()], answer: Answer::Name(name) });
    let rows = std::iter::once(new).chain(named).collect();
    Ok(Some(Dialog::choice(MSG_PATTERN_FOR_CLIP_TITLE, rows)))
}

/// A clip of the pattern chosen put in the cell, or of a new blank one; the new pattern's name where one was made.
fn put_chosen_clip(
    scope: &mut EditScope<'_>,
    request: &Request,
) -> Result<Option<String>, Refused> {
    let Some((index, track)) = placed_cell(scope, &request.target) else { return Ok(None) };
    match request.answers.first() {
        Some(Answer::Name(pattern)) => {
            put_clip(scope, index, track, ClipSlot::playing(pattern)?)?;
            Ok(None)
        }
        Some(_) => Ok(Some(put_blank_clip(scope, index, track)?)),
        None => Ok(None),
    }
}

/// The clip chosen put in the cell, a new pattern's page then opened.
fn add_clip(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let made = put_chosen_clip(scope, request)?;
    Ok(made.map_or_else(Outcome::default, |name| Outcome::at(FocusAfter::Pattern(name))))
}

/// The clip chosen put in the cell, Arrange staying shown.
fn add_clip_here(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    put_chosen_clip(scope, request)?;
    Ok(Outcome::default())
}

/// A clip of a new blank pattern put in the cell, its page then opened.
fn add_blank_clip(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some((index, track)) = placed_cell(scope, &request.target) else {
        return Ok(Outcome::default());
    };
    let name = put_blank_clip(scope, index, track)?;
    Ok(Outcome::at(FocusAfter::Pattern(name)))
}

/// Puts a clip of a new blank pattern in a cell, by its scene's place: the pattern named from the track and grouped by
/// it, as long as a bar of the song, of the track's kind; the pattern's name.
fn put_blank_clip(
    scope: &mut EditScope<'_>,
    index: usize,
    track: TrackId,
) -> Result<String, Refused> {
    let Some(read) = scope.read_scope() else { return Ok(String::new()) };
    let group = read.song().track_own_name(track);
    let kind = read.song().track_type(track);
    let name = read.setlist().new_name(SetSectionWords::PATTERNS, &group);
    let steps = read.setlist().new_pattern_steps(read.song());
    let blank = BlankPattern { name: &name, steps, group: Some(&group), kind };
    scope.setlist.add_blank_pattern(&blank)?;
    put_clip(scope, index, track, ClipSlot::playing(&name)?)?;
    Ok(name)
}

/// First whether the pattern is an existing one or new; then the existing ones of the track's kind to choose from, or
/// the new one's name asked, a name made from the track's first.
fn added_pattern_prompt(
    scope: ReadScope<'_>,
    request: &Request,
) -> Result<Option<Dialog>, Refused> {
    let Some((_, track)) = cell(&request.target) else { return Ok(None) };
    Ok(match request.answers.as_slice() {
        [] => {
            let words = [MSG_EXISTING_PATTERN_CHOICE, MSG_NEW_PATTERN_SOURCE_CHOICE];
            Some(Dialog::of_words(MSG_ADD_PATTERN_TITLE, words))
        }
        [Answer::Word(MSG_EXISTING_PATTERN_CHOICE)] => {
            let rows = patterns_for_track(scope, track)
                .into_iter()
                .map(|name| ChoiceRow { cells: vec![name.clone()], answer: Answer::Name(name) });
            Some(Dialog::choice(MSG_ADD_PATTERN_TITLE, rows.collect()))
        }
        [Answer::Word(_)] => {
            let word = scope.song().track_own_name(track);
            let first_text = scope.setlist().new_name(SetSectionWords::PATTERNS, &word);
            let title = MSG_NEW_PATTERN_PROMPT.to_string();
            Some(Dialog::text_input(title, first_text, Check::Name))
        }
        _ => None,
    })
}

/// The pattern chosen added to the clip's list, or a new blank one of the name typed, of the kind of the clip's first
/// pattern; the cursor then on its row.
fn add_to_clip(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some((index, track)) = placed_cell(scope, &request.target) else {
        return Ok(Outcome::default());
    };
    let Some(read) = scope.read_scope() else { return Ok(Outcome::default()) };
    let mut names = clip_patterns(read, index, track);
    let name = match request.answers.as_slice() {
        [_, Answer::Name(name)] => name.clone(),
        [_, Answer::Text(typed)] => {
            let name = typed.trim().to_string();
            let first = names.first().and_then(|first| read.setlist().pattern(first));
            let Some(first) = first else { return Ok(Outcome::default()) };
            let group = read.song().track_own_name(track);
            let blank = BlankPattern {
                name: &name,
                steps: read.setlist().new_pattern_steps(read.song()),
                group: Some(&group),
                kind: first.get(&TRACK_TYPE),
            };
            scope.setlist.add_blank_pattern(&blank)?;
            name
        }
        _ => return Ok(Outcome::default()),
    };
    names.push(name);
    let outcome = on_row(&names, names.len() - 1);
    write_clip_patterns(scope, index, track, names)?;
    Ok(outcome)
}

/// The cursor put on the row at a place of a clip's list of patterns, counted from 0, by the row's identity, so that
/// it stands on that row where the list names its pattern on another row too.
fn on_row(names: &[String], index: usize) -> Outcome {
    let row = ListRowId::from_index(names.iter().map(String::as_str), index);
    row.map_or_else(Outcome::default, |row| Outcome::at(FocusAfter::PageRow(row)))
}
