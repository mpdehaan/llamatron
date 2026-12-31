// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The status over the page, brought up as a person's keys, clicks and files bring it up: a message on Arrange and on a
//! clip's pattern, with the legend and without it, a refusal of a dialog's answer, and a refusal longer than its box has
//! room for while a dialog is open, each over no button until the next input, nothing of the page moving; and a name too
//! long for its place on the context bar, cut there and whole under the pointer.

use std::path::PathBuf;

use llamatron_model::commands::command::Command;
use llamatron_model::pages::page_kind::ContextPlace;
use llamatron_ux::actions::hint;
use llamatron_ux::window::targets::{UiTargetId, UiTargetRange};
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{
    ARRANGE_KEY, DOWN, ENTER, ESCAPE, LARGER_TYPE, PICTURES_WINDOW, REDO, RENAME, SINGLE_CLICK,
    SMALLER_TYPE, STEPS_TO_THE_LARGEST_TYPE, UNDO,
};
use crate::details::UiGlassType;
use crate::dialog_tabs::problems_of_rule;
use crate::lists::{choose_mode, PATTERNS, PATTERNS_KEY};
use crate::main_paths::UiPagePart;
use crate::tour::UiTour;
use crate::{least_window, UiDoorStep, UiSubwindowShown};

/// The layout rule that the status covers no button, by the start of its problems.
const STATUS_RULE: &str = "45:";
/// The key that opens Help.
const HELP: &str = "F1";
/// The key of Silence, which does the same on every page and always tells what it silenced.
const SILENCE: &str = "Control+t";
/// A set file that is not there, whose name, this many times over, is longer than a message has room for.
const MISSING_FILE: &str = "a_set_file_that_is_not_there_";
const MISSING_FILE_REPEATS: usize = 8;
/// A pattern's name of the most characters a name has, too long for a place at the window's least size.
const LONGEST_NAME: &str = "a pattern named at full length";
/// The places of the track and of the clip in the order of the context bar.
const TRACKS_PLACE: u32 = ContextPlace::Track as u32;
const CLIPS_PLACE: u32 = ContextPlace::Clip as u32;

/// The status as the door reads it: its words, the whole of them under the pointer, whether it is a refusal, whether
/// its words are cut, and whether nothing is drawn over it.
#[derive(Deserialize, Debug)]
struct UiStatusShown {
    text: String,
    title: String,
    is_refusal: bool,
    is_cut: bool,
    is_seen: bool,
}

/// A button of the context bar that names a thing, as the door reads it: the word of its kind, the name shown and the
/// whole of it under the pointer, whether it is cut, and whether its page is the page shown.
#[derive(Deserialize, Debug, PartialEq, Clone)]
struct UiPlaceShown {
    kind: String,
    name: String,
    title: String,
    is_cut: bool,
    is_shown: bool,
}

fn places(tour: &mut UiTour) -> Vec<UiPlaceShown> {
    tour.ask(&UiDoorStep::ContextBar)
}

/// Every kind of message at the pictures' size and at the window's least, and a name too long for its place.
pub(crate) fn every_message_is_read_over_the_page(tour: &mut UiTour, clip: UiTargetId) {
    on_arrange(tour);
    over_a_clips_pattern(tour, clip);
    with_the_legend_off(tour, clip);
    in_the_largest_type(tour, clip);
    of_a_dialogs_answer(tour);
    over_an_open_dialog(tour);
    a_name_too_long_for_its_place_is_cut_and_still_clicked(tour, clip);
}

/// Silence on Arrange tells what it silenced; the next key clears it, and Undo and Redo tell nothing.
fn on_arrange(tour: &mut UiTour) {
    tour.press(&[ARRANGE_KEY, SILENCE]);
    let shown = at_each_size(tour, "silence on Arrange");
    let is_told = shown.iter().all(|status| !status.is_refusal && !status.is_cut);
    tour.expect(is_told, format!("silence on Arrange tells {shown:?}"));
    for key in [DOWN, UNDO, REDO] {
        tour.press(&[SILENCE, key]);
        let after: Option<UiStatusShown> = tour.ask(&UiDoorStep::Status);
        tour.expect(after.is_none(), format!("{key} leaves the status {after:?}"));
    }
}

