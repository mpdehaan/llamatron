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

use llamatron_backend::audio::player;
use llamatron_backend::engine::plugin_slot::MOST_PLUGINS;
use llamatron_backend::plugin_process::{PluginLoad, PluginProcess};
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::bytes::BytesKind;
use llamatron_core::editing::setting::Setting;
use llamatron_document::Document;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::{instrument_label, InstrumentOwner};
use llamatron_model::objects::instrument::{
    Instrument, COMPONENT_STATE, CONTROLLER_STATE, PLUGIN_CLASS,
};
use llamatron_model::objects::plugin_effects::{
    plugin_effect_of_key, song_plugin_effects, track_plugin_effects, PluginEffectPlace,
};
use llamatron_model::objects::song::Song;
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

/// One plugin of a song: the key its process is found by (a plugin instrument's track's, or a plugin effect's place),
/// its name, its role, and the slot of the engine a synth plays in, given in the tracks' order; an effect plays in no
/// slot (MOST_PLUGINS), its sound crossing through its effect chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongPlugin {
    pub key: String,
    pub name: String,
    pub role: PluginRole,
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
            let slot = plugins.len();
            plugins.push(SongPlugin { key, name, role: PluginRole::Synth, slot });
        }
    }
    plugins
}

/// The plugin effects of a document's current song with a plugin chosen, each by its place's key, in the order
/// `song_plugin_effects` gives.
pub fn song_effects(document: &Document) -> Vec<SongPlugin> {
    let (setlist, song) = (document.setlist(), document.current_song_name());
    let chosen = song_plugin_effects(setlist, song).into_iter().filter_map(|place| {
        let name = place.plugin(setlist, song)?;
        Some(SongPlugin {
            key: place.key(song),
            name,
            role: PluginRole::Effect,
            slot: MOST_PLUGINS,
        })
    });
    chosen.collect()
}

