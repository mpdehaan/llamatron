// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The work of the program `llamatron-plugin-host`: it reads the backend's commands, loads one plugin, plays the spans
//! the backend asks for on a thread of its own, and answers.

mod constants;
mod edited_parameters;
mod host_interfaces;
mod module;
mod plugin;
mod processing;
mod window;

use std::fs;
use std::io::{self, Write};
use std::process::{self, ExitCode};
use std::sync::mpsc::{self, Sender, TryRecvError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use llamatron_audio_thread::run_as_audio;
use llamatron_plugin_host::commands::{LoadRequest, PluginAnswer, PluginCommand, PluginState};
use llamatron_plugin_host::constants::ENDING_DEADLINE;
use llamatron_plugin_host::error::PluginHostError;
use llamatron_plugin_host::shared_block::SharedBlock;
use objc2::MainThreadMarker;
use vst3::Steinberg::Vst::BusDirections_;

use self::edited_parameters::EditedParameters;
use self::host_interfaces::ComponentHandler;
use self::module::PluginModule;
use self::plugin::{HostedPlugin, ProcessingSetup};
use self::processing::SpanPlayer;
use self::window::{pump_events, start_application, PluginWindow};

/// What the program ends with where its plugin did not let it end in time.
const ENDED_LATE: i32 = 1;

/// Why a plugin could not be hosted.
#[derive(Debug, thiserror::Error)]
pub(crate) enum HostingError {
    #[error("the folder is not a plugin's bundle")]
    NoBundle,
    #[error("the bundle has no plugin factory")]
    NoFactory,
    #[error("every class of the bundle is an effect")]
    IsEffect,
    #[error("every class of the bundle is a synth")]
    IsSynth,
    #[error("the plugin could not be made or set up")]
    NotMade,
    #[error("the plugin has no window this host can show")]
    NoWindow,
    #[error(transparent)]
    Block(#[from] PluginHostError),
}

/// What the main loop is told: a command from the backend, the end of the commands, or the plugin's own news.
pub(crate) enum HostNews {
    Command(PluginCommand),
    CommandsEnded,
    DelayChanged,
    Edited,
}

/// A plugin loaded and playing: its player's thread, the edits in its window that the player tells it of, the block it
/// plays from, the plugin and its bundle, ended in that order.
struct RunningPlugin {
    player: Option<JoinHandle<()>>,
    edits: Arc<EditedParameters>,
    block: Arc<SharedBlock>,
    plugin: HostedPlugin,
    _module: PluginModule,
}

impl RunningPlugin {
    /// Load the plugin a request names and start playing the spans its block asks for.
    fn start(request: &LoadRequest, news: Sender<HostNews>) -> Result<RunningPlugin, HostingError> {
        let module = PluginModule::open(&request.bundle)?;
        let setup = ProcessingSetup {
            sample_rate: request.sample_rate,
            mode: request.mode,
            role: request.role,
        };
        let edits = Arc::new(EditedParameters::new());
        let handler = ComponentHandler::new(news, Arc::clone(&edits));
        let plugin = HostedPlugin::create(&module, request.class, handler, setup)?;
        let block = Arc::new(SharedBlock::open(&request.block)?);
        let buses = (
            plugin.bus_channels(BusDirections_::kInput),
            plugin.bus_channels(BusDirections_::kOutput),
        );
        let mut player = SpanPlayer::new(
            plugin.processor().clone(),
            plugin.controller(),
            &buses,
            (request.sample_rate, request.mode),
        );
        let (played, told) = (Arc::clone(&block), Arc::clone(&edits));
        let player = thread::spawn(move || play_every_span_asked(&played, &told, &mut player));
        Ok(RunningPlugin { player: Some(player), edits, block, plugin, _module: module })
    }

    /// The plugin's saved state, every edit in its window told to its sound engine first, whose state it is.
    fn state(&self) -> PluginState {
        self.edits.wait_until_told(|| self.block.wake());
        self.plugin.state()
    }

    /// Give the plugin back its saved state, no edit made before it told after it.
    fn restore(&self, state: &PluginState) {
        self.edits.wait_until_told(|| self.block.wake());
        self.plugin.restore(state);
    }

    /// The plugin's delay in samples as it reports it now, stored in the block too.
    fn update_delay(&self) -> u32 {
        let delay = self.plugin.delay();
        self.block.set_plugin_delay(delay);
        delay
    }
}

impl Drop for RunningPlugin {
    fn drop(&mut self) {
        self.block.end();
        if let Some(player) = self.player.take() {
            let _ = player.join();
        }
    }
}

/// Play each span the block asks for, in turn, until it is ended, on a thread the system runs as audio, telling the
/// plugin of the edits in its window with each, and between them where that is asked.
fn play_every_span_asked(block: &SharedBlock, edits: &EditedParameters, player: &mut SpanPlayer) {
    run_as_audio();
    while !block.is_ended() {
        if let Some(span) = block.next_asked() {
            let (input, left, right) = block.play(span);
            player.play(&input, edits, (left, right));
            block.finish(span);
        } else if edits.take_telling_asked() {
            player.tell_edits(edits);
        }
    }
}

/// Whether the main loop goes on after a piece of news.
#[derive(PartialEq, Eq)]
enum Next {
    Continue,
    End,
}

/// The process's main thread: the plugin running, its window where open, and the backend's end of the answers.
struct Host {
    main_thread: MainThreadMarker,
    news: Sender<HostNews>,
    output: io::Stdout,
    window: Option<PluginWindow>,
    running: Option<RunningPlugin>,
}

impl Host {
    /// Do one piece of news, answering the backend where it asks for an answer.
    fn handle(&mut self, news: HostNews) -> Next {
        let answer = match news {
            HostNews::Command(PluginCommand::Load(request)) => return self.load(&request),
            HostNews::Command(PluginCommand::End) | HostNews::CommandsEnded => return Next::End,
            HostNews::Command(PluginCommand::OpenWindow { title }) => self.open_window(&title),
            HostNews::Command(PluginCommand::SaveState) => {
                self.running.as_ref().map(|running| PluginAnswer::State(running.state()))
            }
            HostNews::Command(PluginCommand::RestoreState(state)) => {
                if let Some(running) = &self.running {
                    running.restore(&state);
                }
                None
            }
            HostNews::DelayChanged => self
                .running
                .as_ref()
                .map(|running| PluginAnswer::DelayChanged { delay: running.update_delay() }),
            HostNews::Edited => Some(PluginAnswer::Edited),
        };
        if let Some(answer) = answer {
            send(&mut self.output, &answer);
        }
        Next::Continue
    }

    /// Load the plugin, answering how it went; a plugin that cannot play in the role asked for ends the process.
    fn load(&mut self, request: &LoadRequest) -> Next {
        match RunningPlugin::start(request, self.news.clone()) {
            Ok(started) => {
                if request.state != PluginState::default() {
                    started.restore(&request.state);
                }
                let (class, delay) = (started.plugin.class(), started.update_delay());
                let loaded = PluginAnswer::Loaded { class, delay };
                self.running = Some(started);
                send(&mut self.output, &loaded);
                Next::Continue
            }
            Err(HostingError::IsEffect) => {
                send(&mut self.output, &PluginAnswer::IsEffect);
                Next::End
            }
            Err(HostingError::IsSynth) => {
                send(&mut self.output, &PluginAnswer::IsSynth);
                Next::End
            }
            Err(error) => {
                send(&mut self.output, &PluginAnswer::Failed { reason: error.to_string() });
                Next::End
            }
        }
    }

    /// Open the plugin's own window, or bring it in front where it is open; an answer only where it cannot open.
    fn open_window(&mut self, title: &str) -> Option<PluginAnswer> {
        if let Some(window) = &self.window {
            window.bring_to_front(self.main_thread);
            return None;
        }
        let controller = self.running.as_ref()?.plugin.controller()?;
        match PluginWindow::open(controller, title, self.main_thread) {
            Ok(window) => {
                self.window = Some(window);
                None
            }
            Err(_) => Some(PluginAnswer::WindowClosed),
        }
    }

    /// Close the editor of a window the person closed, and say so.
    fn notice_closed_window(&mut self) {
        if self.window.as_ref().is_some_and(PluginWindow::is_closed) {
            self.window = None;
            send(&mut self.output, &PluginAnswer::WindowClosed);
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.window = None;
        self.running = None;
    }
}

/// Run the program: read commands until told to end or the backend goes, between them giving the plugin's window
/// and the plugin's own timers the main thread; whether it ended as asked.
pub(crate) fn run() -> ExitCode {
    let Some(main_thread) = MainThreadMarker::new() else {
        return ExitCode::FAILURE;
    };
    let application = start_application(main_thread);
    let (news, received) = mpsc::channel();
    let commands = news.clone();
    thread::spawn(move || read_commands(&commands));
    let mut host = Host { main_thread, news, output: io::stdout(), window: None, running: None };
    loop {
        match received.try_recv() {
            Ok(news) => {
                if host.handle(news) == Next::End {
                    break;
                }
                continue;
            }
            Err(TryRecvError::Disconnected) => break,
            Err(TryRecvError::Empty) => {}
        }
        host.notice_closed_window();
        pump_events(&application);
    }
    ExitCode::SUCCESS
}

/// Send each command read from the standard input on to the main loop. Once they end, as when the backend has gone, the
/// block's folder is removed and the main loop is told, and the process ends even where the plugin does not let the
/// main loop go on.
#[expect(
    clippy::exit,
    reason = "a plugin that does not return leaves no other way out of its process"
)]
fn read_commands(news: &Sender<HostNews>) {
    let mut input = io::stdin().lock();
    let mut block = None;
    while let Ok(command) = PluginCommand::read_from(&mut input) {
        if let PluginCommand::Load(request) = &command {
            block = Some(request.block.clone());
        }
        if news.send(HostNews::Command(command)).is_err() {
            return;
        }
    }
    if let Some(block) = block {
        let _ = fs::remove_dir_all(block);
    }
    let _ = news.send(HostNews::CommandsEnded);
    thread::sleep(ENDING_DEADLINE);
    process::exit(ENDED_LATE);
}

/// Send an answer to the backend; a backend that has gone hears nothing.
fn send(output: &mut impl Write, answer: &PluginAnswer) {
    let _ = answer.write_to(output);
}
