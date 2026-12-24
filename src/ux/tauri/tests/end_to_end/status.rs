// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The status at the right end of the path's strip, brought up as a person's keys, clicks and files bring it up: a
//! message on Arrange and beside the longest path, a refusal of a dialog's answer, and a refusal longer than any strip
//! while a dialog stands open, each ending at the one edge until the next input; the separator before a status close to
//! the path; and the path whole but where a status, or its own length, leaves it no room.

use std::path::PathBuf;

use llamatron_model::commands::command::Command;
use llamatron_ux::actions::hint;
use llamatron_ux::window::targets::{UiTargetId, UiTargetRange};
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{
    ARRANGE_KEY, DOWN, ENTER, ESCAPE, JUMP, LEFT, LISTEN, PICTURES_WINDOW, REDO, RENAME,
    SINGLE_CLICK, UNDO,
};
use crate::details::UiGlassType;
use crate::dialog_tabs::problems_of_rule;
use crate::lists::{PATTERNS, PATTERNS_KEY};
use crate::main_paths::UiPagePart;
use crate::tour::UiTour;
use crate::{least_window, UiDoorStep, UiSubwindowShown};

/// The layout rule that holds the status's place on the strip, by the start of its problems.
const STATUS_RULE: &str = "45:";
/// The keys that open Help, and that make the glass's type a size larger and smaller.
const HELP: &str = "F1";
/// The key of Silence, which does the same on every page and always tells what it silenced.
const SILENCE: &str = "Control+t";
const LARGER_TYPE: &str = "Control+=";
const SMALLER_TYPE: &str = "Control+-";
/// The sizes of the type from the first to the largest.
const STEPS_TO_THE_LARGEST_TYPE: usize = 5;
/// A set file that is not there, whose name in full, this many times over, is longer than any strip.
const MISSING_FILE: &str = "a_set_file_that_is_not_there_";
const MISSING_FILE_REPEATS: usize = 8;
/// A pattern's name of the most characters a name has, with which a clip's pattern's path is longer than the strip of
/// the window's least size.
const LONGEST_NAME: &str = "a pattern named at full length";
/// The key that makes the note under the cursor longer, and what it tells on a step with no note, as the first is.
const LENGTHEN: &str = "]";
const REFUSED: &str = "no note under the cursor";
/// How far apart two messages may end, in the page's pixels: the engine's fractions of one.
const ONE_EDGE: f64 = 0.5;
/// How much wider the window gets at each step from its least width, in the page's pixels: less than the one space
/// between the room that leaves the separator out and the room it takes; and the most steps to a strip with room for all.
const WIDER: u32 = 6;
const MOST_WIDER: u32 = 150;
/// The place on the path of the clip's part, after Arrange's, and the words of a clip's page.
const CLIPS_PLACE: u32 = 1;
const CLIP_WORDS: &str = "Clip for";
/// The elements of the page the strip's own stand between, by their kinds.
const STRIP: &str = "page-caption";
const GLASS: &str = "glass-stack";

/// The status as the door reads it: its words, the whole of them under the pointer, whether it is a refusal, whether
/// its words are cut, whether the separator stands before it, how far they end from the strip's right edge, and whether
/// nothing stands over them.
#[derive(Deserialize, Debug)]
struct UiStatusShown {
    text: String,
    title: String,
    is_refusal: bool,
    is_cut: bool,
    is_separated: bool,
    room_after: f64,
    is_seen: bool,
}

/// The path as the door reads it: the whole of it under the pointer, its texts cut for want of room, and whether its
/// last part, whose page is shown, is cut.
#[derive(Deserialize, Debug, PartialEq)]
struct UiPathShown {
    title: String,
    cut: Vec<String>,
    is_last_cut: bool,
}

/// How the strip gives its room to the path and the status, from the narrowest strip to the widest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum UiStripRoom {
    PathCut,
    StatusCut,
    Separated,
    Apart,
}

impl UiStripRoom {
    const ALL: [UiStripRoom; 4] =
        [UiStripRoom::PathCut, UiStripRoom::StatusCut, UiStripRoom::Separated, UiStripRoom::Apart];

