// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The VST3 plugins: those installed on the computer, as the Plugin field lists them, found in the computer's VST3
//! folders, none loaded to list it, cached for the run and read again when a folder changes; and the processes that run
//! the current song's plugins, matched to the set after every change, one a plugin instrument, each started from the
//! state the set saves and ended once no track of the current song plays it, which frees its memory (3934, 3983).

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use llamatron_backend::audio::player;
use llamatron_backend::engine::plugin_slot::MOST_PLUGINS;
use llamatron_backend::plugin_process::{PluginLoad, PluginProcess};
use llamatron_backend::protocol::live::SoundOutput;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{
    Instrument, COMPONENT_STATE, CONTROLLER_STATE, PLUGIN_CLASS,
};
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_plugin_host::commands::{
    class_from_text, class_to_text, PluginAnswer, PluginCommand, PluginState, ProcessingMode,
};
use llamatron_plugin_host::found::PluginFinder;
use llamatron_strings::{fill, messages, named};

use crate::offline::SAMPLE_RATE;
use crate::realtime::backend::sound_output;

/// The finder of the plugins, made the first time they are asked for: of the computer's VST3 folders, or of the folders
/// a test gives.
static FINDER: Mutex<Option<PluginFinder>> = Mutex::new(None);

/// The finder, made of the computer's folders where none is yet.
fn finder() -> MutexGuard<'static, Option<PluginFinder>> {
    let mut finder = FINDER.lock().unwrap_or_else(PoisonError::into_inner);
    finder.get_or_insert_with(PluginFinder::from_computer);
    finder
}

/// The names of the plugins that may be synths, in order by name: every one but those whose moduleinfo.json says each
/// of their classes is an effect.
pub fn installed_synths() -> Vec<String> {
    let mut finder = finder();
    let Some(finder) = finder.as_mut() else { return Vec::new() };
    let synths = finder.plugins().iter().filter(|plugin| plugin.can_be_a_synth());
    synths.map(|plugin| plugin.name().to_string()).collect()
}

/// The `.vst3` folder of an installed plugin, by its name; none where none of that name is installed.
pub fn bundle_of(name: &str) -> Option<PathBuf> {
    let mut finder = finder();
    let found = finder.as_mut()?.plugins().iter().find(|plugin| plugin.name() == name);
    found.map(|plugin| plugin.bundle().to_path_buf())
}

/// Find the plugins in these folders alone from now on, in place of the computer's, as a test finds its test plugins.
#[cfg(feature = "testing")]
pub fn find_plugins_in(folders: Vec<PathBuf>) {
    *FINDER.lock().unwrap_or_else(PoisonError::into_inner) = Some(PluginFinder::new(folders));
}

/// One plugin instrument of a song: the key of the track that owns it, its name, and the slot of the engine it plays
/// in, given in the tracks' order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongPlugin {
    pub key: String,
    pub name: String,
    pub slot: usize,
}

/// The plugin instruments of a document's current song, each once however many tracks play it, in the tracks' order, at
/// most as many as the engine has slots.
pub fn song_plugins(document: &Document) -> Vec<SongPlugin> {
    let song = document.song();
    let mut plugins: Vec<SongPlugin> = Vec::new();
    for track in song.track_ids() {
        let Some(owner) = song.instrument_owner(track) else { continue };
        let Some(name) =
            song.track(owner).map(Track::own_instrument).and_then(Instrument::played_plugin)
        else {
            continue;
        };
        let key = InstrumentOwner { song: document.current_song_name(), track: owner }.key();
        if plugins.len() < MOST_PLUGINS && !plugins.iter().any(|plugin| plugin.key == key) {
            plugins.push(SongPlugin { key, name, slot: plugins.len() });
        }
    }
    plugins
}

/// The saved state the set has for an instrument's plugin.
pub fn saved_state(instrument: &Instrument) -> PluginState {
    PluginState {
        component: instrument.own(&COMPONENT_STATE).map(|block| block.to_vec()).unwrap_or_default(),
        controller: instrument
            .own(&CONTROLLER_STATE)
            .map(|block| block.to_vec())
            .unwrap_or_default(),
    }
}

/// A plugin's process started for a plugin instrument, in a mode at a rate, from the state the set saves; none where
/// the plugin is not installed or its process cannot start.
pub fn start_plugin(
    instrument: &Instrument,
    rate: f64,
    mode: ProcessingMode,
) -> Option<PluginProcess> {
    let bundle = bundle_of(&instrument.played_plugin()?)?;
    let class = instrument.own(&PLUGIN_CLASS).as_deref().and_then(class_from_text);
    let state = saved_state(instrument);
    PluginProcess::start(&PluginLoad { bundle, class, rate, mode, state }).ok()
}

