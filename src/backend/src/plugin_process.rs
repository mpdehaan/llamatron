// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One plugin's process: the build of the program `llamatron-plugin-host` for the processor its plugin is built for,
//! started beside llamatron's own program, the block its spans cross through made for it, its commands sent and its
//! answers read on a thread of their own, and its end noticed; ending it, on a thread of its own, frees every byte of
//! the plugin's memory. The idea of a long deadline for a command and none for a span is rust-vst3-host's
//! (`process_isolation.rs`, MIT, Helge Sverre).

use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use llamatron_plugin_host::commands::{
    ClassId, LoadRequest, PluginAnswer, PluginCommand, PluginRole, PluginState, ProcessingMode,
};
use llamatron_plugin_host::constants::ENDING_DEADLINE;
use llamatron_plugin_host::error::PluginHostError;
use llamatron_plugin_host::processors::{program_for, PLUGIN_PROGRAM};
use llamatron_plugin_host::shared_block::SharedBlock;

use crate::export_progress::ExportProgress;
use crate::protocol::answers::{BackendError, BackendErrorKind};

/// How many folders above a test program the folder the programs are built in may be.
const FOLDERS_ABOVE: usize = 5;
/// The folder under the system's temporary folder where each process's block is made, one folder a process.
const BLOCKS: &str = "llamatron-plugins";
/// How often a process told to end is looked at until it has.
const ENDING_STEP: Duration = Duration::from_millis(10);
/// macOS's error for a program built for a processor it cannot run programs of (EBADARCH), as for one built for Intel
/// where Rosetta is not installed.
const WRONG_PROCESSOR: i32 = 86;
/// How often an export waiting for an answer looks whether it was cancelled.
const CANCEL_STEP: Duration = Duration::from_millis(50);

/// How long an ended process's last answers are waited for where its pipe has not closed, as where a program that the
/// plugin started still has it open.
const LAST_ANSWERS: Duration = Duration::from_millis(100);

/// The count of processes started by this program, which names each one's block.
static STARTED: AtomicU64 = AtomicU64::new(0);

/// What a plugin's process is started with: its bundle, the class to load where one is known, its role, the sample
/// rate, whether it plays live or offline, and the state it starts from.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginLoad {
    pub bundle: PathBuf,
    pub class: Option<ClassId>,
    pub role: PluginRole,
    pub rate: f64,
    pub mode: ProcessingMode,
    pub state: PluginState,
}

/// One running plugin process: the process, which the thread that ends it shares, the pipe its commands go through,
/// its answers as they come, and the folder of its block.
pub struct PluginProcess {
    child: Arc<Mutex<Child>>,
    input: BufWriter<ChildStdin>,
    answers: mpsc::Receiver<PluginAnswer>,
    block: PathBuf,
}

impl PluginProcess {
    /// Start a plugin's process and ask it to load the plugin; its first answer says whether it loaded.
    pub fn start(load: &PluginLoad) -> Result<PluginProcess, BackendError> {
        PluginProcess::start_program(&program_path(program_for(&load.bundle)), load)
    }

    /// Start a program that runs a plugin, a block made for it, and ask it to load the plugin; no block is left where
    /// it cannot start.
    fn start_program(program: &Path, load: &PluginLoad) -> Result<PluginProcess, BackendError> {
        let block = std::env::temp_dir().join(BLOCKS).join(format!(
            "{}-{}",
            std::process::id(),
            STARTED.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&block);
        let started = PluginProcess::started(program, load, block.clone());
        Ok(started.inspect_err(|_| {
            let _ = std::fs::remove_dir_all(&block);
        })?)
    }

    /// A plugin's process started, its block made in a folder and its answers read, asked to load the plugin.
    fn started(
        program: &Path,
        load: &PluginLoad,
        block: PathBuf,
    ) -> Result<PluginProcess, PluginHostError> {
        SharedBlock::create(&block, load.mode)?;
        let mut child =
            Command::new(program).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe).into());
        };
        let child = Arc::new(Mutex::new(child));
        let (answered, answers) = mpsc::channel();
        std::thread::Builder::new().name(PLUGIN_PROGRAM.to_string()).spawn(move || {
            let mut output = BufReader::new(output);
            while let Ok(answer) = PluginAnswer::read_from(&mut output) {
                if answered.send(answer).is_err() {
                    return;
                }
            }
        })?;
        let mut process = PluginProcess { child, input: BufWriter::new(input), answers, block };
        let request = LoadRequest {
            bundle: load.bundle.clone(),
            class: load.class,
            role: load.role,
            block: process.block.clone(),
            sample_rate: load.rate,
            mode: load.mode,
            state: load.state.clone(),
        };
        PluginCommand::Load(request).write_to(&mut process.input)?;
        Ok(process)
    }

    /// Send the process a command.
    pub fn send(&mut self, command: &PluginCommand) -> Result<(), BackendError> {
        Ok(command.write_to(&mut self.input)?)
    }

    /// The next answer the process gave, where one has come, never waiting while the process runs; once it has ended,
    /// its last answers are waited for, as they may still be crossing the pipe.
    pub fn answer(&mut self) -> Option<PluginAnswer> {
        if self.has_ended() {
            self.wait_for_answer(LAST_ANSWERS, &ExportProgress::default())
        } else {
            self.answers.try_recv().ok()
        }
    }

    /// The next answer the process gives an export, waiting for it up to a deadline; none where the export is cancelled
    /// first.
    pub fn wait_for_answer(
        &self,
        deadline: Duration,
        progress: &ExportProgress,
    ) -> Option<PluginAnswer> {
        let began = Instant::now();
        while !progress.is_cancelled() && began.elapsed() < deadline {
            match self.answers.recv_timeout(CANCEL_STEP) {
                Err(RecvTimeoutError::Timeout) => {}
                answered => return answered.ok(),
            }
        }
        None
    }

    /// Whether the process has ended, told to or not.
    pub fn has_ended(&self) -> bool {
        has_ended(&self.child)
    }

    /// The folder of the block the process's spans cross through.
    pub fn block(&self) -> &Path {
        &self.block
    }
}