    /// The room the strip gives now, none where no status is told.
    fn shown(tour: &mut UiTour) -> Option<UiStripRoom> {
        let path: UiPathShown = tour.ask(&UiDoorStep::Path);
        let status: UiStatusShown = tour.ask::<Option<UiStatusShown>>(&UiDoorStep::Status)?;
        Some(match status {
            _ if !path.cut.is_empty() => UiStripRoom::PathCut,
            UiStatusShown { is_cut: true, .. } => UiStripRoom::StatusCut,
            UiStatusShown { is_separated: true, .. } => UiStripRoom::Separated,
            _ => UiStripRoom::Apart,
        })
    }
}

/// Every kind of message at the pictures' size and at the window's least, where the top bar's stripe has left the bar;
/// the strip's room shared out at each width between; and a path too long for the strip.
pub(crate) fn every_message_ends_the_paths_strip(tour: &mut UiTour, clip: UiTargetId) {
    let places = Vec::from([
        on_arrange(tour),
        beside_the_longest_path(tour, clip),
        beside_the_longest_path_in_the_largest_type(tour, clip),
        of_a_dialogs_answer(tour),
        over_an_open_dialog(tour),
    ]);
    let rooms: Vec<f64> = places.into_iter().flatten().collect();
    let is_one_edge = rooms.iter().all(|room| (room - rooms[0]).abs() <= ONE_EDGE);
    tour.expect(is_one_edge, format!("the messages end {rooms:?} pixels before the strip does"));
    the_status_then_the_path_give_way_as_the_window_narrows(tour, clip);
    a_path_too_long_for_the_strip_is_cut_and_still_clicked(tour, clip);
}

/// Silence on Arrange tells what it silenced; the next key clears it, and Undo and Redo tell nothing.
fn on_arrange(tour: &mut UiTour) -> Vec<f64> {
    tour.press(&[ARRANGE_KEY, SILENCE]);
    let shown = at_each_size(tour, "silence on Arrange");
    let is_told =
        shown.iter().all(|status| !status.is_refusal && !status.is_cut && !status.is_separated);
    tour.expect(is_told, format!("silence on Arrange tells {shown:?}"));
    for key in [DOWN, UNDO, REDO] {
        tour.press(&[SILENCE, key]);
        let after: Option<UiStatusShown> = tour.ask(&UiDoorStep::Status);
        tour.expect(after.is_none(), format!("{key} leaves the status {after:?}"));
    }
    rooms_after(&shown)
}

/// A pattern opened from a clip's page, whose path names the clip's track and scene and the pattern.
fn open_clips_pattern(tour: &mut UiTour, clip: UiTargetId) {
    tour.press(&[ARRANGE_KEY]);
    tour.click_place(clip, SINGLE_CLICK);
    tour.press(&[ENTER, JUMP]);
}

/// A clip's pattern listened to and stopped: at the least size the path gives the message its room, and is whole again
/// once the next key clears it; nothing but the strip changes as the message comes.
fn beside_the_longest_path(tour: &mut UiTour, clip: UiTargetId) -> Vec<f64> {
    open_clips_pattern(tour, clip);
    tour.at_least_size(|tour| {
        let path: UiPathShown = tour.ask(&UiDoorStep::Path);
        tour.expect(path.cut.is_empty(), format!("with no message the path is cut: {path:?}"));
        let before = parts_beside_the_strip(tour);
        tour.press(&[LISTEN, LISTEN]);
        let beside: UiPathShown = tour.ask(&UiDoorStep::Path);
        let gives_way = !beside.cut.is_empty() && !beside.is_last_cut && beside.title == path.title;
        tour.expect(gives_way, format!("beside a message the path is {beside:?}"));
        let after = parts_beside_the_strip(tour);
        let is_unmoved = before.len() == after.len()
            && before.iter().zip(&after).all(|(before, after)| after.stands_as(before));
        tour.expect(is_unmoved, "a message beside the path moves the page around the strip");
        tour.press(&[DOWN]);
        let left: UiPathShown = tour.ask(&UiDoorStep::Path);
        tour.expect(left == path, format!("the message gone, the path is {left:?}"));
    });
    tour.press(&[LISTEN, LISTEN]);
    let shown = at_each_size(tour, "stop on a clip's pattern");
    let is_whole = shown.iter().all(|status| !status.is_cut);
    tour.expect(is_whole, format!("stop on a clip's pattern tells {shown:?}"));
    rooms_after(&shown)
}

