// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The VST3 plugins: those installed on the computer, as the Plugin field lists them, found in the computer's VST3
//! folders, none loaded to list it, cached for the run and read again when a folder changes; and the processes that run
//! the current song's plugins, matched to the set after every change, one a plugin instrument and one a plugin
//! effect's block, each started from the state the set saves and ended once the current song no longer plays it, which
//! frees its memory (3934, 3983).

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use llamatron_backend::audio::player;
use llamatron_backend::engine::plugin_slot::MOST_PLUGINS;
use llamatron_backend::plugin_process::{PluginLoad, PluginProcess};
use llamatron_backend::protocol::answers::{BackendError, BackendErrorKind};
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::bytes::BytesKind;
use llamatron_core::editing::setting::Setting;
use llamatron_document::Document;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::{
    Instrument, COMPONENT_STATE, CONTROLLER_STATE, PLUGIN_CLASS,
};
use llamatron_model::objects::plugin_effects::{
    song_plugin_effects, track_plugin_effects, PluginEffectPlace,
};
use llamatron_model::objects::plugin_places::PluginPlace;
use llamatron_model::objects::track::Track;
use llamatron_plugin_host::commands::{
    class_from_text, class_to_text, PluginAnswer, PluginCommand, PluginRole, PluginState,
    ProcessingMode,
};
use llamatron_plugin_host::found::PluginFinder;
use llamatron_strings::{fill, messages, named};
use llamatron_synthesis::plugins::{list_plugins_with, PluginListers};

use crate::offline::SAMPLE_RATE;
use crate::realtime::sound_output::{find_sound_output, to_sound_output};

/// How long a song's start and an export wait for a plugin to load before they go on without it.
pub(crate) const PLUGIN_LOAD_DEADLINE: Duration = Duration::from_secs(30);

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

/// The names of the plugins that may be effects, in order by name: every one but those whose moduleinfo.json says one
/// of their classes is a synth.
pub fn installed_effects() -> Vec<String> {
    let mut finder = finder();
    let Some(finder) = finder.as_mut() else { return Vec::new() };
    let effects = finder.plugins().iter().filter(|plugin| plugin.can_be_an_effect());
    effects.map(|plugin| plugin.name().to_string()).collect()
}

/// Have every Plugin field offer the plugins installed from now on, as the program's start does.
pub fn offer_installed_plugins() {
    list_plugins_with(PluginListers { synths: installed_synths, effects: installed_effects });
}

/// The `.vst3` folder of an installed plugin, by its name; none where none of that name is installed.
pub fn bundle_of(name: &str) -> Option<PathBuf> {
    let mut finder = finder();
    let found = finder.as_mut()?.plugins().iter().find(|plugin| plugin.name() == name);
    found.map(|plugin| plugin.bundle().to_path_buf())
}

/// The finder's use by a test that finds plugins in folders of its own: one such test at a time, since tests run as
/// threads of one program share the finder.
#[cfg(feature = "testing")]
static FINDER_USE: Mutex<()> = Mutex::new(());

#[cfg(feature = "testing")]
std::thread_local! {
    /// The calling thread's use of the finder, from its first finding of plugins until the thread ends, as a test's
    /// thread ends with the test.
    static THREAD_FINDER_USE: std::cell::OnceCell<MutexGuard<'static, ()>> = const { std::cell::OnceCell::new() };
}

/// Find the plugins in these folders alone from now on, in place of the computer's, as a test finds its test plugins;
/// the calling thread uses the finder alone until it ends, another thread that finds plugins waiting until then.
#[cfg(feature = "testing")]
pub fn find_plugins_in(folders: Vec<PathBuf>) {
    THREAD_FINDER_USE.with(|finder_use| {
        finder_use.get_or_init(|| FINDER_USE.lock().unwrap_or_else(PoisonError::into_inner));
    });
    *FINDER.lock().unwrap_or_else(PoisonError::into_inner) = Some(PluginFinder::new(folders));
}

/// One plugin of a song: its place, by which its process is found, its name, and the slot of the engine a synth plays
/// in, given in the tracks' order; an effect plays in no slot (MOST_PLUGINS), its sound crossing through its effect
/// chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongPlugin {
    pub place: PluginPlace,
    pub name: String,
    pub slot: usize,
}

