// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The memory one plugin's process shares with the backend, through which a span crosses (3981): the span's MIDI
//! events, its timing and, for an effect, its stereo sound going in, its stereo samples coming out, whether the
//! process plays for the sound card or an export, and two counters, the span asked for last and the span
//! finished last. It is a file mapped into both processes, with two pipes beside it in its folder: one that wakes the
//! process for a span, one that tells a waiting export the span is done.
//!
//! The backend writes a span into its slot and then counts it asked for; the process plays every span asked for in
//! turn, writes its samples into the same slot and then counts it finished. A slot is used again only once its span
//! is finished, so that neither side ever waits on the other to write: the audio callback never waits, a span the
//! process has not finished in time is silent, and one there is no slot for is not asked for.

#![expect(
    unsafe_code,
    reason = "the block is memory mapped into two processes and its pipes are opened through the system's calls, each block saying why it is sound"
)]

use std::ffi::CString;
use std::fs::{self, OpenOptions};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use llamatron_midi::{
    CHANNELS, CONTROLLER_NUMBERS, ENDING_CONTROLS, NOTE_NUMBERS, SUSTAINING_PEDALS,
};

use crate::commands::ProcessingMode;
use crate::constants::{DONE, MEMORY, PATH_WITH_ZERO, WAKE, WRONG_BLOCK_SIZE};
use crate::error::PluginHostError;

/// The most samples a span may have; the backend's spans are shorter.
pub const BLOCK_CAPACITY: usize = 1024;
/// The most MIDI events one span has room for: as many as one track can send in it, with every ending of a note that
/// earlier spans could not take, so that none is left out.
pub const MOST_SPAN_EVENTS: usize = MOST_SENT_EVENTS + MOST_LATE_ENDINGS;
/// The most MIDI events one track can send in a span, which MIDI's own numbers limit: every note number's note on and
/// note off on every channel, a stop's controllers that end a channel's notes on every channel, and one change of every
/// controller.
pub const MOST_SENT_EVENTS: usize =
    CHANNELS * (NOTE_NUMBERS * MESSAGES_A_NOTE + ENDING_CONTROLS.len()) + CONTROLLER_NUMBERS;
/// The most endings of notes sent late, each once: on every channel, every note number's note off, the controllers that
/// end its notes, and each pedal let go.
const MOST_LATE_ENDINGS: usize =
    CHANNELS * (NOTE_NUMBERS + ENDING_CONTROLS.len() + SUSTAINING_PEDALS.len());
/// A note's messages: its note on and its note off.
const MESSAGES_A_NOTE: usize = 2;
/// The spans the block has room for: those that may be asked for and not yet finished, and those finished that may still
/// be read.
pub const SLOTS: usize = 64;
/// The most bytes of a MIDI message a span carries.
pub const MIDI_BYTES: usize = 3;
/// Who may open the pipes: their owner alone.
const OWNER_ONLY: libc::mode_t = 0o600;
/// The one byte that wakes the other side.
const SIGNAL: [u8; 1] = [1];
/// Room for the bytes a reader takes off a pipe at once.
const DRAINED: usize = 64;
/// Whether the process has been told to end, as the block stores it.
const RUNNING: u32 = 0;
const ENDED: u32 = 1;

/// One MIDI message of a span: its sample within the span and its bytes, a message shorter than three left with zeros.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpanEvent {
    pub offset: u32,
    pub bytes: [u8; MIDI_BYTES],
}

/// Where in the song a span starts, which a plugin that follows the tempo reads.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpanTiming {
    /// The tempo in beats a minute.
    pub tempo: f64,
    /// The span's first sample in quarter notes from the song's start.
    pub quarter_notes: f64,
    /// The span's first sample from the song's start.
    pub sample: i64,
    /// Whether the song is playing: 1, or 0 when stopped.
    pub playing: u32,
}

/// One span's room in the block: its sound going in, for an effect, and its sound coming out.
#[repr(C)]
struct Slot {
    frames: u32,
    event_count: u32,
    timing: SpanTiming,
    events: [SpanEvent; MOST_SPAN_EVENTS],
    input_left: [f32; BLOCK_CAPACITY],
    input_right: [f32; BLOCK_CAPACITY],
    left: [f32; BLOCK_CAPACITY],
    right: [f32; BLOCK_CAPACITY],
}

/// The block's layout in memory, the same in both processes.
#[repr(C)]
struct BlockLayout {
    asked: AtomicU64,
    finished: AtomicU64,
    ended: AtomicU32,
    /// Whether the process plays for an export: OFFLINE_BLOCK, else REALTIME_BLOCK.
    mode: AtomicU32,
    /// The plugin's own delay in samples, as it last reported it.
    plugin_delay: AtomicU32,
    slots: [Slot; SLOTS],
}