/// The same with the glass's type at its largest, which leaves the strip's own as it is.
fn beside_the_longest_path_in_the_largest_type(tour: &mut UiTour, clip: UiTargetId) -> Vec<f64> {
    let first: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    let largest: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.expect(largest.size > first.size, format!("{LARGER_TYPE} makes {first:?} {largest:?}"));
    open_clips_pattern(tour, clip);
    tour.press(&[SILENCE]);
    let shown = at_each_size(tour, "silence in the largest type");
    tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    rooms_after(&shown)
}

/// The elements of the page before the strip's own and after them.
fn parts_beside_the_strip(tour: &mut UiTour) -> Vec<UiPagePart> {
    let mut parts: Vec<UiPagePart> = tour.ask(&UiDoorStep::Parts);
    let place = |parts: &[UiPagePart], kind: &str| parts.iter().position(|part| part.is(kind));
    if let (Some(strip), Some(glass)) = (place(&parts, STRIP), place(&parts, GLASS)) {
        parts.drain(strip + 1..glass);
    }
    parts
}

/// Add Group given the name of a group the patterns have closes its dialog and is refused in the status.
fn of_a_dialogs_answer(tour: &mut UiTour) -> Vec<f64> {
    tour.press(&[ARRANGE_KEY, PATTERNS_KEY]);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::AddGroup) });
    let taken = crate::pattern_groups(PATTERNS).into_iter().next();
    let text = taken.map(|(name, _)| name).unwrap_or_default();
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text });
    tour.press(&[ENTER]);
    let shown = at_each_size(tour, "a group's name taken");
    let is_refused = shown.iter().all(|status| status.is_refusal && !status.is_cut);
    tour.expect(is_refused, format!("a group's name taken tells {shown:?}"));
    tour.press(&[ARRANGE_KEY]);
    rooms_after(&shown)
}

/// A file dropped that is not there, its name repeated so many times, is refused by a message that names it.
fn drop_missing_file(tour: &mut UiTour, repeats: usize) {
    let path = PathBuf::from(MISSING_FILE.repeat(repeats));
    let _: Value = tour.ask(&UiDoorStep::DropFile { path });
}

/// A file dropped while Help's dialog is open, which is not there, is refused by a message longer than the strip, cut at
/// its right after the separator, the path whole, and read over the dialog, which stays open.
fn over_an_open_dialog(tour: &mut UiTour) -> Vec<f64> {
    tour.press(&[HELP]);
    drop_missing_file(tour, MISSING_FILE_REPEATS);
    let shown = at_each_size(tour, "a file not there");
    let is_cut =
        shown.iter().all(|status| status.is_refusal && status.is_cut && status.is_separated);
    tour.expect(is_cut, format!("a file not there tells {shown:?}"));
    let dialog: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(dialog.is_some(), "a file not there closes Help");
    tour.press(&[ESCAPE]);
    rooms_after(&shown)
}

/// A refusal beside a clip's pattern's path, from the window's least width up: first the path is cut, then only the
/// status, then neither with the separator between them, then they stand apart, no rule broken at any width.
fn the_status_then_the_path_give_way_as_the_window_narrows(tour: &mut UiTour, clip: UiTargetId) {
    open_clips_pattern(tour, clip);
    drop_missing_file(tour, 1);
    let (least, height) = least_window();
    let mut rooms = Vec::new();
    for width in (least..).step_by(WIDER as usize).take(MOST_WIDER as usize) {
        let _: String = tour.ask(&UiDoorStep::Size { width, height });
        let broken = problems_of_rule(tour, STATUS_RULE);
        tour.expect(broken.is_empty(), format!("a refusal at {width} wide: {broken:?}"));
        rooms.extend(UiStripRoom::shown(tour));
        if rooms.last() == Some(&UiStripRoom::Apart) {
            break;
        }
    }
    let is_in_order = rooms.is_sorted();
    rooms.dedup();
    let is_right = is_in_order && rooms == UiStripRoom::ALL;
    tour.expect(is_right, format!("from {least} wide up the strip gives its room as {rooms:?}"));
    let (width, height) = PICTURES_WINDOW;
    let _: String = tour.ask(&UiDoorStep::Size { width, height });
}