impl Drop for PluginProcess {
    /// Tell the process to end, and leave the waiting for it to a thread, so that no one waits for a plugin that does
    /// not end at once. Where the program quits before that thread is done, the process ends by itself, since its
    /// commands have ended.
    fn drop(&mut self) {
        let _ = self.send(&PluginCommand::End);
        let (child, block) = (Arc::clone(&self.child), self.block.clone());
        let _ = std::thread::Builder::new()
            .name(PLUGIN_PROGRAM.to_string())
            .spawn(move || end_process(&child, &block));
    }
}

/// Wait for a process told to end, stopped where it does not end in time, and remove its block.
fn end_process(child: &Mutex<Child>, block: &Path) {
    let began = Instant::now();
    while !has_ended(child) && began.elapsed() < ENDING_DEADLINE {
        std::thread::sleep(ENDING_STEP);
    }
    if !has_ended(child) {
        let mut child = child.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = std::fs::remove_dir_all(block);
}

/// Whether a process has ended, told to or not.
fn has_ended(child: &Mutex<Child>) -> bool {
    let mut child = child.lock().unwrap_or_else(PoisonError::into_inner);
    !matches!(child.try_wait(), Ok(None))
}

/// A plugin program's path, by its name: beside llamatron's own program, or, for a test program, in the nearest folder
/// above its own that has it, where the programs are built.
fn program_path(name: &str) -> PathBuf {
    let own = std::env::current_exe().unwrap_or_default();
    let mut folders = own.ancestors().skip(1).take(FOLDERS_ABOVE);
    let found = folders.find(|folder| folder.join(name).is_file());
    found.or_else(|| own.parent()).unwrap_or(Path::new("")).join(name)
}

/// Whether the system refused to start a program because it cannot run programs built for its processor.
fn is_wrong_processor(problem: &PluginHostError) -> bool {
    matches!(problem, PluginHostError::Pipe(error) if error.raw_os_error() == Some(WRONG_PROCESSOR))
}

impl From<PluginHostError> for BackendError {
    /// The error that a plugin's process could not be started or reached, and why.
    fn from(problem: PluginHostError) -> BackendError {
        let kind = match is_wrong_processor(&problem) {
            true => BackendErrorKind::PluginRequiresRosetta,
            false => BackendErrorKind::Plugin,
        };
        BackendError { kind, reason: problem.to_string() }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt as _;

    use llamatron_test_plugins::{
        make_bundle, pause_loading, test_folder, ModuleInfo, TestPluginKind,
    };

    use super::*;

    /// The start of a program built for a processor that no Mac runs programs of any more: the mark of a program,
    /// its processor's number and the kind that is run, the rest of its header zero.
    const OLD_PROGRAM: [u32; 8] = [0xfeed_facf, 0x0100_0012, 0, 2, 0, 0, 0, 0];
    const SAMPLE_RATE: f64 = 44_100.0;
    /// Who may run the program made: everyone.
    const RUNNABLE: u32 = 0o755;
    /// The longest the caller may take to let go a plugin that does not end, far under the time the plugin is given.
    const AT_ONCE: Duration = Duration::from_millis(200);
    /// Time for a plugin's process to have begun to load it.
    const BEGINS_LOADING: Duration = Duration::from_millis(500);

    /// What the test synth of a folder is loaded with.
    fn synth_load(folder: &Path) -> PluginLoad {
        PluginLoad {
            bundle: make_bundle(folder, TestPluginKind::Synth, ModuleInfo::Absent),
            class: None,
            role: PluginRole::Synth,
            rate: SAMPLE_RATE,
            mode: ProcessingMode::Realtime,
            state: PluginState::default(),
        }
    }

    /// macOS refuses to start a program built for a processor it runs no programs of, as it refuses one built for
    /// Intel without Rosetta: the error says that the plugin requires Rosetta.
    #[test]
    fn a_program_the_mac_cannot_run_is_an_error_that_rosetta_is_required() {
        let folder = test_folder();
        let program = folder.join(PLUGIN_PROGRAM);
        fs::write(&program, OLD_PROGRAM.map(u32::to_le_bytes).concat()).unwrap();
        fs::set_permissions(&program, Permissions::from_mode(RUNNABLE)).unwrap();
        let refused = PluginProcess::start_program(&program, &synth_load(&folder));
        let kind = refused.err().map(|error| error.kind);
        assert_eq!(kind, Some(BackendErrorKind::PluginRequiresRosetta));
    }

    /// A plugin still loading is let go at once, and its process and block are gone soon after.
    #[test]
    fn a_plugin_still_loading_is_let_go_at_once_and_its_process_is_then_stopped() {
        let folder = test_folder();
        let load = synth_load(&folder);
        pause_loading(&folder);
        let process = PluginProcess::start(&load).unwrap();
        let (child, block) = (Arc::clone(&process.child), process.block.clone());
        std::thread::sleep(BEGINS_LOADING);
        let began = Instant::now();
        drop(process);
        assert!(began.elapsed() < AT_ONCE, "let go after {:?}", began.elapsed());
        while !has_ended(&child) || block.exists() {
            assert!(began.elapsed() < ENDING_DEADLINE * 2, "its process or its block is left");
            std::thread::sleep(ENDING_STEP);
        }
    }
}
