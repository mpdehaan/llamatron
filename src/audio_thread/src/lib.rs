// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asks the system to run a thread that works out sound as it runs the sound card's own thread.

/// The length of the block a thread's real-time promise is made for, in seconds: 128 frames at 44.1 kHz, the shortest
/// the program asks a sound card for; a longer block only leaves a thread more room. Of it, how much a thread says it may
/// need to work, and by when it must be done.
#[cfg(target_os = "macos")]
const PROMISED_BLOCK_SECONDS: f64 = 128.0 / 44_100.0;
#[cfg(target_os = "macos")]
const PROMISED_WORK_SHARE: f64 = 0.5;
#[cfg(target_os = "macos")]
const PROMISED_DEADLINE_SHARE: f64 = 1.0;
#[cfg(target_os = "macos")]
const NANOSECONDS: f64 = 1_000_000_000.0;

/// Whether the system runs a thread as audio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadPriority {
    Audio,
    Plain,
}

/// Ask the system to run this thread as audio: on macOS, the time-constraint policy, by which the system knows the
/// thread works a share of every block and must be done within it, and so runs it promptly on a fast core, as the
/// audio thread is run. Elsewhere, such as on Linux, it stays a plain thread, which needs no rights to make. How the
/// system runs it now.
#[cfg(target_os = "macos")]
#[expect(
    unsafe_code,
    reason = "the thread's real-time policy is asked of the system through its own calls, each block saying why it is sound"
)]
#[expect(
    deprecated,
    reason = "libc marks the mach clock's calls deprecated in favor of another crate; they are the calls the system's own monotonic clock is read by"
)]
pub fn run_as_audio() -> ThreadPriority {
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
        return ThreadPriority::Plain;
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
    let refusal = unsafe {
        thread_policy_set(
            thread,
            TIME_CONSTRAINT_FLAVOR,
            std::ptr::addr_of_mut!(policy).cast::<i32>(),
            TIME_CONSTRAINT_WORDS,
        )
    };
    match refusal {
        0 => ThreadPriority::Audio,
        _ => ThreadPriority::Plain,
    }
}

/// Elsewhere a thread stays a plain one.
#[cfg(not(target_os = "macos"))]
pub fn run_as_audio() -> ThreadPriority {
    ThreadPriority::Plain
}

#[cfg(test)]
#[cfg(target_os = "macos")]
mod tests {
    use super::*;

    /// The system runs a thread as audio where it is asked to.
    #[test]
    fn a_thread_that_asks_is_run_as_audio() {
        let asked = std::thread::spawn(run_as_audio).join();
        assert!(asked.is_ok_and(|priority| priority == ThreadPriority::Audio));
    }
}