/// A plugin that is loading: its place, and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadingPlugin {
    pub place: PluginPlace,
    pub name: String,
}

/// The role in which a place plays its plugin.
fn role_of(place: PluginPlace) -> PluginRole {
    match place {
        PluginPlace::Synth { .. } => PluginRole::Synth,
        PluginPlace::Effect { .. } => PluginRole::Effect,
    }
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
        let place = PluginPlace::Synth { song: song.id(), track: owner };
        if plugins.len() < MOST_PLUGINS && !plugins.iter().any(|plugin| plugin.place == place) {
            let slot = plugins.len();
            plugins.push(SongPlugin { place, name, slot });
        }
    }
    plugins
}

/// The plugin effects of a document's current song with a plugin chosen, in the order `song_plugin_effects` gives.
pub fn song_effects(document: &Document) -> Vec<SongPlugin> {
    let (setlist, song) = (document.setlist(), document.current_song_name());
    let chosen = song_plugin_effects(setlist, song).into_iter().filter_map(|block| {
        let name = block.plugin(setlist, song)?;
        Some(SongPlugin { place: block.plugin_place(setlist, song)?, name, slot: MOST_PLUGINS })
    });
    chosen.collect()
}

/// Why a plugin's process was not started: the plugin is not installed, or its place has gone; it is built for Intel
/// and the Mac has no Rosetta; or its process cannot start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginStartError {
    NotInstalled,
    RequiresRosetta,
    NotStarted,
}

impl PluginStartError {
    /// What the status line says of a plugin, by its name, that was not started.
    fn message(self, name: &str) -> String {
        let text = match self {
            PluginStartError::RequiresRosetta => messages::MSG_PLUGIN_REQUIRES_ROSETTA,
            PluginStartError::NotInstalled | PluginStartError::NotStarted => {
                messages::MSG_PLUGIN_NOT_LOADED
            }
        };
        named(text, &[(fill::NAME, name.into())])
    }
}

impl From<BackendError> for PluginStartError {
    /// Why the backend started no process for a plugin installed.
    fn from(error: BackendError) -> PluginStartError {
        match error.kind {
            BackendErrorKind::PluginRequiresRosetta => PluginStartError::RequiresRosetta,
            _ => PluginStartError::NotStarted,
        }
    }
}

/// A song's plugin's process started in its role, in a mode at a rate, from the class and the state the document saves
/// for its place; why it was not started where it cannot be.
pub fn start_song_plugin(
    document: &Document,
    plugin: &SongPlugin,
    rate: f64,
    mode: ProcessingMode,
) -> Result<PluginProcess, PluginStartError> {
    let (place, setlist) = (plugin.place, document.setlist());
    let chosen = (plugin.name.as_str(), role_of(place));
    let gone = PluginStartError::NotInstalled;
    match place {
        PluginPlace::Synth { .. } => {
            start_plugin(place.instrument(setlist).ok_or(gone)?, chosen, rate, mode)
        }
        PluginPlace::Effect { .. } => {
            start_plugin(&place.effect_settings(setlist).ok_or(gone)?, chosen, rate, mode)
        }
    }
}

/// The saved state the set has for a plugin's place.
pub fn saved_state(place: &impl HasSettings) -> PluginState {
    let block = |state: &'static Setting<BytesKind>| {
        place.own(state).map(|block| block.to_vec()).unwrap_or_default()
    };
    PluginState { component: block(&COMPONENT_STATE), controller: block(&CONTROLLER_STATE) }
}

/// A plugin's process started for a plugin's place in a role, by the plugin's name, in a mode at a rate, from the
/// class and the state the set saves; why it was not started where it cannot be.
fn start_plugin(
    place: &impl HasSettings,
    (name, role): (&str, PluginRole),
    rate: f64,
    mode: ProcessingMode,
) -> Result<PluginProcess, PluginStartError> {
    let bundle = bundle_of(name).ok_or(PluginStartError::NotInstalled)?;
    let class = place.own(&PLUGIN_CLASS).as_deref().and_then(class_from_text);
    let state = saved_state(place);
    Ok(PluginProcess::start(&PluginLoad { bundle, class, role, rate, mode, state })?)
}