/// A song's plugin's process started in its role, in a mode at a rate, from the class and the state the document saves
/// for its place: a plugin instrument's track's, or a plugin effect's block; none where the place has gone, the plugin
/// is not installed, or its process cannot start.
pub fn start_song_plugin(
    document: &Document,
    plugin: &SongPlugin,
    rate: f64,
    mode: ProcessingMode,
) -> Option<PluginProcess> {
    let chosen = (plugin.name.as_str(), plugin.role);
    match plugin.role {
        PluginRole::Synth => {
            let owner = InstrumentOwner::of_key(&plugin.key)?;
            start_plugin(track_instrument(document.song(), owner)?, chosen, rate, mode)
        }
        PluginRole::Effect => {
            let (setlist, song) = (document.setlist(), document.current_song_name());
            let place = plugin_effect_of_key(setlist, song, &plugin.key)?;
            start_plugin(&place.settings(setlist, song)?, chosen, rate, mode)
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
/// class and the state the set saves; none where the plugin is not installed or its process cannot start.
pub fn start_plugin(
    place: &impl HasSettings,
    (name, role): (&str, PluginRole),
    rate: f64,
    mode: ProcessingMode,
) -> Option<PluginProcess> {
    let bundle = bundle_of(name)?;
    let class = place.own(&PLUGIN_CLASS).as_deref().and_then(class_from_text);
    let state = saved_state(place);
    PluginProcess::start(&PluginLoad { bundle, class, role, rate, mode, state }).ok()
}

/// A plugin's place, by the key its process is found by: a plugin instrument's, by its track's key, which plays it as
/// a synth, or a plugin effect's block, by its place's key, which plays it as an effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginPlace {
    Instrument(String),
    Effect(String),
}

impl PluginPlace {
    /// The place of a key in a role.
    fn of(key: String, role: PluginRole) -> PluginPlace {
        match role {
            PluginRole::Synth => PluginPlace::Instrument(key),
            PluginRole::Effect => PluginPlace::Effect(key),
        }
    }

    pub fn key(&self) -> &str {
        match self {
            PluginPlace::Instrument(key) | PluginPlace::Effect(key) => key,
        }
    }

    /// The role its plugin plays.
    fn role(&self) -> PluginRole {
        match self {
            PluginPlace::Instrument(_) => PluginRole::Synth,
            PluginPlace::Effect(_) => PluginRole::Effect,
        }
    }

    /// What a person sees the owner of its sound called in a document's current song: a plugin instrument's track, a
    /// plugin effect's track or mixer; nothing where the place is gone.
    pub fn owner_label(&self, document: &Document) -> String {
        let setlist = document.setlist();
        match self {
            PluginPlace::Instrument(key) => instrument_label(setlist, key),
            PluginPlace::Effect(key) => {
                let effect = plugin_effect_of_key(setlist, document.current_song_name(), key);
                effect.map(|effect| effect.owner.label(setlist)).unwrap_or_default()
            }
        }
    }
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

/// One plugin's process: the key of its place, its name, its role, the slot a synth plays in, how far it has come, and
/// whether it was started for a pick the set does not name yet.
struct FollowedPlugin {
    key: String,
    name: String,
    role: PluginRole,
    slot: usize,
    process: PluginProcess,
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

/// Whether a plugin's process runs on after its answers are read, has ended and is let go, or has stopped by itself
/// and is not deleted until the set changes, with what the status line says.
enum ProcessStatus {
    Running,
    Ended(Option<String>),
    Stopped(String),
}

/// The processes of the current song's plugins, matched to the set after every change, at the rate the sound card
/// plays; a plugin whose process stopped by itself is started again only after the set changes.
pub struct PluginFollower {
    running: Vec<FollowedPlugin>,
    rate: f64,
    revision: u64,
}

impl PluginFollower {
    /// The follower of no plugins, which loads plugins at a rate.
    pub fn new(rate: f64) -> PluginFollower {
        PluginFollower { running: Vec::new(), rate, revision: 0 }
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

    /// Start a plugin's process in a role for a place, by its key, in place of its plugin, its answer waited on,
    /// without changing the set: once it loads in that role the news says so (3951 A); what the status line says
    /// where it cannot start.
    pub fn pick(&mut self, place: &PluginPlace, name: &str) -> Option<String> {
        let (key, role) = (place.key(), place.role());
        let failed = || named(messages::MSG_PLUGIN_NOT_LOADED, &[(fill::NAME, name.into())]);
        let Some(bundle) = bundle_of(name) else { return Some(failed()) };
        let (rate, mode, state) = (self.rate, ProcessingMode::Realtime, PluginState::default());
        let load = PluginLoad { bundle, class: None, role, rate, mode, state };
        let Ok(process) = PluginProcess::start(&load) else { return Some(failed()) };
        self.running.retain(|running| !(running.key == key && running.is_picked));
        let (key, name) = (key.to_string(), name.to_string());
        // A picked plugin plays in no slot until the song gives it one.
        let slot = MOST_PLUGINS;
        self.running.push(FollowedPlugin {
            key,
            name,
            role,
            slot,
            process,
            progress: PluginProgress::Loading,
            is_picked: true,
        });
        None
    }

    /// Whether the plugin of a track's instrument, by the track's key, is loading: picked or started, not yet loaded.
    pub fn is_loading(&self, key: &str) -> bool {
        self.running
            .iter()
            .any(|running| running.key == key && running.progress == PluginProgress::Loading)
    }

    /// Whether any plugin is loading.
    pub(crate) fn has_loading(&self) -> bool {
        self.running.iter().any(|running| running.progress == PluginProgress::Loading)
    }

    /// Whether the plugin of a track's instrument, by the track's key, has loaded and plays.
    pub fn is_loaded(&self, key: &str) -> bool {
        self.running.iter().any(|running| running.key == key && running.is_loaded())
    }

    /// Open the own window of the plugin of a track's instrument, by the track's key, titled; whether one runs to open.
    pub fn open_window(&mut self, key: &str, title: &str) -> bool {
        let found =
            self.running.iter_mut().find(|running| running.key == key && running.is_loaded());
        let Some(running) = found else { return false };
        running.process.send(&PluginCommand::OpenWindow { title: title.to_string() }).is_ok()
    }

    /// Match the processes to a document's current song: each answer read, a plugin no longer played ended, one played
    /// and not running started, each in its slot; what the plugins have to say.
    pub fn follow(&mut self, document: &Document) -> Vec<PluginNews> {
        if document.revision() != self.revision {
            self.revision = document.revision();
            self.running.retain(|running| !running.has_stopped());
        }
        let mut wanted = song_plugins(document);
        wanted.extend(song_effects(document));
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
                ProcessStatus::Stopped(said) => {
                    news.push(PluginNews::Said(said));
                    index += 1;
                }
            }
        }
        news
    }

    /// Start a plugin the song plays where none runs for it and none stopped by itself since the set last changed; one
    /// that runs moves to the slot the song gives it.
    fn start_wanted(&mut self, document: &Document, plugin: SongPlugin) {
        let found = self.running.iter_mut().find(|running| {
            running.key == plugin.key && running.name == plugin.name && !running.is_picked
        });
        if let Some(running) = found {
            running.slot = plugin.slot;
            return;
        }
        let Some(process) =
            start_song_plugin(document, &plugin, self.rate, ProcessingMode::Realtime)
        else {
            return;
        };
        let SongPlugin { key, name, role, slot } = plugin;
        self.running.push(FollowedPlugin {
            key,
            name,
            role,
            slot,
            process,
            progress: PluginProgress::Loading,
            is_picked: false,
        });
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
        while let Some(answer) = running.process.answer() {
            match answer {
                PluginAnswer::Loaded { delay, class } => {
                    running.progress = PluginProgress::Loaded(delay);
                    if std::mem::take(&mut running.is_picked) {
                        let place = PluginPlace::of(running.key.clone(), running.role);
                        let (name, class) = (running.name.clone(), class_to_text(&class));
                        news.push(PluginNews::Picked { place, name, class });
                    }
                }
                PluginAnswer::DelayChanged { delay } => {
                    running.progress = PluginProgress::Loaded(delay);
                }
                PluginAnswer::IsEffect => {
                    return ProcessStatus::Ended(Some(said(messages::MSG_PLUGIN_IS_AN_EFFECT)));
                }
                PluginAnswer::IsSynth => {
                    return ProcessStatus::Ended(Some(said(messages::MSG_PLUGIN_IS_A_SYNTH)));
                }
                PluginAnswer::Failed { .. } => {
                    return ProcessStatus::Ended(Some(said(messages::MSG_PLUGIN_NOT_LOADED)));
                }
                PluginAnswer::State(state) => {
                    let place = PluginPlace::of(running.key.clone(), running.role);
                    news.push(PluginNews::State { place, name: running.name.clone(), state });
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
        running.progress = PluginProgress::Stopped(running.progress.played_delay());
        let track = PluginPlace::of(running.key.clone(), running.role).owner_label(document);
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

    /// The plugin effects that have loaded and play now, a stopped one's silent block included: each one's key, the
    /// folder of its block and its delay in seconds.
    pub fn playing_effects(&self) -> Vec<PlayingEffect> {
        let effects = self
            .running
            .iter()
            .filter(|running| running.role == PluginRole::Effect && !running.is_picked);
        let effects = effects.filter_map(|running| {
            Some(PlayingEffect {
                key: running.key.clone(),
                block: running.process.block().to_path_buf(),
                delay: f64::from(running.progress.played_delay()?) / self.rate,
            })
        });
        effects.collect()
    }
}

impl FollowedPlugin {
    /// Whether its plugin has loaded, for a place the set names, and plays.
    fn is_loaded(&self) -> bool {
        !self.is_picked && matches!(self.progress, PluginProgress::Loaded(_))
    }

    /// Whether its process stopped by itself.
    fn has_stopped(&self) -> bool {
        matches!(self.progress, PluginProgress::Stopped(_))
    }
}

/// How much later, in seconds, a track of a document's current song is heard for the plugin effects that play on its
/// way out (`track_plugin_effects`): each one's delay, and the more a span each adds where it plays live (3933 A, 3982).
pub(crate) fn track_effects_delay(
    document: &Document,
    track: TrackId,
    (effects, each_more): (&[PlayingEffect], f64),
) -> f64 {
    let song = document.current_song_name();
    let places = track_plugin_effects(document.setlist(), song, track);
    let playing = |place: PluginEffectPlace| {
        let key = place.key(song);
        effects.iter().find(|effect| effect.key == key).map(|effect| effect.delay + each_more)
    };
    places.into_iter().filter_map(playing).sum()
}

/// A plugin effect that plays: the key of its place, the folder of the block its spans cross through, and its delay
/// in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayingEffect {
    pub key: String,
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

/// The instrument a track's owner key reaches in a song.
fn track_instrument<'a>(song: &'a Song, owner: InstrumentOwner<'_>) -> Option<&'a Instrument> {
    song.track(owner.track).map(Track::own_instrument)
}
