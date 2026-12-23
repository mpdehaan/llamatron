// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The helper threads that work out a block's instruments beside the audio thread, as a DAW shares its tracks among
//! its cores. They are made with the engine, never on the audio thread: one for each core the system reports but
//! one, whatever the computer. Each block, the engine puts its busy instruments on a board made at start and wakes as
//! many helpers as it has instruments to hand out, less the one it works out itself; everyone takes the next
//! instrument by one shared counter, so a helper that wakes late finds nothing left and the audio thread works out
//! whatever is not taken, and nothing drops out. One taker holds a place on the board at a time, so its lock is never
//! waited on. A helper sleeps until it is woken, with no timed sleep; each instrument touches only itself, and the
//! engine mixes them in their order, so that the sound is the same however many threads there are. The helpers end
//! with their owner, each joined.

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};

use crate::instrument::patch::{BlockOutcome, Patch};

/// The next place a taker would take between blocks: past any place, so that a helper still finishing one block takes
/// nothing of the next while the engine fills the board, until the block's start and length are set.
const CLOSED: usize = usize::MAX / 2;

/// A place on the board, holding an instrument while it is worked out.
type WorkSlot = Mutex<Option<Box<Patch>>>;

/// What the engine and its helpers share: the instruments handed out and the block they are worked out for.
struct Board {
    places: Vec<WorkSlot>,
    /// How many places hold an instrument this block, the next one to take, and how many are done.
    count: AtomicUsize,
    next: AtomicUsize,
    done: AtomicUsize,
    /// The block: its first sample and its length.
    start: AtomicI64,
    frames: AtomicUsize,
    /// Counts the blocks handed out, so that a helper woken for no new block sleeps again.
    round: AtomicU64,
    /// Whether the helpers are to end.
    quit: AtomicBool,
    /// How many times an instrument failed as it was worked out, which fails an export.
    failures: AtomicU64,
}

impl Board {
    /// A place, its lock taken even where a panic poisoned it, since what it holds is still the instrument.
    fn place(&self, at: usize) -> Option<MutexGuard<'_, Option<Box<Patch>>>> {
        let place = self.places.get(at)?;
        Some(place.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
    }

    /// Work out the instrument on a place of the board.
    fn work_on(&self, at: usize, start: i64, frames: usize) {
        let Some(mut place) = self.place(at) else {
            return;
        };
        if let Some(patch) = place.as_mut() {
            self.work_out_one(patch, start, frames);
        }
    }