/// A clip's page, on its patterns, the context bar naming the clip and what belongs to it.
fn open_clips_pattern(tour: &mut UiTour, clip: UiTargetId) {
    tour.press(&[ARRANGE_KEY]);
    tour.click_place(clip, SINGLE_CLICK);
    tour.press(&[ENTER]);
}

/// Silence on a clip's pattern at the least size: nothing of the page moves as the message comes.
fn over_a_clips_pattern(tour: &mut UiTour, clip: UiTargetId) {
    open_clips_pattern(tour, clip);
    tour.at_least_size(|tour| {
        let before: Vec<UiPagePart> = tour.ask(&UiDoorStep::Parts);
        tour.press(&[SILENCE]);
        let after: Vec<UiPagePart> = tour.ask(&UiDoorStep::Parts);
        let is_there = |part: &&UiPagePart| after.iter().any(|now| now.stands_as(part));
        let moved: Vec<&UiPagePart> = before.iter().filter(|part| !is_there(part)).collect();
        tour.expect(moved.is_empty(), format!("a message moves {moved:?}"));
    });
    let shown = at_each_size(tour, "silence on a clip's pattern");
    let is_whole = shown.iter().all(|status| !status.is_cut);
    tour.expect(is_whole, format!("silence on a clip's pattern tells {shown:?}"));
}

/// The square L clicked, which hides the legend, and clicked again after, which shows it.
fn with_the_legend_off(tour: &mut UiTour, clip: UiTargetId) {
    open_clips_pattern(tour, clip);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::Legend) });
    tour.stop();
    tour.name_look("a pattern with the legend off");
    tour.press(&[SILENCE]);
    at_each_size(tour, "silence with the legend off");
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint(Command::Legend) });
}

/// The same with the page's type at its largest.
fn in_the_largest_type(tour: &mut UiTour, clip: UiTargetId) {
    let first: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    let largest: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    tour.expect(largest.size > first.size, format!("{LARGER_TYPE} makes {first:?} {largest:?}"));
    open_clips_pattern(tour, clip);
    tour.press(&[SILENCE]);
    at_each_size(tour, "silence in the largest type");
    tour.press(&[SMALLER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
}

/// Add Group given the name of a group the patterns have closes its dialog and is refused in the status.
fn of_a_dialogs_answer(tour: &mut UiTour) {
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
}

/// A file dropped while Help's dialog is open, which is not there, is refused by a message that names it, longer than
/// its box has room for, cut at its right and read over the dialog, which stays open.
fn over_an_open_dialog(tour: &mut UiTour) {
    tour.press(&[HELP]);
    let path = PathBuf::from(MISSING_FILE.repeat(MISSING_FILE_REPEATS));
    let _: Value = tour.ask(&UiDoorStep::DropFile { path });
    let shown = at_each_size(tour, "a file not there");
    let is_cut = shown.iter().all(|status| status.is_refusal && status.is_cut);
    tour.expect(is_cut, format!("a file not there tells {shown:?}"));
    let dialog: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(dialog.is_some(), "a file not there closes Help");
    tour.press(&[ESCAPE]);
}

/// A clip whose pattern has the longest name shows that name cut in its place at the window's least size, the whole of
/// it under the pointer, and a click on the place shows the clip's page again from its track's.
fn a_name_too_long_for_its_place_is_cut_and_still_clicked(tour: &mut UiTour, clip: UiTargetId) {
    tour.press(&[ARRANGE_KEY]);
    tour.click_place(clip, SINGLE_CLICK);
    tour.press(&[ENTER]);
    let shown = places(tour).into_iter().find(|place| place.is_shown);
    let Some(UiPlaceShown { kind: clips_kind, title: pattern, .. }) = shown else {
        return tour.fault("the context bar names no clip on the clip's page");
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
        tour.name_look("Status a name too long for its place");
        let track = UiTargetId(UiTargetRange::ContextBar.first() + TRACKS_PLACE);
        tour.click_place(track, SINGLE_CLICK);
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
/// pointer, and over no button.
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
            tour.name_look(&format!("Status {name} {width} wide"));
            shown.extend(status);
        });
    }
    shown
}