/// A clip's pattern of the longest name makes a path longer than the strip of the window's least size: cut there with
/// and without a message, its whole text under the pointer, its clip's name still opening the clip's page.
fn a_path_too_long_for_the_strip_is_cut_and_still_clicked(tour: &mut UiTour, clip: UiTargetId) {
    open_clips_pattern(tour, clip);
    let path: UiPathShown = tour.ask(&UiDoorStep::Path);
    let Some(pattern) = path.title.split(' ').next_back().map(str::to_string) else {
        return tour.fault(format!("the path names no pattern: {path:?}"));
    };
    tour.press(&[ARRANGE_KEY, PATTERNS_KEY]);
    tour.click_row(&pattern);
    tour.press(&[RENAME]);
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: LONGEST_NAME.to_string() });
    tour.press(&[ENTER]);
    open_clips_pattern(tour, clip);
    tour.at_least_size(|tour| {
        expect_cut_path(tour, "a path too long", None);
        tour.press(&[LEFT, LENGTHEN]);
        expect_cut_path(tour, "a path too long beside a refusal", Some(REFUSED));
        let clips = UiTargetId(UiTargetRange::Path.first() + CLIPS_PLACE);
        tour.click_place(clips, SINGLE_CLICK);
        let clicked: UiPathShown = tour.ask(&UiDoorStep::Path);
        let is_clips = clicked.title.contains(CLIP_WORDS) && !clicked.title.contains(LONGEST_NAME);
        tour.expect(is_clips, format!("a click on the clip's cut name shows {clicked:?}"));
    });
    tour.press(&[UNDO, ARRANGE_KEY]);
}

/// The longest name's path cut, its whole text under the pointer, beside the status given, and pictured under its name.
fn expect_cut_path(tour: &mut UiTour, name: &str, told: Option<&str>) {
    let path: UiPathShown = tour.ask(&UiDoorStep::Path);
    let is_cut = path.title.ends_with(LONGEST_NAME) && !path.cut.is_empty();
    tour.expect(is_cut, format!("{name} is {path:?}"));
    let broken = problems_of_rule(tour, STATUS_RULE);
    tour.expect(broken.is_empty(), format!("{name}: {broken:?}"));
    let status: Option<UiStatusShown> = tour.ask(&UiDoorStep::Status);
    let is_told = status.as_ref().map(|status| status.title.as_str()) == told;
    tour.expect(is_told, format!("{name} tells {status:?}"));
    tour.picture_named(&format!("Status {name}"));
}

/// The status at the pictures' size and at the window's least, each time seen, the whole of its words under the
/// pointer, and in its place on the strip, and pictured under its name.
fn at_each_size(tour: &mut UiTour, name: &str) -> Vec<UiStatusShown> {
    let mut shown = Vec::new();
    for size in [PICTURES_WINDOW, least_window()] {
        tour.at_size(size, |tour| {
            let (width, _) = size;
            let status: Option<UiStatusShown> = tour.ask(&UiDoorStep::Status);
            let is_whole = status.as_ref().is_some_and(|status| {
                status.is_seen && !status.text.is_empty() && status.title == status.text
            });
            tour.expect(is_whole, format!("{name} at {width} wide tells {status:?}"));
            let broken = problems_of_rule(tour, STATUS_RULE);
            tour.expect(broken.is_empty(), format!("{name} at {width} wide: {broken:?}"));
            tour.picture_named(&format!("Status {name} {width} wide"));
            shown.extend(status);
        });
    }
    shown
}

fn rooms_after(shown: &[UiStatusShown]) -> Vec<f64> {
    shown.iter().map(|status| status.room_after).collect()
}