/// What the plugins' processes have to say after a change: a plugin's new state for the set to save, or what the
/// status line says.
#[derive(Clone, Debug, PartialEq)]
pub enum PluginNews {
    /// The plugin picked for a place loaded in its role: its name and its class's ID as text.
    Picked {
        place: PluginPlace,
        name: String,
        class: String,
    },
    /// The state of the plugin of a place, by its name, after a change in its own window.
    State {
        place: PluginPlace,
        name: String,
        state: PluginState,
    },
    Said(String),
}

/// One plugin's process: its place, its name, the slot a synth plays in, when it was started, how far it has come, and
/// whether it was started for a pick the set does not name yet.
struct FollowedPlugin {
    place: PluginPlace,
    name: String,
    slot: usize,
    process: PluginProcess,
    started: Instant,
    progress: PluginProgress,
    is_picked: bool,
}

/// How far a plugin's process has come: loading; loaded, with its delay in samples; or stopped by itself, with the
/// delay it had where it had loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PluginProgress {
    Loading,
    Loaded(u32),
    Stopped(Option<u32>),
}

impl PluginProgress {
    /// The delay in samples of a plugin whose block is played: one loaded, or one that had loaded before its process
    /// stopped, whose block no one finishes now, which silences what it plays (acceptance test 12).
    fn played_delay(self) -> Option<u32> {
        match self {
            PluginProgress::Loaded(delay) => Some(delay),
            PluginProgress::Stopped(delay) => delay,
            PluginProgress::Loading => None,
        }
    }
}

/// Whether a plugin's process runs on after its answers are read, was of a pick that cannot be used and is let go, or
/// has stopped and is not deleted until the set changes, with what the status line says.
enum ProcessStatus {
    Running,
    Refused(String),
    Stopped(String),
}

/// The processes of the current song's plugins, matched to the set after every change, at the rate the sound card
/// plays; a plugin whose process stopped by itself, or cannot start, is started again only after the set changes.
pub struct PluginFollower {
    running: Vec<FollowedPlugin>,
    /// The places whose plugin, by its name, cannot start.
    not_started: Vec<(PluginPlace, String)>,
    rate: f64,
    revision: u64,
}

impl PluginFollower {
    /// The follower of no plugins, which loads plugins at a rate.
    pub fn new(rate: f64) -> PluginFollower {
        PluginFollower { running: Vec::new(), not_started: Vec::new(), rate, revision: 0 }
    }

    /// Load plugins at the rate that the sound output chosen now plays, as `use_rate` does.
    pub(crate) fn use_output_rate(&mut self) {
        self.use_rate(output_rate());
    }

    /// Load plugins at the rate the sound card plays from now on: where it is another rate, every plugin is ended and
    /// started again at this one from the state the set saves.
    pub fn use_rate(&mut self, rate: f64) {
        if rate != self.rate {
            self.rate = rate;
            self.running.retain(|running| running.is_picked);
        }
    }

    /// Start a plugin's process for a place, in the place's role, in place of its plugin, its answer waited on,
    /// without changing the set: once it loads in that role the news says so (3951 A); what the status line says
    /// where it cannot start. It replaces another picked there that has not loaded yet; the same one picked again
    /// goes on loading.
    pub fn pick(&mut self, place: PluginPlace, name: &str) -> Option<String> {
        let is_loading_it = |running: &FollowedPlugin| {
            running.is_pick_for(place) && running.name == name && !running.has_stopped()
        };
        if self.running.iter().any(is_loading_it) {
            return None;
        }
        self.cancel_pick(place);
        let process = match self.start_picked(place, name) {
            Ok(process) => process,
            Err(error) => return Some(error.message(name)),
        };
        // A picked plugin plays in no slot until the song gives it one.
        let slot = MOST_PLUGINS;
        self.running.push(FollowedPlugin {
            place,
            name: name.to_string(),
            slot,
            process,
            started: Instant::now(),
            progress: PluginProgress::Loading,
            is_picked: true,
        });
        None
    }