/// The block's mode, as it stores it.
const REALTIME_BLOCK: u32 = 0;
const OFFLINE_BLOCK: u32 = 1;

/// A span the process is to play: its length, timing and events, and the sound an effect shapes, its two sides, each
/// as long as the span; a synth's is empty and its input silent.
#[derive(Clone, Copy)]
pub struct SpanInput<'a> {
    pub frames: usize,
    pub timing: SpanTiming,
    pub events: &'a [SpanEvent],
    pub sound: (&'a [f32], &'a [f32]),
}

/// The memory and pipes shared with one plugin's process, from either side.
pub struct SharedBlock {
    layout: *mut BlockLayout,
    wake: OwnedFd,
    done: OwnedFd,
}

// SAFETY: the block's memory is shared by design: its counters are atomics, and a slot is written by one side only
// while the counters give it to that side, so the pointer may travel to and be used from another thread.
unsafe impl Send for SharedBlock {}
// SAFETY: as for Send: every write to shared memory goes through the counters' hand-over between the two sides.
unsafe impl Sync for SharedBlock {}

impl SharedBlock {
    /// Make a new block in an empty folder of its own, for a process to open that plays in a mode.
    pub fn create(folder: &Path, mode: ProcessingMode) -> Result<SharedBlock, PluginHostError> {
        fs::create_dir_all(folder)?;
        let memory =
            OpenOptions::new().read(true).write(true).create_new(true).open(folder.join(MEMORY))?;
        memory.set_len(size_of::<BlockLayout>() as u64)?;
        for pipe in [WAKE, DONE] {
            make_pipe(&folder.join(pipe))?;
        }
        let block = SharedBlock::open(folder)?;
        let stored = match mode {
            ProcessingMode::Realtime => REALTIME_BLOCK,
            ProcessingMode::Offline => OFFLINE_BLOCK,
        };
        block.layout().mode.store(stored, Ordering::Release);
        Ok(block)
    }

    /// Whether the process plays for the sound card or for an export, as the block was made.
    pub fn mode(&self) -> ProcessingMode {
        match self.layout().mode.load(Ordering::Acquire) {
            OFFLINE_BLOCK => ProcessingMode::Offline,
            _ => ProcessingMode::Realtime,
        }
    }

    /// The plugin's own delay in samples; none before it has loaded.
    pub fn plugin_delay(&self) -> usize {
        self.layout().plugin_delay.load(Ordering::Acquire) as usize
    }

    /// The process: store the delay its plugin reports, in samples.
    pub fn set_plugin_delay(&self, delay: u32) {
        self.layout().plugin_delay.store(delay, Ordering::Release);
    }

