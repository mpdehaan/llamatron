// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The status on the line over the page, brought up as a person's keys, clicks and files bring it up: a message on
//! Arrange and over a clip's places, a refusal of a dialog's answer, and a refusal longer than the line gives room for
//! while a dialog is open, each ending at the one edge before the clock until the next input, nothing around it moving;
//! and a name too long for its place, cut there and whole under the pointer.

use std::path::PathBuf;

use llamatron_model::commands::command::Command;
use llamatron_ux::actions::hint;
use llamatron_ux::window::targets::{UiTargetId, UiTargetRange};
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{
    ARRANGE_KEY, DOWN, ENTER, ESCAPE, JUMP, LARGER_TYPE, LISTEN, PICTURES_WINDOW, REDO, RENAME,
    SINGLE_CLICK, SMALLER_TYPE, STEPS_TO_THE_LARGEST_TYPE, UNDO,
};
use crate::details::UiGlassType;
use crate::dialog_tabs::problems_of_rule;
use crate::lists::{choose_mode, PATTERNS, PATTERNS_KEY};
use crate::main_paths::UiPagePart;
use crate::tour::UiTour;
use crate::{least_window, UiDoorStep, UiSubwindowShown};

/// The layout rule that the status is a gap before the clock, by the start of its problems.
const STATUS_RULE: &str = "45:";
/// The key that opens Help.
const HELP: &str = "F1";
/// The key of Silence, which does the same on every page and always tells what it silenced.
const SILENCE: &str = "Control+t";
/// A set file that is not there, whose name in full, this many times over, is longer than the line gives a message.
const MISSING_FILE: &str = "a_set_file_that_is_not_there_";
const MISSING_FILE_REPEATS: usize = 8;
/// A pattern's name of the most characters a name has, too long for a place at the window's least size.
const LONGEST_NAME: &str = "a pattern named at full length";
/// How far apart two messages may end, in the page's pixels: the engine's fractions of one.
const ONE_EDGE: f64 = 0.5;
/// The place of the clip on the line, after the one that is not always the same thing's.
const CLIPS_PLACE: u32 = 1;
/// The elements of the page that the line's own are between, by their kinds.
const LINE: &str = "context-bar";
const GLASS: &str = "glass-stack";

/// The status as the door reads it: its words, the whole of them under the pointer, whether it is a refusal, whether
/// its words are cut, how far it ends from the line's right edge, and whether nothing is drawn over it.
#[derive(Deserialize, Debug)]
struct UiStatusShown {
    text: String,
    title: String,
    is_refusal: bool,
    is_cut: bool,
    room_after: f64,
    is_seen: bool,
}

/// A place of the line that names a thing, as the door reads it: the word of its kind, the name shown and the whole of
/// it under the pointer, whether it is cut, and whether its page is the page shown.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiPlaceShown {
    kind: String,
    name: String,
    title: String,
    is_cut: bool,
    is_shown: bool,
}

/// The places of the line that name a thing, from its left.
fn places(tour: &mut UiTour) -> Vec<UiPlaceShown> {
    let places: Vec<Option<UiPlaceShown>> = tour.ask(&UiDoorStep::ContextBar);
    places.into_iter().flatten().collect()
}

/// Every kind of message at the pictures' size and at the window's least, and a name too long for its place.
pub(crate) fn every_message_is_read_beside_the_clock(tour: &mut UiTour, clip: UiTargetId) {
    let ends = Vec::from([
        on_arrange(tour),
        over_a_clips_places(tour, clip),
        in_the_largest_type(tour, clip),
        of_a_dialogs_answer(tour),
        over_an_open_dialog(tour),
    ]);
    let is_same = |(end, first): (&f64, &f64)| (end - first).abs() <= ONE_EDGE;
    let is_one_edge = ends.iter().all(|sizes| sizes.iter().zip(&ends[0]).all(is_same));
    tour.expect(is_one_edge, format!("the messages end {ends:?} pixels before the line does"));
    a_name_too_long_for_its_place_is_cut_and_still_clicked(tour, clip);
}

/// Silence on Arrange tells what it silenced; the next key clears it, and Undo and Redo tell nothing.
fn on_arrange(tour: &mut UiTour) -> Vec<f64> {
    tour.press(&[ARRANGE_KEY, SILENCE]);
    let shown = at_each_size(tour, "silence on Arrange");
    let is_told = shown.iter().all(|status| !status.is_refusal && !status.is_cut);
    tour.expect(is_told, format!("silence on Arrange tells {shown:?}"));
    for key in [DOWN, UNDO, REDO] {
        tour.press(&[SILENCE, key]);
        let after: Option<UiStatusShown> = tour.ask(&UiDoorStep::Status);
        tour.expect(after.is_none(), format!("{key} leaves the status {after:?}"));
    }
    rooms_after(&shown)
}

/// A pattern opened from a clip's page, the line naming the clip and what belongs to it.
fn open_clips_pattern(tour: &mut UiTour, clip: UiTargetId) {
    tour.press(&[ARRANGE_KEY]);
    tour.click_place(clip, SINGLE_CLICK);
    tour.press(&[ENTER, JUMP]);
}