    /// The process of a plugin picked for a place started in the place's role, from no saved state.
    fn start_picked(
        &self,
        place: PluginPlace,
        name: &str,
    ) -> Result<PluginProcess, PluginStartError> {
        let bundle = bundle_of(name).ok_or(PluginStartError::NotInstalled)?;
        let (rate, mode, state) = (self.rate, ProcessingMode::Realtime, PluginState::default());
        let load = PluginLoad { bundle, class: None, role: role_of(place), rate, mode, state };
        Ok(PluginProcess::start(&load)?)
    }

    /// End the process of the plugin picked for a place that has not loaded yet; nothing where none loads for a pick.
    pub fn cancel_pick(&mut self, place: PluginPlace) {
        self.running.retain(|running| !running.is_pick_for(place));
    }

    /// The plugins that are loading, picked or started and not yet loaded, a place's pick after the plugin that the set
    /// names there.
    pub fn loading(&self) -> Vec<LoadingPlugin> {
        let is_loading = |running: &&FollowedPlugin| running.progress == PluginProgress::Loading;
        let plugins = self.running.iter().filter(is_loading);
        let mut loading: Vec<&FollowedPlugin> = plugins.collect();
        loading.sort_by_key(|running| running.is_picked);
        loading
            .into_iter()
            .map(|running| LoadingPlugin { place: running.place, name: running.name.clone() })
            .collect()
    }

    /// Whether a plugin is loading, or a change of the document not followed yet may start one.
    pub fn is_waiting(&self, document: &Document) -> bool {
        let has_plugins =
            || !song_plugins(document).is_empty() || !song_effects(document).is_empty();
        !self.loading().is_empty() || (document.revision() != self.revision && has_plugins())
    }

    /// Whether a plugin that the song plays is loading at a moment, so that the song waits for it to start: not one that
    /// has not answered by `PLUGIN_LOAD_DEADLINE`, nor one picked, whose place plays what it had until then.
    pub fn is_song_loading(&self, now: Instant) -> bool {
        self.running.iter().any(|running| {
            let is_late = now.saturating_duration_since(running.started) >= PLUGIN_LOAD_DEADLINE;
            running.progress == PluginProgress::Loading && !running.is_picked && !is_late
        })
    }

    /// The folder of the block of each plugin that runs, a pick that has not loaded among them, for a test of what
    /// plays and of what is unloaded.
    #[cfg(feature = "testing")]
    pub(crate) fn blocks(&self) -> Vec<PathBuf> {
        self.running.iter().map(|running| running.process.block().to_path_buf()).collect()
    }

    /// Whether the plugin of a place has loaded and plays.
    pub fn is_loaded(&self, place: PluginPlace) -> bool {
        self.running.iter().any(|running| running.place == place && running.is_loaded())
    }

    /// Open the own window of the plugin of a place, titled; whether one runs to open.
    pub fn open_window(&mut self, place: PluginPlace, title: &str) -> bool {
        let found =
            self.running.iter_mut().find(|running| running.place == place && running.is_loaded());
        let Some(running) = found else { return false };
        running.process.send(&PluginCommand::OpenWindow { title: title.to_string() }).is_ok()
    }

    /// Match the processes to a document's current song: each answer read, a plugin no longer played ended, one played
    /// and not running started, each in its slot; what the plugins have to say.
    pub fn follow(&mut self, document: &Document) -> Vec<PluginNews> {
        if document.revision() != self.revision {
            self.revision = document.revision();
            self.running.retain(|running| !running.has_stopped());
            self.not_started.clear();
        }
        let mut wanted = song_plugins(document);
        wanted.extend(song_effects(document));
        let is_wanted = |running: &FollowedPlugin| {
            running.is_picked
                || wanted
                    .iter()
                    .any(|plugin| plugin.place == running.place && plugin.name == running.name)
        };
        self.running.retain(is_wanted);
        let mut news = Vec::new();
        for plugin in wanted {
            news.extend(self.start_wanted(document, plugin).map(PluginNews::Said));
        }
        let mut index = 0;
        while index < self.running.len() {
            match self.read_answers(index, document, &mut news) {
                ProcessStatus::Running => index += 1,
                ProcessStatus::Refused(said) => {
                    news.push(PluginNews::Said(said));
                    self.running.remove(index);
                }
                ProcessStatus::Stopped(said) => {
                    news.push(PluginNews::Said(said));
                    index += 1;
                }
            }
        }
        news
    }

