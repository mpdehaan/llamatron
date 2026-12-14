// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The box turning on and off: every headless page starts by skipping its boot with ENTER, which must end it at once;
//! the power button switches the box off, and a click on any cell or any key wakes it, playing the boot again, the
//! window then exactly as before; the boot left alone plays to its end, pictured at each stage, as is the shutdown;
//! and left alone with its clock running, it draws each frame within a budget and ends in the window.

use llamatron_ux::actions::{find, UiActionId};
use llamatron_ux::description::boot::{BOOT_TIMES, SHUTDOWN_TIMES};
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{BOOTING, OFF, PICTURES_A_STAGE, SHUTTING_DOWN};
use crate::tour::{picture_path, UiTour};
use crate::{UiDoorStep, UiPageDoor};

const ENTER: &str = "Enter";
const A_KEY: &str = "ArrowDown";
/// The longest a frame of the boot may wait for the next, in ms: past its longest measured, about 80, with room for
/// a busy computer, and far under the seconds a board costly to draw stalls the boot on its first frame.
const FRAME_BUDGET: f64 = 250.0;

/// What the boot is doing, how many of the board's lights are lit, when the first description was drawn and the boot last ended, and the longest wait between
/// two of its frames since it last began, in the page's milliseconds.
#[derive(Deserialize, Debug)]
pub(crate) struct UiBootReport {
    pub mode: Option<String>,
    pub lights_lit: u32,
    pub is_title_on_main_glass: Option<bool>,
    pub drawn_at: Option<f64>,
    pub ended_at: Option<f64>,
    pub longest_frame: f64,
    pub longest_frame_at: f64,
}

/// The boot playing as the headless page starts, and ENTER ending it at once.
pub(crate) fn skip_the_boot(door: &mut UiPageDoor) {
    let playing: UiBootReport = door.ask(&UiDoorStep::Boot);
    assert_eq!(playing.mode.as_deref(), Some(BOOTING), "the window starts with its boot");
    let _: Value = door.ask(&UiDoorStep::Keys { keys: vec![ENTER.to_string()] });
    let skipped: UiBootReport = door.ask(&UiDoorStep::Boot);
    assert_eq!(skipped.mode, None, "ENTER ends the boot at once");
}

fn power_hint() -> String {
    find(UiActionId::Power).map(|(_, action)| action.hint()).unwrap_or_default()
}

/// Whether the boot is doing what it should, a problem where it is not.
fn expect_mode(tour: &mut UiTour, report: &UiBootReport, mode: Option<&str>, problem: &str) {
    tour.expect(report.mode.as_deref() == mode, format!("{problem}: {:?}", report.mode));
}

/// The power button switches the box off; where it is off, a click on a cell of the glass, and a key, each wake it
/// and play the boot, which ENTER skips; the window is then exactly as it was, its cursor where it stood.
pub(crate) fn the_power_button_switches_the_box_off_and_a_click_or_a_key_wakes_it(
    tour: &mut UiTour,
    cell: &str,
) {
    let before: Value = tour.ask(&UiDoorStep::Cursor);
    let wakes = [
        (cell, UiDoorStep::Click { text: cell.to_string() }),
        (A_KEY, UiDoorStep::Keys { keys: vec![A_KEY.to_string()] }),
    ];
    for (wake, step) in wakes {
        let _: Value = tour.ask(&UiDoorStep::Button { hint: power_hint() });
        let turning: UiBootReport = tour.ask(&UiDoorStep::Boot);
        expect_mode(tour, &turning, Some(SHUTTING_DOWN), "the power button turns no box off");
        let off: UiBootReport = tour.ask(&UiDoorStep::BootEnd);
        expect_mode(tour, &off, Some(OFF), "the shutdown does not end with the box off");
        let _: Value = tour.ask(&step);
        let woken: UiBootReport = tour.ask(&UiDoorStep::Boot);
        expect_mode(tour, &woken, Some(BOOTING), &format!("{wake} wakes no box that is off"));
        tour.press(&[ENTER]);
        let on: UiBootReport = tour.ask(&UiDoorStep::Boot);
        expect_mode(tour, &on, None, "ENTER does not skip the boot again");
        let after: Value = tour.ask(&UiDoorStep::Cursor);
        let problem = format!("the window after {wake} is not as before: {after} for {before}");
        tour.expect(after == before, problem);
    }
    tour.stop();
}