/// What the plugins' processes have to say after a change: a plugin's new state for the set to save, or what the
/// status line says.
#[derive(Clone, Debug, PartialEq)]
pub enum PluginNews {
    /// The plugin picked for the instrument of a track's key loaded as a synth: its name and its class's ID as text.
    Picked {
        key: String,
        name: String,
        class: String,
    },
    /// The state of the plugin of the instrument of a track's key, by its name, after a change in its own window.
    State {
        key: String,
        name: String,
        state: PluginState,
    },
    Said(String),
}

/// One plugin's running process: the key of the track whose instrument it plays, its name, the slot it plays in, its
/// delay in samples once it has loaded, and whether it was started for a pick the set does not name yet.
struct FollowedPlugin {
    key: String,
    name: String,
    slot: usize,
    process: PluginProcess,
    delay: Option<u32>,
    is_picked: bool,
}

/// Whether a plugin's process runs on after its answers are read, or has ended, with what the status line says.
enum ProcessStatus {
    Running,
    Ended(Option<String>),
}

/// The processes of the current song's plugins, matched to the set after every change, at the rate the sound card
/// plays; the keys of the plugins whose process stopped by itself, started again only after the set changes.
pub struct PluginFollower {
    running: Vec<FollowedPlugin>,
    rate: f64,
    stopped: Vec<String>,
    revision: u64,
}

impl PluginFollower {
    /// The follower of no plugins, which loads plugins at a rate.
    pub fn new(rate: f64) -> PluginFollower {
        PluginFollower { running: Vec::new(), rate, stopped: Vec::new(), revision: 0 }
    }

    /// Load plugins at the rate the sound card plays from now on: where it is another rate, every plugin is ended and
    /// started again at this one from the state the set saves.
    pub fn use_rate(&mut self, rate: f64) {
        if rate != self.rate {
            self.rate = rate;
            self.running.retain(|running| running.is_picked);
        }
    }

    /// Start a plugin's process for a track's instrument, by the track's key, in place of its plugin, its answer waited
    /// on, without changing the set: once it loads as a synth the news says so (3951 A); what the status line says
    /// where it cannot start.
    pub fn pick(&mut self, key: &str, name: &str) -> Option<String> {
        let failed = || named(messages::MSG_PLUGIN_NOT_LOADED, &[(fill::NAME, name.into())]);
        let Some(bundle) = bundle_of(name) else { return Some(failed()) };
        let (rate, mode, state) = (self.rate, ProcessingMode::Realtime, PluginState::default());
        let load = PluginLoad { bundle, class: None, rate, mode, state };
        let Ok(process) = PluginProcess::start(&load) else { return Some(failed()) };
        self.running.retain(|running| !(running.key == key && running.is_picked));
        let (key, name) = (key.to_string(), name.to_string());
        // A picked plugin plays in no slot until the song gives it one.
        let slot = MOST_PLUGINS;
        self.running.push(FollowedPlugin {
            key,
            name,
            slot,
            process,
            delay: None,
            is_picked: true,
        });
        None
    }

    /// Whether the plugin of a track's instrument, by the track's key, is loading: picked or started, not yet loaded.
    pub fn is_loading(&self, key: &str) -> bool {
        self.running.iter().any(|running| running.key == key && running.delay.is_none())
    }

    /// Whether the plugin of a track's instrument, by the track's key, has loaded and plays.
    pub fn is_loaded(&self, key: &str) -> bool {
        self.running
            .iter()
            .any(|running| running.key == key && !running.is_picked && running.delay.is_some())
    }

    /// Open the own window of the plugin of a track's instrument, by the track's key, titled; whether one runs to open.
    pub fn open_window(&mut self, key: &str, title: &str) -> bool {
        let found = self
            .running
            .iter_mut()
            .find(|running| running.key == key && !running.is_picked && running.delay.is_some());
        let Some(running) = found else { return false };
        running.process.send(&PluginCommand::OpenWindow { title: title.to_string() }).is_ok()
    }

    /// Match the processes to a document's current song: each answer read, a plugin no longer played ended, one played
    /// and not running started, each in its slot; what the plugins have to say.
    pub fn follow(&mut self, document: &Document) -> Vec<PluginNews> {
        if document.revision() != self.revision {
            self.revision = document.revision();
            self.stopped.clear();
        }
        let wanted = song_plugins(document);
        let is_wanted = |running: &FollowedPlugin| {
            running.is_picked
                || wanted
                    .iter()
                    .any(|plugin| plugin.key == running.key && plugin.name == running.name)
        };
        self.running.retain(is_wanted);
        for plugin in wanted {
            self.start_wanted(document, plugin);
        }
        let mut news = Vec::new();
        let mut index = 0;
        while index < self.running.len() {
            match self.read_answers(index, document, &mut news) {
                ProcessStatus::Running => index += 1,
                ProcessStatus::Ended(said) => {
                    news.extend(said.map(PluginNews::Said));
                    self.running.remove(index);
                }
            }
        }
        news
    }

