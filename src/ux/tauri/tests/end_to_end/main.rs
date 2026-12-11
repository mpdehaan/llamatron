// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests of the real window, through the test door of the program built with the feature `end-to-end`. Each opens
//! the window off the visible screen, so they run only by `make -f Makefile.dev test-window`, never in the check.

mod window;

use std::io::{BufRead, BufReader, Lines, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde::de::DeserializeOwned;
use serde::Serialize;

/// What starts each line the door answers with.
const ANSWER_MARK: &str = "ANSWER ";

/// A step for the page, as the page's door reads it (`src/ux/tauri/web/src/end_to_end/door.ts`): report each region's
/// box, or press keys in turn, each press timed to the frame that shows its change.
#[cfg(test)]
#[derive(Serialize)]
#[serde(tag = "step")]
pub enum DoorStep {
    Regions,
    Press { keys: Vec<String>, count: u32 },
}

/// The program running with its door open: steps are written to it, and its answers read.
#[cfg(test)]
pub struct WindowDoor {
    program: Child,
    steps: Option<ChildStdin>,
    answers: Lines<BufReader<ChildStdout>>,
}

#[cfg(test)]
impl WindowDoor {
    /// The program started, its window off the visible screen.
    pub fn open() -> WindowDoor {
        let mut program = Command::new(env!("CARGO_BIN_EXE_llamatron-window"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let steps = program.stdin.take();
        let answers = BufReader::new(program.stdout.take().expect("its output")).lines();
        WindowDoor { program, steps, answers }
    }

    /// The page's answer to one step.
    pub fn ask<T: DeserializeOwned>(&mut self, step: &DoorStep) -> T {
        let line = serde_json::to_string(step).expect("a step is written as JSON");
        let steps = self.steps.as_mut().expect("the door is open");
        writeln!(steps, "{line}").expect("the step is sent");
        steps.flush().expect("the step is sent");
        let answer = self
            .answers
            .by_ref()
            .map_while(Result::ok)
            .find_map(|line| line.strip_prefix(ANSWER_MARK).map(str::to_string))
            .expect("the door answers");
        serde_json::from_str(&answer)
            .unwrap_or_else(|_| panic!("the door's answer reads as expected: {answer}"))
    }
}

/// The door closed, which ends the program.
#[cfg(test)]
impl Drop for WindowDoor {
    fn drop(&mut self) {
        self.steps = None;
        let _ = self.program.wait();
    }
}