/// The box switched off and on again, each left to play: pictured at each stage of the shutdown, off, and at each
/// stage of the boot, which ends in the window as before. Its times are said for the start's measure.
pub(crate) fn the_boot_and_the_shutdown_play_to_their_ends(tour: &mut UiTour) {
    let _: Value = tour.ask(&UiDoorStep::Button { hint: power_hint() });
    let shutdown = SHUTDOWN_TIMES;
    for time in [shutdown.flicker / 2, shutdown.flicker + shutdown.light_out * 2] {
        picture_at(tour, SHUTTING_DOWN, time);
    }
    let off: UiBootReport = tour.ask(&UiDoorStep::BootEnd);
    expect_mode(tour, &off, Some(OFF), "the shutdown does not end with the box off");
    let _: String = tour.ask(&UiDoorStep::Picture { path: picture_path(OFF) });
    tour.press(&[A_KEY]);
    let times = BOOT_TIMES;
    // The backlight's rise and the title screen alone before the splash, then the splash, are stages of their own.
    let lengths =
        [times.dark, times.power, times.self_test, times.splash_delay, times.splash, times.settle];
    let mut start = 0;
    for length in lengths {
        for share in PICTURES_A_STAGE {
            let thirds = PICTURES_A_STAGE.len() as u32 + 1;
            let at = picture_at(tour, BOOTING, start + length * share / thirds);
            let is_wrong = at.is_title_on_main_glass == Some(false);
            tour.expect(
                !is_wrong,
                format!("the title screen stands off the main glass at {start} ms"),
            );
            if length == times.self_test {
                let problem =
                    format!("only {} light lit in the self-test at {start} ms", at.lights_lit);
                tour.expect(at.lights_lit > 1, problem);
            }
        }
        start += length;
    }
    let ended: UiBootReport = tour.ask(&UiDoorStep::BootEnd);
    expect_mode(tour, &ended, None, "the boot does not end in the window");
    eprintln!(
        "boot: first description drawn at {:?} ms, boot ended at {:?} ms",
        ended.drawn_at, ended.ended_at
    );
    tour.stop();
}

/// The box switched off and on again, the boot left alone with its clock never stopped: each frame follows the last
/// within the budget, and the boot ends in the window.
pub(crate) fn the_boot_left_alone_plays_smoothly_into_the_window(tour: &mut UiTour) {
    let _: Value = tour.ask(&UiDoorStep::Button { hint: power_hint() });
    let off: UiBootReport = tour.ask(&UiDoorStep::BootEnd);
    expect_mode(tour, &off, Some(OFF), "the shutdown does not end with the box off");
    tour.press(&[A_KEY]);
    let ended: UiBootReport = tour.ask(&UiDoorStep::BootEnd);
    expect_mode(tour, &ended, None, "the boot left alone does not end in the window");
    let (longest, at) = (ended.longest_frame, ended.longest_frame_at);
    eprintln!("boot left alone: its longest frame {longest:.0} ms, {at:.0} ms into it");
    let problem = format!(
        "a frame of the boot waited {longest:.0} ms for the next, {at:.0} ms into it, over {FRAME_BUDGET} ms"
    );
    tour.expect(longest <= FRAME_BUDGET, problem);
    tour.stop();
}

/// A picture of the boot stopped at a time, named by what the boot does and the time; what the boot then does.
fn picture_at(tour: &mut UiTour, name: &str, time: u32) -> UiBootReport {
    let report: UiBootReport = tour.ask(&UiDoorStep::BootAt { time });
    let _: String =
        tour.ask(&UiDoorStep::Picture { path: picture_path(&format!("{name}_{time}")) });
    report
}