/// A clip's pattern listened to and stopped at the least size: nothing around the line moves as the message comes, and
/// the places are as they were once the next key clears it.
fn over_a_clips_places(tour: &mut UiTour, clip: UiTargetId) -> Vec<f64> {
    open_clips_pattern(tour, clip);
    tour.at_least_size(|tour| {
        let named = places(tour);
        let before = parts_beside_the_line(tour);
        tour.press(&[LISTEN, LISTEN]);
        let after = parts_beside_the_line(tour);
        let is_unmoved = before.len() == after.len()
            && before.iter().zip(&after).all(|(before, after)| after.stands_as(before));
        tour.expect(is_unmoved, "a message moves the page around the line");
        tour.press(&[DOWN]);
        let left = places(tour);
        tour.expect(left == named, format!("the message gone, the line names {left:?}"));
    });
    tour.press(&[LISTEN, LISTEN]);
    let shown = at_each_size(tour, "stop on a clip's pattern");
    let is_whole = shown.iter().all(|status| !status.is_cut);
    tour.expect(is_whole, format!("stop on a clip's pattern tells {shown:?}"));
    rooms_after(&shown)
}

/// The same with the glass's type at its largest, which leaves the line's own as it is.
fn in_the_largest_type(tour: &mut UiTour, clip: UiTargetId) -> Vec<f64> {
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

/// The elements of the page before the line's own and after them.
fn parts_beside_the_line(tour: &mut UiTour) -> Vec<UiPagePart> {
    let mut parts: Vec<UiPagePart> = tour.ask(&UiDoorStep::Parts);
    let place = |parts: &[UiPagePart], kind: &str| parts.iter().position(|part| part.is(kind));
    if let (Some(line), Some(glass)) = (place(&parts, LINE), place(&parts, GLASS)) {
        parts.drain(line + 1..glass);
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

/// A file dropped while Help's dialog is open, which is not there, is refused by a message that names it, longer than
/// the line gives room for, cut at its right and read beside the dialog, which stays open.
fn over_an_open_dialog(tour: &mut UiTour) -> Vec<f64> {
    tour.press(&[HELP]);
    let path = PathBuf::from(MISSING_FILE.repeat(MISSING_FILE_REPEATS));
    let _: Value = tour.ask(&UiDoorStep::DropFile { path });
    let shown = at_each_size(tour, "a file not there");
    let is_cut = shown.iter().all(|status| status.is_refusal && status.is_cut);
    tour.expect(is_cut, format!("a file not there tells {shown:?}"));
    let dialog: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(dialog.is_some(), "a file not there closes Help");
    tour.press(&[ESCAPE]);
    rooms_after(&shown)
}

/// A clip whose pattern has the longest name shows that name cut in its place at the window's least size, the whole of
/// it under the pointer, and a click on the place shows the clip's page again from its scene's.
fn a_name_too_long_for_its_place_is_cut_and_still_clicked(tour: &mut UiTour, clip: UiTargetId) {
    tour.press(&[ARRANGE_KEY]);
    tour.click_place(clip, SINGLE_CLICK);
    tour.press(&[ENTER]);
    let shown = places(tour).into_iter().find(|place| place.is_shown);
    let Some(UiPlaceShown { kind: clips_kind, title: pattern, .. }) = shown else {
        return tour.fault("the line names no clip on the clip's page");
    };
    choose_mode(tour, PATTERNS);
    tour.click_row(&pattern);
    tour.press(&[RENAME]);
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: LONGEST_NAME.to_string() });
    tour.press(&[ENTER, ARRANGE_KEY]);
    tour.click_place(clip, SINGLE_CLICK);
    tour.press(&[ENTER]);
    tour.at_least_size(|tour| {
        let shown = places(tour).into_iter().find(|place| place.is_shown);
        let is_cut = shown.as_ref().is_some_and(|place| place.is_cut);
        let is_named = shown.as_ref().is_some_and(|place| place.title.contains(LONGEST_NAME));
        tour.expect(is_cut && is_named, format!("the longest name shows as {shown:?}"));
        tour.picture_named("Status a name too long for its place");
        let scene = UiTargetId(UiTargetRange::ContextBar.first() + CLIPS_PLACE + 1);
        tour.click_place(scene, SINGLE_CLICK);
        let other = places(tour).into_iter().find(|place| place.is_shown);
        tour.expect(other != shown, format!("a click beside the clip's place shows {other:?}"));
        let clips = UiTargetId(UiTargetRange::ContextBar.first() + CLIPS_PLACE);
        tour.click_place(clips, SINGLE_CLICK);
        let back = places(tour).into_iter().find(|place| place.is_shown);
        let is_clips = back.as_ref().is_some_and(|place| place.kind == clips_kind);
        tour.expect(is_clips, format!("a click on the clip's cut name shows {back:?}"));
    });
    tour.press(&[UNDO, ARRANGE_KEY]);
}

/// The status at the pictures' size and at the window's least, each time seen, the whole of its words under the
/// pointer, and in its place on the line, and pictured under its name.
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