    /// Open the block a backend made in a folder.
    pub fn open(folder: &Path) -> Result<SharedBlock, PluginHostError> {
        let memory = OpenOptions::new().read(true).write(true).open(folder.join(MEMORY))?;
        if memory.metadata()?.len() != size_of::<BlockLayout>() as u64 {
            return Err(PluginHostError::SharedMemory(String::from(WRONG_BLOCK_SIZE)));
        }
        // SAFETY: a fresh shared mapping of the whole file, whose length was just checked to be the layout's; the
        // mapping stays valid after the file is closed and until it is unmapped in drop.
        let address = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                size_of::<BlockLayout>(),
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                memory.as_raw_fd(),
                0,
            )
        };
        if address == libc::MAP_FAILED {
            return Err(PluginHostError::SharedMemory(std::io::Error::last_os_error().to_string()));
        }
        let wake = open_pipe(&folder.join(WAKE))?;
        let done = open_pipe(&folder.join(DONE))?;
        Ok(SharedBlock { layout: address.cast(), wake, done })
    }

    fn layout(&self) -> &BlockLayout {
        // SAFETY: the mapping is the layout's size and lives as long as self; its shared parts are atomics, and the
        // slots are reached only through the raw pointers below.
        unsafe { &*self.layout }
    }

    /// A slot's raw pointer, which only the side the counters give it to writes through.
    fn slot(&self, span: u64) -> *mut Slot {
        let index = (span % SLOTS as u64) as usize;
        // SAFETY: the index is inside the slots, and the pointer is derived without making a reference to them.
        unsafe { std::ptr::addr_of_mut!((*self.layout).slots).cast::<Slot>().add(index) }
    }

    /// The backend: ask for the next span after the last asked for, whichever engine asked (spans counted from 1), its
    /// events and timing written into its slot first, and wake the process; the span asked for. None where the process
    /// is so far behind that as many spans as may be are not finished, at most the block's slots, and the span is
    /// dropped.
    pub fn ask(&self, input: &SpanInput<'_>, most_unfinished: usize) -> Option<u64> {
        let layout = self.layout();
        let span = layout.asked.load(Ordering::Acquire) + 1;
        if span > self.last_finished() + most_unfinished.min(SLOTS) as u64 {
            return None;
        }
        let SpanInput { frames, timing, events, sound } = *input;
        let slot = self.slot(span);
        let count = events.len().min(MOST_SPAN_EVENTS);
        let frames = frames.min(BLOCK_CAPACITY);
        // SAFETY: the slot is not the process's: its last span is finished (checked above) and this span is not yet
        // asked for, so the backend alone touches it until the count below hands it over.
        unsafe {
            (*slot).frames = frames as u32;
            (*slot).event_count = count as u32;
            (*slot).timing = timing;
            std::ptr::copy_nonoverlapping(events.as_ptr(), (*slot).events.as_mut_ptr(), count);
            copy_side(sound.0, &mut (&mut (*slot).input_left)[..frames]);
            copy_side(sound.1, &mut (&mut (*slot).input_right)[..frames]);
        }
        layout.asked.store(span, Ordering::Release);
        signal(&self.wake);
        Some(span)
    }

    /// The span the process finished last, which is how many it has played; 0 before the first.
    pub fn last_finished(&self) -> u64 {
        self.layout().finished.load(Ordering::Acquire)
    }

    /// The backend: a span's samples, where the process has finished it.
    pub fn finished(&self, span: u64) -> Option<(&[f32], &[f32])> {
        if self.last_finished() < span {
            return None;
        }
        let slot = self.slot(span);
        // SAFETY: the span is finished, so the process no longer writes its slot, and the backend asks for no span
        // that reuses the slot until it has read these.
        unsafe {
            let frames = (*slot).frames as usize;
            Some((&(&(*slot).left)[..frames], &(&(*slot).right)[..frames]))
        }
    }

    /// The backend, exporting: wait until a span is finished, up to a deadline.
    pub fn wait_for(&self, span: u64, deadline: Duration) -> Result<(), PluginHostError> {
        while self.last_finished() < span {
            if !wait_readable(&self.done, deadline) {
                return Err(PluginHostError::Late);
            }
            drain(&self.done);
        }
        Ok(())
    }

    /// The process: wait to be woken, then the next span asked for and not yet played, if any.
    pub fn next_asked(&self) -> Option<u64> {
        let layout = self.layout();
        let next = self.last_finished() + 1;
        if layout.asked.load(Ordering::Acquire) >= next {
            return Some(next);
        }
        wait_readable(&self.wake, Duration::MAX);
        drain(&self.wake);
        None
    }

    /// The process: a span's input and its two channels to write, while it plays the span.
    #[expect(
        clippy::mut_from_ref,
        reason = "the slot is the process's alone until the span is finished"
    )]
    pub fn play(&self, span: u64) -> (SpanInput<'_>, &mut [f32], &mut [f32]) {
        let slot = self.slot(span);
        // SAFETY: the span is asked for and not finished, so the backend does not touch its slot until `finish`.
        unsafe {
            let frames = (*slot).frames as usize;
            let count = (*slot).event_count as usize;
            let input = SpanInput {
                frames,
                timing: (*slot).timing,
                events: &(&(*slot).events)[..count],
                sound: (&(&(*slot).input_left)[..frames], &(&(*slot).input_right)[..frames]),
            };
            (input, &mut (&mut (*slot).left)[..frames], &mut (&mut (*slot).right)[..frames])
        }
    }

    /// The process: count a span finished, and tell a waiting export.
    pub fn finish(&self, span: u64) {
        self.layout().finished.store(span, Ordering::Release);
        signal(&self.done);
    }

    /// Tell the process's player to end, waking it.
    pub fn end(&self) {
        self.layout().ended.store(ENDED, Ordering::Release);
        self.wake();
    }

    /// Wake the process's player where it waits for a span.
    pub fn wake(&self) {
        signal(&self.wake);
    }

    pub fn is_ended(&self) -> bool {
        self.layout().ended.load(Ordering::Acquire) != RUNNING
    }
}

impl Drop for SharedBlock {
    fn drop(&mut self) {
        // SAFETY: the mapping made in open, of the layout's size, unmapped once; nothing borrows it past self.
        unsafe {
            libc::munmap(self.layout.cast(), size_of::<BlockLayout>());
        }
    }
}

/// Copy one side of the sound going in to its room, the room's samples past the side's end silent.
fn copy_side(side: &[f32], room: &mut [f32]) {
    let given = side.len().min(room.len());
    room[..given].copy_from_slice(&side[..given]);
    room[given..].fill(0.0);
}

