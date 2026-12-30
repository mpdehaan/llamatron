// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The box turning on and off: every headless page starts with its boot, which ENTER must end at once while it plays;
//! the power button, only a cosmetic simulation (3402 A), switches the box off, and a click on any cell or any key
//! brings it back, playing the boot again, the window then exactly as before; the boot left alone plays to its end, pictured at each stage, as is the shutdown;
//! and left alone with its clock running, it draws each frame within a budget and ends in the window.

use llamatron_model::commands::command::Command;
use llamatron_ux::actions::hint;
use llamatron_ux::description::boot::{BOOT_TIMES, SHUTDOWN_TIMES};
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{BOOTING, DOWN, ENTER, OFF, PICTURES_A_STAGE, SHUTTING_DOWN};
use crate::pictures::UiMotion;
use crate::tour::UiTour;
use crate::{UiDoorStep, UiPageDoor};

/// A key pressed to bring the box back: any key does.
const A_KEY: &str = DOWN;
/// The longest a frame of the boot may wait for the next, in ms: past its longest measured with no other test running
/// beside it, 80 to 114, and far under the seconds a board costly to draw stalls the boot on its first frame.
const FRAME_BUDGET: f64 = 250.0;
/// How long each stage of the boot plays, in the order they play, in ms.
const STAGE_LENGTHS: &[u32] = &[
    BOOT_TIMES.dark,
    BOOT_TIMES.power,
    BOOT_TIMES.self_test,
    BOOT_TIMES.phosphor,
    BOOT_TIMES.settle,
];

/// What the boot is doing, how many of the board's lights are lit, when the first description was drawn and the boot
/// last ended, and the longest wait between two of its frames since it last began, in the page's milliseconds.
#[derive(Deserialize, Debug)]
pub(crate) struct UiBootReport {
    pub mode: Option<String>,
    pub lights_lit: u32,
    pub drawn_at: Option<f64>,
    pub ended_at: Option<f64>,
    pub longest_frame: f64,
    pub longest_frame_at: f64,
}

impl UiBootReport {
    /// Whether the boot has ended by itself, by the page's own times: it played for at least all its stages' length.
    fn has_played_whole(&self) -> bool {
        let whole = f64::from(STAGE_LENGTHS.iter().sum::<u32>());
        let played = self.drawn_at.zip(self.ended_at).map(|(drawn, ended)| ended - drawn);
        self.mode.is_none() && played.is_some_and(|played| played >= whole)
    }
}

/// The boot playing as the headless page starts, and ENTER ending it at once. On a busy computer the boot may have
/// played whole before the page answers, and then nothing is left to skip.
pub(crate) fn skip_the_boot(door: &mut UiPageDoor) {
    let start: UiBootReport = door.ask(&UiDoorStep::Boot);
    if start.has_played_whole() {
        return;
    }
    assert_eq!(start.mode.as_deref(), Some(BOOTING), "the window starts with its boot: {start:?}");
    let _: Value = door.ask(&UiDoorStep::Keys { keys: vec![ENTER.to_string()] });
    let skipped: UiBootReport = door.ask(&UiDoorStep::Boot);
    assert_eq!(skipped.mode, None, "ENTER ends the boot at once: {skipped:?}");
}

fn power_hint() -> String {
    hint(Command::Power)
}

/// Whether the boot is doing what it should, a problem where it is not.
fn expect_mode(tour: &mut UiTour, report: &UiBootReport, mode: Option<&str>, problem: &str) {
    tour.expect(report.mode.as_deref() == mode, format!("{problem}: {:?}", report.mode));
}

/// The boot the window starts with, pictured at each of its stages, ending in the window. Its times are said for the
/// start's measure.
pub(crate) fn the_boot_plays_each_stage_into_the_window(door: &mut UiPageDoor) {
    let mut start = 0;
    for &length in STAGE_LENGTHS {
        for share in PICTURES_A_STAGE {
            let thirds = PICTURES_A_STAGE.len() as u32 + 1;
            let at = picture_at(door, BOOTING, start + length * share / thirds);
            if length == BOOT_TIMES.self_test {
                let lit = at.lights_lit;
                assert!(lit > 1, "only {lit} light lit in the self-test at {start} ms");
            }
        }
        start += length;
    }
    let ended: UiBootReport = door.ask(&UiDoorStep::BootEnd);
    assert_eq!(ended.mode.as_deref(), None, "the boot does not end in the window");
    eprintln!(
        "boot: first description drawn at {:?} ms, boot ended at {:?} ms",
        ended.drawn_at, ended.ended_at
    );
}

