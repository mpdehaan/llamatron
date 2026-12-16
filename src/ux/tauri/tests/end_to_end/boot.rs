// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The box turning on and off: every headless page starts by skipping its boot with ENTER, which must end it at once;
//! the power button switches the box off, and a click on any cell or any key wakes it, playing the boot again, the
//! window then exactly as before; the boot left alone plays to its end, pictured at each stage, as is the shutdown;
//! and left alone with its clock running, it draws each frame within a budget and ends in the window.

use llamatron_model::commands::command::Command;
use llamatron_ux::actions::find;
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
    find(Command::Power).map(|(_, action)| action.hint()).unwrap_or_default()
}

/// Whether the boot is doing what it should, a problem where it is not.
fn expect_mode(tour: &mut UiTour, report: &UiBootReport, mode: Option<&str>, problem: &str) {
    tour.expect(report.mode.as_deref() == mode, format!("{problem}: {:?}", report.mode));
}

/// The boot the window starts with, pictured at each of its stages, ending in the window. Its times are said for the
/// start's measure.
pub(crate) fn the_boot_plays_each_stage_into_the_window(door: &mut UiPageDoor) {
    let times = BOOT_TIMES;
    // The backlight's rise and the title screen alone before the splash, then the splash, are stages of their own.
    let lengths =
        [times.dark, times.power, times.self_test, times.splash_delay, times.splash, times.settle];
    let mut start = 0;
    for length in lengths {
        for share in PICTURES_A_STAGE {
            let thirds = PICTURES_A_STAGE.len() as u32 + 1;
            let at = picture_at(door, BOOTING, start + length * share / thirds);
            let is_wrong = at.is_title_on_main_glass == Some(false);
            assert!(!is_wrong, "the title screen stands off the main glass at {start} ms");
            if length == times.self_test {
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

/// The power button switches the box off for good (the user, 2026-12-14, where a key or a click started it again):
/// pictured at each stage of the shutdown, and off, after which neither a click on a cell of the glass nor a key wakes
/// it; the page has then asked the program to close, which quits it.
pub(crate) fn the_power_button_switches_the_box_off_for_good(tour: &mut UiTour, cell: &str) {
    let _: Value = tour.ask(&UiDoorStep::Button { hint: power_hint() });
    let shutdown = SHUTDOWN_TIMES;
    for time in [shutdown.flicker / 2, shutdown.flicker + shutdown.light_out * 2] {
        picture_at(tour.door(), SHUTTING_DOWN, time);
    }
    let off: UiBootReport = tour.ask(&UiDoorStep::BootEnd);
    expect_mode(tour, &off, Some(OFF), "the shutdown does not end with the box off");
    let _: String = tour.ask(&UiDoorStep::Picture { path: picture_path(OFF) });
    let wakes = [
        (cell, UiDoorStep::Click { text: cell.to_string() }),
        (A_KEY, UiDoorStep::Keys { keys: vec![A_KEY.to_string()] }),
    ];
    for (wake, step) in wakes {
        let _: Value = tour.ask(&step);
        let still: UiBootReport = tour.ask(&UiDoorStep::Boot);
        expect_mode(tour, &still, Some(OFF), &format!("{wake} switches the box back on"));
    }
    let closings = tour.door().closings();
    tour.expect(
        closings == 1,
        format!("the page asked the program to close {closings} times, not once"),
    );
}

/// A picture of the boot stopped at a time, named by what the boot does and the time; what the boot then does.
fn picture_at(door: &mut UiPageDoor, name: &str, time: u32) -> UiBootReport {
    let report: UiBootReport = door.ask(&UiDoorStep::BootAt { time });
    let _: String =
        door.ask(&UiDoorStep::Picture { path: picture_path(&format!("{name}_{time}")) });
    report
}
