// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The status at the right end of the path's strip, brought up as a person's keys, clicks and files bring it up: a
//! message on Arrange and beside the longest path, a refusal of a dialog's answer, and a refusal longer than any strip
//! while a dialog stands open, each ending at the one edge with the path whole beside it, until the next input.

use std::path::PathBuf;

use llamatron_model::commands::command::Command;
use llamatron_ux::actions::hint;
use llamatron_ux::window::targets::UiTargetId;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{
    ARRANGE_KEY, DOWN, ENTER, ESCAPE, JUMP, PICTURES_WINDOW, SINGLE_CLICK, UNDO,
};
use crate::dialog_tabs::problems_of_rule;
use crate::lists::{PATTERNS, PATTERNS_KEY};
use crate::tour::UiTour;
use crate::{least_window, UiDoorStep, UiSubwindowShown};

/// The layout rule that holds the status's place on the strip, by the start of its problems.
const STATUS_RULE: &str = "45:";
/// The key that opens Help.
const HELP: &str = "F1";
/// A set file that is not there, whose name in full, this many times over, is longer than any strip.
const MISSING_FILE: &str = "a_set_file_that_is_not_there_";
const MISSING_FILE_REPEATS: usize = 8;
/// How far apart two messages may end, in the page's pixels: the engine's fractions of one.
const ONE_EDGE: f64 = 0.5;

/// The status as the door reads it: its words, the whole of them under the pointer, whether it is a refusal, whether
/// its words are cut, how far they end from the strip's right edge, and whether nothing stands over them.
#[derive(Deserialize, Debug)]
struct UiStatusShown {
    text: String,
    title: String,
    is_refusal: bool,
    is_cut: bool,
    room_after: f64,
    is_seen: bool,
}

/// Every kind of message at the pictures' size and at the window's least, where the top bar's stripe has left the bar.
pub(crate) fn every_message_ends_the_paths_strip(tour: &mut UiTour, clip: UiTargetId) {
    let places = Vec::from([
        on_arrange(tour),
        beside_the_longest_path(tour, clip),
        of_a_dialogs_answer(tour),
        over_an_open_dialog(tour),
    ]);
    let rooms: Vec<f64> = places.into_iter().flatten().collect();
    let is_one_edge = rooms.iter().all(|room| (room - rooms[0]).abs() <= ONE_EDGE);
    tour.expect(is_one_edge, format!("the messages end {rooms:?} pixels before the strip does"));
}

/// Undo on Arrange tells what it undid, or that there is nothing to undo; the next key clears it.
fn on_arrange(tour: &mut UiTour) -> Vec<f64> {
    tour.press(&[ARRANGE_KEY, UNDO]);
    let shown = at_each_size(tour, "undo on Arrange");
    let is_told = shown.iter().all(|status| !status.is_refusal && !status.is_cut);
    tour.expect(is_told, format!("undo on Arrange tells {shown:?}"));
    tour.press(&[DOWN]);
    let after: Option<UiStatusShown> = tour.ask(&UiDoorStep::Status);
    tour.expect(after.is_none(), format!("the next key leaves the status {after:?}"));
    rooms_after(&shown)
}

/// Undo on a pattern opened from a clip's page, whose path names the clip's track and scene and the pattern.
fn beside_the_longest_path(tour: &mut UiTour, clip: UiTargetId) -> Vec<f64> {
    tour.click_place(clip, SINGLE_CLICK);
    tour.press(&[ENTER, JUMP, UNDO]);
    let shown = at_each_size(tour, "undo on a clip's pattern");
    tour.press(&[ARRANGE_KEY]);
    rooms_after(&shown)
}

/// Add Group given the name of a group the patterns have closes its dialog and is refused in the status.
fn of_a_dialogs_answer(tour: &mut UiTour) -> Vec<f64> {
    tour.press(&[PATTERNS_KEY]);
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

/// A file dropped while Help's dialog is open, which is not there, is refused by a message longer than the strip, cut at
/// its right and read over the dialog, which stays open.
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