    /// Work out an instrument's block, on whichever thread. One that fails (a panic) ends neither the thread nor the
    /// block: it is counted, and the engine recovers it as it does an instrument that ran away.
    fn work_out_one(&self, patch: &mut Patch, start: i64, frames: usize) {
        let worked = panic::catch_unwind(AssertUnwindSafe(|| patch.work_out(start, frames)));
        if worked.is_err() {
            patch.worked = BlockOutcome::RanAway;
            self.failures.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Take instrument after instrument from the board and work each out, until none is left.
    fn work(&self) {
        loop {
            let at = self.next.fetch_add(1, Ordering::AcqRel);
            if at >= self.count.load(Ordering::Acquire) {
                return;
            }
            // The block's start and length are read after the place is taken, never before: a helper interrupted
            // between one block's last job and the next block's opening then takes a job of the new block with the
            // new block's start, since the engine sets them before it opens the board.
            let start = self.start.load(Ordering::Acquire);
            let frames = self.frames.load(Ordering::Acquire);
            self.work_on(at, start, frames);
            self.done.fetch_add(1, Ordering::AcqRel);
        }
    }
}

/// The pool of helper threads and the board they work from.
pub(crate) struct Workers {
    board: Arc<Board>,
    helpers: Vec<JoinHandle<()>>,
}

impl Workers {
    /// A pool for an engine: a helper for each core the system reports but one, and a place for each instrument.
    pub(crate) fn new(places: usize) -> Workers {
        let cores = thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        Workers::with_helpers(places, cores.saturating_sub(1))
    }

    /// A pool of a number of helpers, none for one thread alone.
    pub(crate) fn with_helpers(places: usize, helpers: usize) -> Workers {
        let board = Arc::new(Board {
            places: (0..places).map(|_| Mutex::new(None)).collect(),
            count: AtomicUsize::new(0),
            next: AtomicUsize::new(CLOSED),
            done: AtomicUsize::new(0),
            start: AtomicI64::new(0),
            frames: AtomicUsize::new(0),
            round: AtomicU64::new(0),
            quit: AtomicBool::new(false),
            failures: AtomicU64::new(0),
        });
        let helpers = (0..helpers)
            .filter_map(|_| {
                let shared = Arc::clone(&board);
                thread::Builder::new().spawn(move || help(&shared)).ok()
            })
            .collect();
        Workers { board, helpers }
    }

    /// How many helpers there are besides the engine's own thread.
    pub(crate) fn helpers(&self) -> usize {
        self.helpers.len()
    }

    /// Work out an instrument on the engine's own thread, as a helper works out one handed out.
    pub(crate) fn work_out_one(&self, patch: &mut Patch, start: i64, frames: usize) {
        self.board.work_out_one(patch, start, frames);
    }

    /// How many times an instrument failed as it was worked out, on any thread.
    pub(crate) fn failures(&self) -> u64 {
        self.board.failures.load(Ordering::Relaxed)
    }

    /// Put an instrument on the board's next place for this block, or hand it back where every place is taken.
    pub(crate) fn hand_out(&self, patch: Box<Patch>) -> Result<(), Box<Patch>> {
        let at = self.board.count.load(Ordering::Relaxed);
        let Some(mut place) = self.board.place(at) else {
            return Err(patch);
        };
        *place = Some(patch);
        self.board.count.store(at + 1, Ordering::Relaxed);
        Ok(())
    }

    /// Work out every instrument handed out, from a sample for some frames: the helpers woken, as many as the
    /// instruments less one, the engine's own thread taking instruments too, and every instrument done on return.
    pub(crate) fn work_out(&self, start: i64, frames: usize) {
        let count = self.board.count.load(Ordering::Relaxed);
        self.board.start.store(start, Ordering::Release);
        self.board.frames.store(frames, Ordering::Release);
        self.board.done.store(0, Ordering::Release);
        self.board.next.store(0, Ordering::Release);
        self.board.count.store(count, Ordering::Release);
        self.board.round.fetch_add(1, Ordering::AcqRel);
        for helper in self.helpers.iter().take(count.saturating_sub(1)) {
            helper.thread().unpark();
        }
        self.board.work();
        // Only instruments already taken are waited for, a few microseconds at most past the engine's own share.
        while self.board.done.load(Ordering::Acquire) < count {
            std::hint::spin_loop();
        }
        self.board.next.store(CLOSED, Ordering::Release);
    }

    /// Take back the instrument on a place of the board, in the order they were handed out, the board emptied after
    /// the last.
    pub(crate) fn take_back(&self, at: usize) -> Option<Box<Patch>> {
        let patch = self.board.place(at)?.take();
        if at + 1 >= self.board.count.load(Ordering::Relaxed) {
            self.board.count.store(0, Ordering::Relaxed);
        }
        patch
    }
}

impl Drop for Workers {
    /// End every helper and wait for it, so that no thread outlives the engine.
    fn drop(&mut self) {
        self.board.quit.store(true, Ordering::Release);
        for helper in &self.helpers {
            helper.thread().unpark();
        }
        for helper in self.helpers.drain(..) {
            // A helper that panicked has nothing left to end.
            let _ = helper.join();
        }
    }
}

/// The length of the block a helper's real-time promise is made for, in seconds: 128 frames at 44.1 kHz, the
/// shortest the program asks a sound card for; a longer block only leaves a helper more room. Of it, how much a
/// helper says it may need to work, and by when it must be done.
const PROMISED_BLOCK_SECONDS: f64 = 128.0 / 44_100.0;
const PROMISED_WORK_SHARE: f64 = 0.5;
const PROMISED_DEADLINE_SHARE: f64 = 1.0;
const NANOSECONDS: f64 = 1_000_000_000.0;

/// Ask the system to run this thread as audio: on macOS, the time-constraint policy, by which the system knows the
/// thread works a share of every block and must be done within it, and so runs it promptly on a fast core, as the
/// audio thread is run. Elsewhere, such as on Linux, a helper is a plain thread, which needs no rights to make.
#[cfg(target_os = "macos")]
#[expect(
    unsafe_code,
    reason = "the thread's real-time policy is asked of the system through its own calls, each block saying why it is sound"
)]
#[expect(
    deprecated,
    reason = "libc marks the mach clock's calls deprecated in favor of another crate; they are the calls the system's own monotonic clock is read by"
)]
fn run_as_audio() {
    /// The mach structure a time-constraint policy is given in, in the clock's ticks.
    #[repr(C)]
    struct TimeConstraint {
        period: u32,
        computation: u32,
        constraint: u32,
        preemptible: i32,
    }
    /// The mach policy's flavor and its size in 32-bit words, from the system's thread_policy.h.
    const TIME_CONSTRAINT_FLAVOR: u32 = 2;
    const TIME_CONSTRAINT_WORDS: u32 = 4;
    extern "C" {
        fn thread_policy_set(thread: u32, flavor: u32, policy: *mut i32, count: u32) -> i32;
    }
    let mut timebase = libc::mach_timebase_info { numer: 0, denom: 0 };
    // SAFETY: mach_timebase_info only writes the two numbers of the struct it is given, which lives on this stack.
    unsafe { libc::mach_timebase_info(&mut timebase) };
    if timebase.numer == 0 {
        return;
    }
    let ticks = |seconds: f64| {
        (seconds * NANOSECONDS * f64::from(timebase.denom) / f64::from(timebase.numer)) as u32
    };
    let mut policy = TimeConstraint {
        period: ticks(PROMISED_BLOCK_SECONDS),
        computation: ticks(PROMISED_BLOCK_SECONDS * PROMISED_WORK_SHARE),
        constraint: ticks(PROMISED_BLOCK_SECONDS * PROMISED_DEADLINE_SHARE),
        preemptible: 1,
    };
    // SAFETY: pthread_self names the calling thread, which is alive while it calls, and pthread_mach_thread_np only
    // reads it.
    let thread = unsafe { libc::pthread_mach_thread_np(libc::pthread_self()) };
    // SAFETY: the policy is the mach structure the flavor names, four 32-bit words living on this stack for the call,
    // and the thread is this one; a refusal leaves the thread as it was, a plain thread, which the result says.
    let _ = unsafe {
        thread_policy_set(
            thread,
            TIME_CONSTRAINT_FLAVOR,
            std::ptr::addr_of_mut!(policy).cast::<i32>(),
            TIME_CONSTRAINT_WORDS,
        )
    };
}

/// Elsewhere a helper stays a plain thread.
#[cfg(not(target_os = "macos"))]
fn run_as_audio() {}

/// A helper's life: run as audio, sleep until woken, work out what the board holds for a new block, and end when
/// told.
fn help(board: &Board) {
    run_as_audio();
    let mut seen = board.round.load(Ordering::Acquire);
    loop {
        thread::park();
        if board.quit.load(Ordering::Acquire) {
            return;
        }
        let round = board.round.load(Ordering::Acquire);
        if round == seen {
            continue;
        }
        seen = round;
        board.work();
    }
}
