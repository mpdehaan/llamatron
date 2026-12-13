// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The thread that owns the one window. Work arrives on a channel and is answered; between arrivals the thread ticks
//! the window's playing at the tracker's own rate, so that the music never waits for the page nor for a timer of the
//! web engine, which slows its timers in a window nobody sees. A panic inside the work is caught here and shown in the
//! info bar.

use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use llamatron_ux::window::UiWindow;

/// The tracker's own tick (`TICK` in `src/tracker/src/main/terminal.rs`).
const TICK: Duration = Duration::from_millis(30);

/// Work for the window, run on the session thread.
type UiJob = Box<dyn FnOnce(&mut UiWindow) + Send>;

/// The way to the session thread.
pub struct UiSessionThread {
    jobs: Sender<UiJob>,
}

impl UiSessionThread {
    /// The thread started, owning the window.
    pub fn start(window: UiWindow) -> UiSessionThread {
        let (jobs, arriving) = channel::<UiJob>();
        thread::spawn(move || serve(window, &arriving));
        UiSessionThread { jobs }
    }

    /// Runs `work` on the window and waits for its answer. A panic inside comes back as its message, which the window
    /// then shows in its info bar.
    pub fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut UiWindow) -> T + Send + 'static,
    ) -> Result<T, String> {
        let (answer, answered) = channel();
        let job: UiJob = Box::new(move |window| {
            let outcome = catch_unwind(AssertUnwindSafe(|| work(window))).map_err(|panic| {
                let text = panic_text(panic.as_ref());
                window.show_failure(text.clone());
                text
            });
            let _ = answer.send(outcome);
        });
        self.jobs.send(job).map_err(|error| error.to_string())?;
        answered.recv().map_err(|error| error.to_string())?
    }
}

/// The thread's loop: each job as it arrives, and a tick between that keeps what plays ahead, until the program ends.
/// A panic inside a tick is shown in the info bar, as one inside a job is.
fn serve(mut window: UiWindow, arriving: &Receiver<UiJob>) {
    let mut next_tick = Instant::now() + TICK;
    loop {
        match arriving.recv_timeout(next_tick.saturating_duration_since(Instant::now())) {
            Ok(job) => job(&mut window),
            Err(RecvTimeoutError::Timeout) => {
                next_tick += TICK;
                if let Err(panic) = catch_unwind(AssertUnwindSafe(|| window.tick())) {
                    window.show_failure(panic_text(panic.as_ref()));
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// A panic's own message.
fn panic_text(panic: &(dyn Any + Send)) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|text| (*text).to_string())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_default()
}