    /// Start a plugin the song plays where none runs for it and none stopped by itself or could not start since the set
    /// last changed; one that runs moves to the slot the song gives it. What the status line says of one that cannot
    /// start; nothing of one that is not installed, whose field says so.
    fn start_wanted(&mut self, document: &Document, plugin: SongPlugin) -> Option<String> {
        let found = self.running.iter_mut().find(|running| {
            running.place == plugin.place && running.name == plugin.name && !running.is_picked
        });
        if let Some(running) = found {
            running.slot = plugin.slot;
            return None;
        }
        if self
            .not_started
            .iter()
            .any(|(place, name)| (*place, name) == (plugin.place, &plugin.name))
        {
            return None;
        }
        let started = start_song_plugin(document, &plugin, self.rate, ProcessingMode::Realtime);
        let SongPlugin { place, name, slot } = plugin;
        let process = match started {
            Ok(process) => process,
            Err(PluginStartError::NotInstalled) => return None,
            Err(error) => {
                let said = error.message(&name);
                self.not_started.push((place, name));
                return Some(said);
            }
        };
        self.running.push(FollowedPlugin {
            place,
            name,
            slot,
            process,
            started: Instant::now(),
            progress: PluginProgress::Loading,
            is_picked: false,
        });
        None
    }

    /// Read every answer a running plugin gave since last asked, and whether it has ended; nothing of one that stopped
    /// before.
    fn read_answers(
        &mut self,
        index: usize,
        document: &Document,
        news: &mut Vec<PluginNews>,
    ) -> ProcessStatus {
        let running = &mut self.running[index];
        if running.has_stopped() {
            return ProcessStatus::Running;
        }
        let name = running.name.clone();
        let said = |text: &str| named(text, &[(fill::NAME, name.as_str().into())]);
        // Asked before the answers are read, so that what an ended process said last, such as why it ended, is read.
        let has_ended = running.process.has_ended();
        while let Some(answer) = running.process.answer() {
            match answer {
                PluginAnswer::Loaded { delay, class } => {
                    running.progress = PluginProgress::Loaded(delay);
                    if std::mem::take(&mut running.is_picked) {
                        let (place, class) = (running.place, class_to_text(&class));
                        news.push(PluginNews::Picked { place, name: running.name.clone(), class });
                    }
                }
                PluginAnswer::DelayChanged { delay } => {
                    running.progress = PluginProgress::Loaded(delay);
                }
                PluginAnswer::IsEffect => {
                    return running.stop_loading(said(messages::MSG_PLUGIN_IS_AN_EFFECT));
                }
                PluginAnswer::IsSynth => {
                    return running.stop_loading(said(messages::MSG_PLUGIN_IS_A_SYNTH));
                }
                PluginAnswer::Failed { .. } => {
                    return running.stop_loading(said(messages::MSG_PLUGIN_NOT_LOADED));
                }
                PluginAnswer::State(state) => {
                    let (place, name) = (running.place, running.name.clone());
                    news.push(PluginNews::State { place, name, state });
                }
                PluginAnswer::Edited => {
                    let _ = running.process.send(&PluginCommand::SaveState);
                }
                PluginAnswer::WindowClosed => {}
            }
        }
        if !has_ended {
            return ProcessStatus::Running;
        }
        running.progress = PluginProgress::Stopped(running.progress.played_delay());
        let track = running.place.owner_label(document.setlist());
        let text = named(
            messages::MSG_PLUGIN_STOPPED,
            &[(fill::NAME, name.as_str().into()), (fill::TRACK, track.as_str().into())],
        );
        ProcessStatus::Stopped(text)
    }

    /// The plugins that have loaded and play now, a stopped one's silent block included: each one's slot, the folder of
    /// its block and its delay in seconds.
    pub fn playing(&self) -> Vec<PlayingPlugin> {
        let playing = self.running.iter().filter(|running| running.slot < MOST_PLUGINS);
        let playing = playing.filter_map(|running| {
            let delay = f64::from(running.progress.played_delay()?) / self.rate;
            Some(PlayingPlugin {
                slot: running.slot,
                block: running.process.block().to_path_buf(),
                delay,
            })
        });
        playing.collect()
    }

