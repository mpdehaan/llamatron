// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One plugin's process: the program `llamatron-plugin-host` started beside llamatron's own program, the block its
//! spans cross through made for it, its commands sent and its answers read on a thread of their own, and its end
//! noticed; ending it frees every byte of the plugin's memory. The idea of a long deadline for a command and none for
//! a span is rust-vst3-host's (`process_isolation.rs`, MIT, Helge Sverre).

use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use llamatron_plugin_host::commands::{
    ClassId, LoadRequest, PluginAnswer, PluginCommand, PluginRole, PluginState, ProcessingMode,
};
use llamatron_plugin_host::error::PluginHostError;
use llamatron_plugin_host::shared_block::SharedBlock;

use crate::export_progress::ExportProgress;
use crate::protocol::answers::{BackendError, BackendErrorKind};

/// The program that runs one plugin, its name beside llamatron's own program.
const PROGRAM: &str = "llamatron-plugin-host";
/// How many folders above a test program the folder the programs are built in may be.
const FOLDERS_ABOVE: usize = 5;
/// The folder under the system's temporary folder where each process's block is made, one folder a process.
const BLOCKS: &str = "llamatron-plugins";
/// How long an ended process is given to leave before it is stopped, and how often that is looked at.
const ENDING: Duration = Duration::from_secs(2);
const ENDING_STEP: Duration = Duration::from_millis(10);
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

/// One running plugin process: the process, the pipe its commands go through, its answers as they come, and the
/// folder of its block.
pub struct PluginProcess {
    child: Child,
    input: BufWriter<ChildStdin>,
    answers: mpsc::Receiver<PluginAnswer>,
    block: PathBuf,
}

impl PluginProcess {
    /// Start a plugin's process and ask it to load the plugin; its first answer says whether it loaded.
    pub fn start(load: &PluginLoad) -> Result<PluginProcess, BackendError> {
        Ok(PluginProcess::started(load)?)
    }

    /// A plugin's process started, its block made and its answers read, asked to load the plugin.
    fn started(load: &PluginLoad) -> Result<PluginProcess, PluginHostError> {
        let block = std::env::temp_dir().join(BLOCKS).join(format!(
            "{}-{}",
            std::process::id(),
            STARTED.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&block);
        SharedBlock::create(&block, load.mode)?;
        let mut child =
            Command::new(program()).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe).into());
        };
        let (answered, answers) = mpsc::channel();
        std::thread::Builder::new().name(PROGRAM.to_string()).spawn(move || {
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
    pub fn has_ended(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(None))
    }

    /// The folder of the block the process's spans cross through.
    pub fn block(&self) -> &Path {
        &self.block
    }
}

impl Drop for PluginProcess {
    /// End the process, stopped where it does not leave in time, and remove its block.
    fn drop(&mut self) {
        let _ = self.send(&PluginCommand::End);
        let began = Instant::now();
        while !self.has_ended() && began.elapsed() < ENDING {
            std::thread::sleep(ENDING_STEP);
        }
        if !self.has_ended() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        let _ = std::fs::remove_dir_all(&self.block);
    }
}

/// The program that runs a plugin: beside llamatron's own program, or, for a test program, in the nearest folder above
/// its own that has it, where cargo builds the programs.
fn program() -> PathBuf {
    let own = std::env::current_exe().unwrap_or_default();
    let mut folders = own.ancestors().skip(1).take(FOLDERS_ABOVE);
    let found = folders.find(|folder| folder.join(PROGRAM).is_file());
    found.or_else(|| own.parent()).unwrap_or(Path::new("")).join(PROGRAM)
}

impl From<PluginHostError> for BackendError {
    /// The error that a plugin's process could not be started or reached, and why.
    fn from(problem: PluginHostError) -> BackendError {
        BackendError { kind: BackendErrorKind::Plugin, reason: problem.to_string() }
    }
}