/// Make a named pipe only its owner may open.
fn make_pipe(path: &Path) -> Result<(), PluginHostError> {
    let name = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| PluginHostError::SharedMemory(String::from(PATH_WITH_ZERO)))?;
    // SAFETY: the name is a valid C string that outlives the call.
    if unsafe { libc::mkfifo(name.as_ptr(), OWNER_ONLY) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

/// Open a named pipe for reading and writing, which never waits for the other side to open it, and never waits to
/// write.
fn open_pipe(path: &Path) -> Result<OwnedFd, PluginHostError> {
    use std::os::unix::fs::OpenOptionsExt;

    let file =
        OpenOptions::new().read(true).write(true).custom_flags(libc::O_NONBLOCK).open(path)?;
    Ok(OwnedFd::from(file))
}

/// Write the one byte that wakes the other side; a full pipe has woken it already.
fn signal(pipe: &OwnedFd) {
    // SAFETY: one byte from a live array to an open descriptor; the pipe does not wait, and a full one is ignored.
    unsafe {
        libc::write(pipe.as_raw_fd(), SIGNAL.as_ptr().cast(), SIGNAL.len());
    }
}

/// Take every byte waiting on a pipe.
fn drain(pipe: &OwnedFd) {
    let mut bytes = [0u8; DRAINED];
    // SAFETY: reads into a live buffer of its own length from an open descriptor that does not wait.
    while unsafe { libc::read(pipe.as_raw_fd(), bytes.as_mut_ptr().cast(), bytes.len()) } > 0 {}
}

/// Wait until a pipe has a byte, up to a deadline; whether it has one.
fn wait_readable(pipe: &OwnedFd, deadline: Duration) -> bool {
    let mut watched = libc::pollfd { fd: pipe.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    let milliseconds = i32::try_from(deadline.as_millis()).unwrap_or(-1);
    // SAFETY: one live pollfd for one open descriptor; a negative time waits with no deadline.
    unsafe { libc::poll(&mut watched, 1, milliseconds) > 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(env!("CARGO_PKG_NAME")).join(name);
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_span_asked_for_crosses_to_the_process_and_its_samples_back() {
        let name = "crosses";
        let folder = folder(name);
        let backend = SharedBlock::create(&folder, ProcessingMode::Offline).unwrap();
        let process = SharedBlock::open(&folder).unwrap();
        assert_eq!(process.mode(), ProcessingMode::Offline);
        let frames = 128;
        let (offset, bytes) = (5, [0x90, 60, 100]);
        let note = SpanEvent { offset, bytes };
        let (tempo, quarter_notes, sample, playing) = (120.0, 2.0, 44_100, 1);
        let timing = SpanTiming { tempo, quarter_notes, sample, playing };
        let (left_level, right_level) = (0.5, -0.5);
        let (left_in_level, right_in_level) = (0.25, -0.25);
        let (left_in, right_in) = (vec![left_in_level; frames], vec![right_in_level; frames]);
        let deadline_seconds = 1;
        let first = 1;
        let sound = (left_in.as_slice(), right_in.as_slice());
        let asked = SpanInput { frames, timing, events: &[note], sound };
        assert_eq!(backend.ask(&asked, SLOTS), Some(first));
        let span = process.next_asked().unwrap();
        let (input, left, right) = process.play(span);
        assert_eq!((input.frames, input.timing, input.events), (frames, timing, &[note][..]));
        assert_eq!(input.sound, sound, "the sound going in crosses whole");
        left.fill(left_level);
        right.fill(right_level);
        assert!(backend.finished(span).is_none());
        process.finish(span);
        backend.wait_for(span, Duration::from_secs(deadline_seconds)).unwrap();
        let (left, right) = backend.finished(span).unwrap();
        assert_eq!((left.len(), left[0], right[frames - 1]), (frames, left_level, right_level));
    }

    #[test]
    fn a_span_is_dropped_while_as_many_as_may_be_are_not_finished() {
        let name = "full";
        let folder = folder(name);
        let backend = SharedBlock::create(&folder, ProcessingMode::Realtime).unwrap();
        let sound: (&[f32], &[f32]) = (&[], &[]);
        let input = SpanInput { frames: 1, timing: SpanTiming::default(), events: &[], sound };
        let few = 4;
        for most in [few, SLOTS] {
            while backend.ask(&input, most).is_some() {}
            assert_eq!(backend.layout().asked.load(Ordering::Acquire), most as u64);
        }
    }

    #[test]
    fn an_export_waiting_on_an_unfinished_span_stops_at_its_deadline() {
        let name = "late";
        let folder = folder(name);
        let backend = SharedBlock::create(&folder, ProcessingMode::Offline).unwrap();
        let deadline_milliseconds = 10;
        let deadline = Duration::from_millis(deadline_milliseconds);
        assert!(matches!(backend.wait_for(1, deadline), Err(PluginHostError::Late)));
    }
}