/// The boot the window starts with, left alone with its clock never stopped: each frame follows the last within the
/// budget, and the boot ends in the window.
pub(crate) fn the_boot_left_alone_plays_smoothly_into_the_window(door: &mut UiPageDoor) {
    let ended: UiBootReport = door.ask(&UiDoorStep::BootEnd);
    assert_eq!(ended.mode.as_deref(), None, "the boot left alone does not end in the window");
    let (longest, at) = (ended.longest_frame, ended.longest_frame_at);
    eprintln!("boot left alone: its longest frame {longest:.0} ms, {at:.0} ms into it");
    assert!(
        longest <= FRAME_BUDGET,
        "a frame of the boot waited {longest:.0} ms for the next, {at:.0} ms into it, over {FRAME_BUDGET} ms"
    );
}

/// The power button, only a cosmetic simulation (3402 A), plays its shutdown, pictured at each stage, and leaves the
/// box off, which stays off while nothing is pressed (the user, where it powered back up by itself); a click on a cell
/// of the glass, and a key, each bring it back with the boot, which ENTER skips, the window then exactly as before.
pub(crate) fn the_power_button_plays_the_shutdown_and_a_click_or_a_key_brings_the_box_back(
    tour: &mut UiTour,
    cell: &str,
) {
    let before: Value = tour.ask(&UiDoorStep::Cursor);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: power_hint() });
    let shutdown = SHUTDOWN_TIMES;
    for time in [shutdown.flicker / 2, shutdown.flicker + shutdown.light_out * 2] {
        picture_at(tour.door(), SHUTTING_DOWN, time);
    }
    the_box_ends_off_and_stays_off(tour);
    tour.picture_named(OFF);
    the_box_comes_back_as_before(
        tour,
        cell,
        &UiDoorStep::Click { text: cell.to_string() },
        &before,
    );
    let _: Value = tour.ask(&UiDoorStep::Button { hint: power_hint() });
    the_box_ends_off_and_stays_off(tour);
    let a_key = UiDoorStep::Keys { keys: vec![A_KEY.to_string()] };
    the_box_comes_back_as_before(tour, A_KEY, &a_key, &before);
}

/// The shutdown ends with the box off, and it is still off with nothing pressed.
fn the_box_ends_off_and_stays_off(tour: &mut UiTour) {
    let off: UiBootReport = tour.ask(&UiDoorStep::BootEnd);
    expect_mode(tour, &off, Some(OFF), "the shutdown does not end with the box off");
    let still: UiBootReport = tour.ask(&UiDoorStep::Boot);
    expect_mode(tour, &still, Some(OFF), "the box switches back on with nothing pressed");
}

/// A person's click or key on the box that is off plays the boot, which ENTER skips, and the window is then exactly
/// as it was before, its cursor where it stood.
fn the_box_comes_back_as_before(tour: &mut UiTour, wake: &str, step: &UiDoorStep, before: &Value) {
    let _: Value = tour.ask(step);
    let woken: UiBootReport = tour.ask(&UiDoorStep::Boot);
    expect_mode(tour, &woken, Some(BOOTING), &format!("{wake} brings no box back"));
    tour.press(&[ENTER]);
    let on: UiBootReport = tour.ask(&UiDoorStep::Boot);
    expect_mode(tour, &on, None, "ENTER does not skip the boot");
    let after: Value = tour.ask(&UiDoorStep::Cursor);
    let problem = format!("the window after {wake} is not as before: {after} for {before}");
    tour.expect(after == *before, problem);
}

/// A picture of the boot stopped at a time, named by what the boot does and the time; what the boot then does. The
/// board's status lights, lit after the power light, go on blinking.
fn picture_at(door: &mut UiPageDoor, name: &str, time: u32) -> UiBootReport {
    let report: UiBootReport = door.ask(&UiDoorStep::BootAt { time });
    let look = format!("{name} {time}");
    let motion = if report.lights_lit > 1 { UiMotion::Moving } else { UiMotion::Still };
    door.picture(&look, &look, motion);
    report
}