    /// The plugin effects that have loaded and play now, a stopped one's silent block included: each one's place, the
    /// folder of its block and its delay in seconds.
    pub fn playing_effects(&self) -> Vec<PlayingEffect> {
        let is_effect = |running: &&FollowedPlugin| role_of(running.place) == PluginRole::Effect;
        let effects = self.running.iter().filter(is_effect).filter(|running| !running.is_picked);
        let effects = effects.filter_map(|running| {
            Some(PlayingEffect {
                place: running.place,
                block: running.process.block().to_path_buf(),
                delay: f64::from(running.progress.played_delay()?) / self.rate,
            })
        });
        effects.collect()
    }
}

impl FollowedPlugin {
    /// Whether it was picked for a place and has not loaded yet.
    fn is_pick_for(&self, place: PluginPlace) -> bool {
        self.is_picked && self.place == place
    }

    /// Whether its plugin has loaded, for a place the set names, and plays.
    fn is_loaded(&self) -> bool {
        !self.is_picked && matches!(self.progress, PluginProgress::Loaded(_))
    }

    /// Whether its process stopped by itself, or cannot play its place's plugin.
    fn has_stopped(&self) -> bool {
        matches!(self.progress, PluginProgress::Stopped(_))
    }

    /// Stop its loading, since its plugin cannot be used in its place, with what the status line says: a pick is let go,
    /// and a plugin the set names is tried again only after the set changes.
    fn stop_loading(&mut self, said: String) -> ProcessStatus {
        if self.is_picked {
            return ProcessStatus::Refused(said);
        }
        self.progress = PluginProgress::Stopped(None);
        ProcessStatus::Stopped(said)
    }
}

/// How much later, in seconds, a track of a document's current song is heard for the plugin effects that play on its
/// way out (`track_plugin_effects`): each one's delay, and the more a span each adds where it plays live (3933 A, 3982).
pub(crate) fn track_effects_delay(
    document: &Document,
    track: TrackId,
    (effects, each_more): (&[PlayingEffect], f64),
) -> f64 {
    let (setlist, song) = (document.setlist(), document.current_song_name());
    let playing = |block: PluginEffectPlace| {
        let place = block.plugin_place(setlist, song)?;
        let effect = effects.iter().find(|effect| effect.place == place)?;
        Some(effect.delay + each_more)
    };
    track_plugin_effects(setlist, song, track).into_iter().filter_map(playing).sum()
}

/// A plugin effect that plays: its place, the folder of the block its spans cross through, and its delay in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayingEffect {
    pub place: PluginPlace,
    pub block: PathBuf,
    pub delay: f64,
}

impl Default for PluginFollower {
    /// The follower of no plugins, which loads them at the rate of the sound output chosen.
    fn default() -> PluginFollower {
        PluginFollower::new(output_rate())
    }
}

/// The rate the sound output chosen plays at, the silent one's included, so that a plugin loads at the rate of the
/// engine that plays it: the export's where the output cannot be found.
fn output_rate() -> f64 {
    let found = find_sound_output().ok();
    let rate = found.and_then(|found| player::output_rate(&to_sound_output(found.played)));
    rate.unwrap_or(f64::from(SAMPLE_RATE))
}

/// A plugin that plays: the slot it plays in, the folder of the block its spans cross through, and its delay in
/// seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayingPlugin {
    pub slot: usize,
    pub block: PathBuf,
    pub delay: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plugin built for Intel on a Mac without Rosetta says that it requires Rosetta, and any other plugin whose
    /// process cannot start that it cannot be loaded.
    #[test]
    fn a_plugin_whose_process_cannot_start_says_why() {
        let name = "Test Synth";
        let cases = [
            (BackendErrorKind::PluginRequiresRosetta, "Test Synth requires Rosetta"),
            (BackendErrorKind::Plugin, "Plugin cannot be loaded (Test Synth)"),
        ];
        for (kind, said) in cases {
            let error = BackendError { kind, reason: String::new() };
            assert_eq!(PluginStartError::from(error).message(name), said);
        }
    }
}