    /// Start a plugin the song plays where none runs for it and it did not stop by itself since the set last changed;
    /// one that runs moves to the slot the song gives it.
    fn start_wanted(&mut self, document: &Document, plugin: SongPlugin) {
        let found = self.running.iter_mut().find(|running| {
            running.key == plugin.key && running.name == plugin.name && !running.is_picked
        });
        if let Some(running) = found {
            running.slot = plugin.slot;
            return;
        }
        if self.stopped.contains(&plugin.key) {
            return;
        }
        let instrument = InstrumentOwner::of_key(&plugin.key)
            .and_then(|owner| track_instrument(document.song(), owner));
        let Some(process) =
            instrument.and_then(|held| start_plugin(held, self.rate, ProcessingMode::Realtime))
        else {
            return;
        };
        let SongPlugin { key, name, slot } = plugin;
        self.running.push(FollowedPlugin {
            key,
            name,
            slot,
            process,
            delay: None,
            is_picked: false,
        });
    }

    /// Read every answer a running plugin gave since last asked, and whether it has ended.
    fn read_answers(
        &mut self,
        index: usize,
        document: &Document,
        news: &mut Vec<PluginNews>,
    ) -> ProcessStatus {
        let running = &mut self.running[index];
        let name = running.name.clone();
        let said = |text: &str| named(text, &[(fill::NAME, name.as_str().into())]);
        while let Some(answer) = running.process.answer() {
            match answer {
                PluginAnswer::Loaded { delay, class } => {
                    running.delay = Some(delay);
                    if std::mem::take(&mut running.is_picked) {
                        let (key, name) = (running.key.clone(), running.name.clone());
                        news.push(PluginNews::Picked { key, name, class: class_to_text(&class) });
                    }
                }
                PluginAnswer::DelayChanged { delay } => running.delay = Some(delay),
                PluginAnswer::IsEffect => {
                    return ProcessStatus::Ended(Some(said(messages::MSG_PLUGIN_IS_AN_EFFECT)));
                }
                PluginAnswer::Failed { .. } => {
                    return ProcessStatus::Ended(Some(said(messages::MSG_PLUGIN_NOT_LOADED)));
                }
                PluginAnswer::State(state) => {
                    let (key, name) = (running.key.clone(), running.name.clone());
                    news.push(PluginNews::State { key, name, state });
                }
                PluginAnswer::Edited => {
                    let _ = running.process.send(&PluginCommand::SaveState);
                }
                PluginAnswer::WindowClosed => {}
            }
        }
        if !running.process.has_ended() {
            return ProcessStatus::Running;
        }
        self.stopped.push(running.key.clone());
        let track = InstrumentOwner::of_key(&running.key)
            .map(|owner| document.song().track_name(owner.track));
        let track = track.unwrap_or_default();
        let text = named(
            messages::MSG_PLUGIN_STOPPED,
            &[(fill::NAME, name.as_str().into()), (fill::TRACK, track.as_str().into())],
        );
        ProcessStatus::Ended(Some(text))
    }

    /// The plugins that have loaded and play now: each one's slot, the folder of its block and its delay in seconds.
    pub fn playing(&self) -> Vec<PlayingPlugin> {
        let playing = self.running.iter().filter(|running| running.slot < MOST_PLUGINS);
        let playing = playing.filter_map(|running| {
            let delay = f64::from(running.delay?) / self.rate;
            Some(PlayingPlugin {
                slot: running.slot,
                block: running.process.block().to_path_buf(),
                delay,
            })
        });
        playing.collect()
    }
}

impl Default for PluginFollower {
    /// The follower of no plugins, which loads them at the rate of the sound output chosen.
    fn default() -> PluginFollower {
        PluginFollower::new(output_rate())
    }
}

/// The rate the sound output chosen plays at: the export's where none is chosen or it cannot be found.
fn output_rate() -> f64 {
    let device_rate = match sound_output() {
        SoundOutput::Device(name) => player::output_rate(name.as_deref()),
        SoundOutput::Silent => None,
    };
    device_rate.unwrap_or(f64::from(SAMPLE_RATE))
}

/// A plugin that plays: the slot it plays in, the folder of the block its spans cross through, and its delay in
/// seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayingPlugin {
    pub slot: usize,
    pub block: PathBuf,
    pub delay: f64,
}

/// The instrument a track's owner key reaches in a song.
fn track_instrument<'a>(song: &'a Song, owner: InstrumentOwner<'_>) -> Option<&'a Instrument> {
    song.track(owner.track).map(Track::own_instrument)
}
