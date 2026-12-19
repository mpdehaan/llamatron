// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The thread that owns the one window. Work arrives on a channel and is answered; between arrivals the thread ticks
//! the window's playing at its own rate, so that the music never waits for the page nor for a timer of the
//! web engine, which slows its timers in a window nobody sees. A panic inside the work is caught here and shown in the
//! status. A recording's cue arrives here too, from a line of input.

use std::any::Any;
use std::io::BufRead;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use llamatron_ux::window::engine_request::UiEngineRequest;
use llamatron_ux::window::keyboard_keys::KeyMessage;
use llamatron_ux::window::UiWindow;

/// How often the window's playing ticks.
const TICK: Duration = Duration::from_millis(30);

/// Work for the window, run on the session thread.
type UiJob = Box<dyn FnOnce(&mut UiWindow) + Send>;

/// What carries out the engine's requests a tick makes, given once the engine runs.
type UiCarrier = Box<dyn Fn(Vec<UiEngineRequest>) + Send + Sync>;

/// The way to the session thread, and what carries out its ticks' requests.
pub struct UiSessionThread {
    jobs: Sender<UiJob>,
    carrier: Arc<OnceLock<UiCarrier>>,
}

impl UiSessionThread {
    /// The thread started, owning the window.
    pub fn start(window: UiWindow) -> UiSessionThread {
        let (jobs, arriving) = channel::<UiJob>();
        let carrier = Arc::new(OnceLock::new());
        let ticks_carrier = Arc::clone(&carrier);
        thread::spawn(move || serve(window, &arriving, &ticks_carrier));
        UiSessionThread { jobs, carrier }
    }

    /// The engine's requests a tick makes, such as quitting once a launch has ended, carried out by `carrier` from now
    /// on; until it is given, none is carried out.
    pub fn carry_out_ticks_with(
        &self,
        carrier: impl Fn(Vec<UiEngineRequest>) + Send + Sync + 'static,
    ) {
        // Given once, as the engine starts; a second is not taken.
        let _ = self.carrier.set(Box::new(carrier));
    }

    /// The window's launch cued once a line, or the end, arrives on `input`, as a recording's recorder sends a line on
    /// the program's standard input when it starts; a person running the recording by hand presses ENTER. What reads
    /// the input is given back, ended once the cue is sent.
    pub fn cue_launch_on(&self, mut input: impl BufRead + Send + 'static) -> JoinHandle<()> {
        let jobs = self.jobs.clone();
        thread::spawn(move || {
            let mut line = String::new();
            // A line, the end and an input that cannot be read all cue the launch alike.
            let _ = input.read_line(&mut line);
            let cue: UiJob = Box::new(UiWindow::cue_launch);
            // The session thread gone, the program is ending and nothing waits for the cue.
            let _ = jobs.send(cue);
        })
    }

    /// The MIDI keyboard's keys sent from now on to a thread of their own, which hands each to `play` as it arrives.
    pub fn send_keyboard_keys(&self, play: impl Fn(KeyMessage) + Send + 'static) {
        let (keys, arriving) = channel::<KeyMessage>();
        // The session thread gone, the program is ending and no key is wanted.
        let _ = self.run(move |window| window.send_keyboard_keys_to(keys));
        thread::spawn(move || arriving.iter().for_each(play));
    }

    /// Runs `work` on the window and waits for its answer. A panic inside comes back as its message, which the window
    /// then shows in its status.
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
fn serve(mut window: UiWindow, arriving: &Receiver<UiJob>, carrier: &OnceLock<UiCarrier>) {
    let mut next_tick = Instant::now() + TICK;
    loop {
        match arriving.recv_timeout(next_tick.saturating_duration_since(Instant::now())) {
            Ok(job) => job(&mut window),
            Err(RecvTimeoutError::Timeout) => {
                next_tick += TICK;
                tick(&mut window, carrier);
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// One tick of the window's playing, its requests carried out by the carrier once given. A panic inside it is shown in
/// the status, as one inside a job is.
fn tick(window: &mut UiWindow, carrier: &OnceLock<UiCarrier>) {
    match catch_unwind(AssertUnwindSafe(|| window.tick())) {
        Ok(requests) if requests.is_empty() => {}
        Ok(requests) => {
            if let Some(carry_out) = carrier.get() {
                carry_out(requests);
            }
        }
        Err(panic) => window.show_failure(panic_text(panic.as_ref())),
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
