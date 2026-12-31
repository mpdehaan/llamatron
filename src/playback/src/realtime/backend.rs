// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The real-time sender: the backend's sending loop, run on a thread of
//! llamatron's own process, which sends the player's events on time through the MIDI ports, the built-in synths and
//! FluidSynth. Its requests are handed across a channel as the backend's typed requests; each port is named by its
//! place and each play's tag by a number. Closing ends the loop and waits a little for its thread.

use std::collections::{HashMap, VecDeque};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use llamatron_backend::audio::output_buffer::OutputBuffer;
use llamatron_backend::daemon::sending::serve;
use llamatron_backend::daemon::BackendAnswers;
use llamatron_backend::engine::metering::OutputReading;
use llamatron_backend::fluid::loadable_library;
use llamatron_backend::protocol::answers::{BackendAnswer, InputProblem, LoadReport};
use llamatron_backend::protocol::live::{
    LiveRequest, MeteredSound, OpenedPort, PlayedOutput, PortKind, PortSound, RecordingSetup,
    SendTiming, SenderSetup,
};
#[cfg(feature = "testing")]
use llamatron_backend::protocol::offline::RenderRequest;
use llamatron_backend::protocol::FluidSetup;
#[cfg(target_os = "macos")]
use llamatron_backend::sender::coremidi::destination_names;
use llamatron_backend::sender::engine::TimedEvent;
use llamatron_core::data::Data;
use llamatron_strings::{errors, fill, named};
use llamatron_synthesis::dsp::PlaySeed;

use crate::app_files::{app_file, running_program, APP_LIBRARY};
use crate::constants::{environment, playback};
use crate::engine_setup::{EngineSetup, RouteSound};
use crate::error::PlaybackError;
use crate::offline::{fluidsynth_path, soundfont_path, SAMPLE_RATE};
use crate::realtime::device_routes::input_port;
use crate::realtime::heard_inputs::HeardInput;
use crate::realtime::player::Sender;
#[cfg(feature = "testing")]
use crate::realtime::sent_events::SentEvents;
use crate::realtime::sound_output::{
    find_sound_output, is_silent, new_output_buffer, to_sound_output, FoundOutput,
};
#[cfg(feature = "testing")]
use crate::realtime::test_clock::TestClock;
use crate::realtime::timeline::{ClipTag, TimelineEvent};

const OPEN_TIMEOUT: Duration = Duration::from_secs(20);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);
const WAIT_STEP: Duration = Duration::from_millis(10);
/// FluidSynth's library, which the sender loads to play FluidSynth itself, by its names and where it is looked for, and
/// how loud FluidSynth plays.
const LIBRARY_NAMES: [&str; 4] =
    ["libfluidsynth.dylib", "libfluidsynth.3.dylib", "libfluidsynth.so.3", "libfluidsynth.so"];
const SYSTEM_LIBRARY_FOLDERS: [&str; 6] = [
    "/opt/homebrew/lib",
    "/usr/local/lib",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib/aarch64-linux-gnu",
    "/usr/lib64",
    "/usr/lib",
];
/// FluidSynth's gain, under its full level of 1, where a busy General MIDI song stays clear of clipping (the user's
/// level match, 2026-12-14: raised from 0.55).
pub const FLUIDSYNTH_GAIN: f64 = 0.8;

/// The computer's MIDI output ports by their shown names; while the sound is silent those a test connected, so that no
/// test's screen depends on the computer.
#[cfg(target_os = "macos")]
pub fn output_port_names() -> Vec<String> {
    match is_silent() {
        false => destination_names(),
        #[cfg(feature = "testing")]
        true => TEST_PORTS.lock().map(|ports| ports.clone()).unwrap_or_default(),
        #[cfg(not(feature = "testing"))]
        true => Vec::new(),
    }
}

/// The MIDI output ports a test connected, which stand for the computer's.
#[cfg(feature = "testing")]
static TEST_PORTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Connect these MIDI output ports alone, by their names, for the rest of a test's run: what is sent to them is only
/// recorded.
#[cfg(feature = "testing")]
pub fn connect_test_ports(names: &[&str]) {
    if let Ok(mut ports) = TEST_PORTS.lock() {
        *ports = names.iter().map(|name| name.to_string()).collect();
    }
}

/// The computer's MIDI output ports, none listed on a system without external MIDI.
#[cfg(not(target_os = "macos"))]
pub fn output_port_names() -> Vec<String> {
    Vec::new()
}

/// FluidSynth's library: where LLAMATRON_FLUIDSYNTH_LIBRARY says, else inside the app llamatron runs from, else where the
/// computer has it installed, or None.
pub fn fluidsynth_library() -> Option<PathBuf> {
    let given = std::env::var_os(environment::LLAMATRON_FLUIDSYNTH_LIBRARY);
    chosen_library(given, &running_program())
}

/// The library a given one names and no other, else the one of the app a program is in, else the computer's.
fn chosen_library(given: Option<OsString>, program: &Path) -> Option<PathBuf> {
    match given {
        Some(given) => Some(PathBuf::from(given)).filter(|library| library.is_file()),
        None => app_file(program, APP_LIBRARY).or_else(installed_library),
    }
}

/// The library installed on the computer: beside the fluidsynth program, else in the system's folders, else by its bare
/// name wherever the system's loader finds it (LD_LIBRARY_PATH on Linux, DYLD_LIBRARY_PATH on macOS, and the loader's
/// own list), or None.
fn installed_library() -> Option<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    if let Some(program) = fluidsynth_path() {
        if let Some(prefix) = program.parent().and_then(|folder| folder.parent()) {
            folders.push(prefix.join(playback::LIB));
        }
    }
    folders.extend(SYSTEM_LIBRARY_FOLDERS.iter().map(PathBuf::from));
    let in_folders = folders
        .iter()
        .flat_map(|folder| LIBRARY_NAMES.iter().map(move |name| folder.join(name)))
        .find(|path| path.is_file());
    in_folders.or_else(|| loadable_library(&LIBRARY_NAMES).map(PathBuf::from))
}

/// Playback's side of the sender: the backend's sending loop on a thread of this process, handed its messages through
/// a channel.
pub struct BackendSender {
    to_sender: Option<mpsc::Sender<LiveRequest>>,
    closed: Arc<AtomicBool>,
    places: HashMap<String, usize>,
    tags: HashMap<ClipTag, u32>,
    /// The sound each built-in port's channel plays, as last sent, with the play's seed it was sent under.
    sounds: HashMap<(String, i64), (Option<PlaySeed>, Data)>,
    /// The mixers last sent, so that only a change is sent again.
    mixers: Option<Data>,
    /// The play's seed last sent, which the sounds and mixers sent since are seeded with.
    play_seed: Option<PlaySeed>,
    started: Instant,
    /// The sound output it was opened on; none where it sends to MIDI devices alone.
    sound_output: Option<FoundOutput>,
    /// How many samples the sound card is asked to take at once, and how long that makes plugins wait.
    buffer: Arc<OutputBuffer>,
    /// The sound card's sample rate.
    rate: f64,
    /// The synths' latest load report, stored by the thread that reads the sender's messages.
    load: Arc<SynthLoad>,
    /// The sound whose output is told, none where nothing shows one, and what was last told of it.
    metered: Option<MeteredSound>,
    output: Arc<Mutex<Option<OutputReading>>>,
    /// How many seconds later than its events say each port is sent them, by the port's place; none is on time.
    delays: HashMap<usize, f64>,
    /// What is wrong with the audio inputs that has not been told, the oldest first.
    input_problems: Arc<Mutex<VecDeque<InputProblem>>>,
    /// The clock a test runs the timeline on in place of the time since the sender started.
    #[cfg(feature = "testing")]
    test_clock: Option<TestClock>,
    #[cfg(feature = "testing")]
    sent_events: SentEvents,
}

/// The built-in synths' and FluidSynth's latest load report: the share of the time the audio callback was busy, as the
/// bits of a float, how many dropouts the sound card has reported, how often the safety guard has muted the output, how
/// many of those times have been told, and whether the output has gone; each in an atomic so that no lock is taken.
#[derive(Default)]
pub struct SynthLoad {
    busy_bits: AtomicU64,
    dropouts: AtomicU64,
    reported: AtomicBool,
    mutes: AtomicU64,
    told_mutes: AtomicU64,
    has_lost_output: AtomicBool,
}

impl SynthLoad {
    /// Store a load report's figures.
    fn take(&self, report: &LoadReport) {
        self.busy_bits.store(report.load.to_bits(), Ordering::Relaxed);
        self.dropouts.store(report.dropouts, Ordering::Relaxed);
        self.reported.store(true, Ordering::Relaxed);
        self.mutes.store(report.mutes, Ordering::Relaxed);
        if report.has_lost_output {
            self.has_lost_output.store(true, Ordering::Release);
        }
    }

    /// The share of the time the callback was busy and the dropouts so far, or None before the first report.
    pub fn latest(&self) -> Option<(f64, u64)> {
        self.reported.load(Ordering::Relaxed).then(|| {
            (
                f64::from_bits(self.busy_bits.load(Ordering::Relaxed)),
                self.dropouts.load(Ordering::Relaxed),
            )
        })
    }
}

/// Stores what was last told of the output, or none.
fn store_output(stored: &Mutex<Option<OutputReading>>, reading: Option<OutputReading>) {
    if let Ok(mut stored) = stored.lock() {
        *stored = reading;
    }
}

/// Store why a sound input is not heard, after those that no one has taken yet.
fn store_input_problem(stored: &Mutex<VecDeque<InputProblem>>, problem: InputProblem) {
    if let Ok(mut stored) = stored.lock() {
        stored.push_back(problem);
    }
}

impl BackendSender {
    /// Start the sender on the ports and take this moment as the timeline's zero; why it could not start where it can't.
    pub fn start(ports: &[OpenedPort]) -> Result<BackendSender, PlaybackError> {
        let sounds_here = ports.iter().any(|port| port.kind != PortKind::Midi);
        let found = sounds_here.then(find_sound_output).transpose()?;
        let (to_sender, inbox) = mpsc::channel::<LiveRequest>();
        let BackendAnswers { callback, receiver: answered } = BackendAnswers::default();
        let closed = Arc::new(AtomicBool::new(false));
        let ended = closed.clone();
        std::thread::Builder::new().name("llamatron sender".to_string()).spawn(move || {
            // A panic in the sender ends its thread here, never the program: playback learns it from the closed flag.
            let _ =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| serve(&callback, &inbox)));
            ended.store(true, Ordering::SeqCst);
        })?;
        let played = found.as_ref().map(|found| found.played.clone()).unwrap_or_default();
        let buffer = Arc::new(new_output_buffer());
        let _ = to_sender.send(LiveRequest::Open(Self::setup(ports, played, buffer.clone())));
        let answer = answered.recv_timeout(OPEN_TIMEOUT).ok();
        let rate = match answer {
            Some(BackendAnswer::Ready { rate, .. }) => Some(rate),
            _ => None,
        };
        let ready = rate.is_some();
        let mut sender = BackendSender {
            to_sender: Some(to_sender),
            closed,
            places: ports
                .iter()
                .enumerate()
                .map(|(place, port)| (port.name.clone(), place))
                .collect(),
            tags: HashMap::new(),
            sounds: HashMap::new(),
            mixers: None,
            play_seed: None,
            started: Instant::now(),
            sound_output: found,
            buffer,
            rate: rate.unwrap_or(f64::from(SAMPLE_RATE)),
            load: Arc::new(SynthLoad::default()),
            metered: None,
            output: Arc::default(),
            delays: HashMap::new(),
            input_problems: Arc::default(),
            #[cfg(feature = "testing")]
            test_clock: None,
            #[cfg(feature = "testing")]
            sent_events: SentEvents::default(),
        };
        if !ready {
            sender.close();
            return Err(start_refusal(answer.as_ref()));
        }
        // The sender's later messages are read here: its load reports and its readings of the output are stored, and the rest, its
        // answer as it closes among them, passed over.
        let (load, output) = (sender.load.clone(), sender.output.clone());
        let problems = sender.input_problems.clone();
        std::thread::spawn(move || {
            while let Ok(answer) = answered.recv() {
                match answer {
                    BackendAnswer::Load(report) => load.take(&report),
                    BackendAnswer::Output(reading) => store_output(&output, Some(*reading)),
                    BackendAnswer::Input(problem) => {
                        store_input_problem(&problems, problem);
                    }
                    _ => {}
                }
            }
        });
        sender.started = Instant::now();
        sender.send(LiveRequest::Start);
        Ok(sender)
    }

    /// The synths' latest load: the share of the time the audio callback was busy and the dropouts so far, or None before
    /// the first report; none while the sound is silent, so that no test's screen depends on the computer.
    pub fn synth_load(&self) -> Option<(f64, u64)> {
        match is_silent() {
            false => self.load.latest(),
            true => None,
        }
    }

    /// How many times some sound was lost since it opened, by the sound card or an audio input, as last reported.
    pub(crate) fn dropouts(&self) -> u64 {
        self.load.latest().map_or(0, |(_, dropouts)| dropouts)
    }

    /// The sound output it was opened on; none where it sends to MIDI devices alone.
    pub(crate) fn sound_output(&self) -> Option<&FoundOutput> {
        self.sound_output.as_ref()
    }

    /// The buffer of the sound card it plays through.
    pub(crate) fn buffer(&self) -> &OutputBuffer {
        &self.buffer
    }

    /// What a port's channel plays, as it is metered; none where the port is not open.
    pub(crate) fn metered_channel(&self, port: &str, channel: i64) -> Option<MeteredSound> {
        let port = *self.places.get(port)?;
        Some(MeteredSound::Channel { port, channel: usize::try_from(channel).ok()? })
    }

    /// Have the spectrum and the newest note of a sound told from now on, or none; sent only where it changes.
    pub(crate) fn meter(&mut self, metered: Option<MeteredSound>) {
        if self.metered == metered {
            return;
        }
        self.metered = metered;
        store_output(&self.output, None);
        self.send(LiveRequest::Meter(metered));
    }

    /// What was last told of the output that is metered; none before the first.
    pub(crate) fn output(&self) -> Option<OutputReading> {
        self.output.lock().ok().and_then(|output| *output)
    }

    /// Whether the safety guard has muted the output since last asked, for the status that says so.
    pub(crate) fn take_newly_muted(&self) -> bool {
        let mutes = self.load.mutes.load(Ordering::Relaxed);
        self.load.told_mutes.swap(mutes, Ordering::Relaxed) != mutes
    }

    /// Whether the sound output it plays through has gone, after which nothing it is sent is heard.
    pub(crate) fn has_lost_output(&self) -> bool {
        self.load.has_lost_output.load(Ordering::Acquire)
    }

    /// Lose the sound output as an unplugged one is lost, for a test of what a person is told.
    #[cfg(feature = "testing")]
    pub(crate) fn lose_output(&self) {
        self.load.has_lost_output.store(true, Ordering::Release);
    }

    /// The seconds since the timeline's zero, the clock the events' seconds are on: a test's clock where it gave one.
    pub fn now(&self) -> f64 {
        #[cfg(feature = "testing")]
        if let Some(clock) = &self.test_clock {
            return clock.seconds();
        }
        self.started.elapsed().as_secs_f64()
    }

    /// Run the timeline on a test's clock from now on, so that where a play head stands repeats from run to run.
    #[cfg(feature = "testing")]
    pub fn use_test_clock(&mut self, clock: TestClock) {
        self.test_clock = Some(clock);
    }

    /// Give the sound engine what it is told before the first note, or as an edit left it, sending only what changed.
    pub(crate) fn set_up(&mut self, setup: &EngineSetup) {
        self.set_play_seed(setup.seed);
        self.set_sounds(&setup.sounds);
        self.set_mixers(&setup.mixers);
    }

    /// Give a new play's seed to the sound, so that every sound and the mixers given after it are sent again, seeded
    /// with it; the seed sent last is sent no more.
    fn set_play_seed(&mut self, seed: PlaySeed) {
        if self.play_seed == Some(seed) {
            return;
        }
        self.play_seed = Some(seed);
        self.mixers = None;
        self.send(LiveRequest::PlaySeed(seed));
    }

    /// The play's seed the sound was given last, or None before the first play.
    #[cfg(feature = "testing")]
    pub fn play_seed(&self) -> Option<PlaySeed> {
        self.play_seed
    }

    /// The sound a built-in port's channel was given last, for a test of what plays; none where it was given none.
    #[cfg(feature = "testing")]
    pub fn sent_sound(&self, port: &str, channel: i64) -> Option<&Data> {
        self.sounds.get(&(port.to_string(), channel)).map(|(_, sound)| sound)
    }

    /// The events it was given to send and has not been told to forget, for a test of what is heard.
    #[cfg(feature = "testing")]
    pub(crate) fn sent_events(&self) -> &[TimelineEvent] {
        self.sent_events.as_slice()
    }

    /// Everything it was given that has not been told to be forgotten, as the offline renderer plays it, for a test of
    /// how it sounds: the seed, the sounds, the mixers, and each event to a built-in instrument at its seconds.
    #[cfg(feature = "testing")]
    pub(crate) fn sent_requests(&self) -> Vec<RenderRequest> {
        let (Some(seed), Some(mixers)) = (self.play_seed, self.mixers.clone()) else {
            return Vec::new();
        };
        let sounds = self.sounds.iter().map(|(place, (_, sound))| (place.clone(), sound.clone()));
        let setup = EngineSetup { seed, sounds: sounds.collect(), mixers };
        let mut requests = setup.into_requests();
        requests.push(RenderRequest::Notes(self.sent_events.to_scheduled_notes()));
        requests
    }

    /// Give the built-in ports' channels their sounds, sending only what changed, a channel given none here ended.
    fn set_sounds(&mut self, sounds: &[RouteSound]) {
        let is_unplayed =
            |place: &&(String, i64)| sounds.iter().all(|(played, _)| played != *place);
        let unplayed: Vec<(String, i64)> =
            self.sounds.keys().filter(is_unplayed).cloned().collect();
        let mut changed = Vec::new();
        for place in unplayed {
            self.sounds.remove(&place);
            changed.extend(self.port_sound(&place, None));
        }
        for (place, spec) in sounds {
            let sent = (self.play_seed, spec.clone());
            if self.sounds.get(place) == Some(&sent) {
                continue;
            }
            if let Some(sound) = self.port_sound(place, Some(spec.clone())) {
                self.sounds.insert(place.clone(), sent);
                changed.push(sound);
            }
        }
        if !changed.is_empty() {
            self.send(LiveRequest::Sounds(changed));
        }
    }

    /// A sound for a built-in port's channel, or none, as the sound engine takes it; nothing where the port is not open.
    fn port_sound(
        &self,
        (port, channel): &(String, i64),
        sound: Option<Data>,
    ) -> Option<PortSound> {
        let port = *self.places.get(port)?;
        Some(PortSound { port, channel: usize::try_from(*channel).unwrap_or(0), sound })
    }

    /// Give the song's mixers their settings, sending them only where they changed.
    fn set_mixers(&mut self, mixers: &Data) {
        if self.mixers.as_ref() == Some(mixers) {
            return;
        }
        self.mixers = Some(mixers.clone());
        self.send(LiveRequest::Mixers(mixers.clone()));
    }

    /// Note offs, all notes off and all sound off on each port and channel given.
    pub fn silence(&mut self, channels: &[(String, i64)]) {
        let places = channels
            .iter()
            .filter_map(|(port, channel)| {
                self.places.get(port).map(|place| (*place, midi_channel(*channel)))
            })
            .collect();
        self.send(LiveRequest::Silence(places));
    }

    /// The sound card's sample rate, in samples a second.
    pub fn rate(&self) -> f64 {
        self.rate
    }

    /// Play a plugin's slot through the block in a folder from now on, or play nothing in it.
    pub(crate) fn play_plugin(&mut self, slot: usize, block: Option<PathBuf>) {
        self.send(LiveRequest::Plugin { slot, block });
    }

    /// Play an audio input in a slot from now on, or nothing. What is sent to the slot's port, its fades, is sent for the
    /// moment the MIDI device is heard, later than its notes are sent by its latency.
    pub(crate) fn play_input(&mut self, slot: usize, heard: Option<&HeardInput>) {
        if let Some(place) = self.places.get(&input_port(slot)) {
            self.delays.insert(*place, heard.map_or(0.0, |heard| heard.latency));
        }
        let input = heard.map(|heard| heard.input.clone());
        self.send(LiveRequest::Input { slot, input });
    }

    /// What is wrong with an audio input that has not been told.
    pub(crate) fn take_input_problem(&self) -> Option<InputProblem> {
        self.input_problems.lock().ok()?.pop_front()
    }

    /// Record what is played, or one audio input, from a moment of the timeline on, or nothing.
    pub(crate) fn record(&mut self, setup: Option<RecordingSetup>) {
        self.send(LiveRequest::Record(setup));
    }

    /// Stop some tags as a stop of everything stops, every other tag going on: their notes ended, their events
    /// forgotten, and all notes off and all sound off on every channel used where no other tag's note sounds.
    pub(crate) fn stop_tags(&mut self, stopped: &[ClipTag]) {
        #[cfg(feature = "testing")]
        for tag in stopped {
            self.sent_events.forget(tag, self.now());
        }
        let numbers: Vec<u32> = stopped.iter().map(|tag| self.tag_number(tag)).collect();
        let kept = self.tags.values().copied().filter(|number| !numbers.contains(number)).collect();
        self.send(LiveRequest::StopAll { kept });
    }

    /// Whether the sender is still running.
    pub fn is_running(&self) -> bool {
        !self.closed.load(Ordering::SeqCst)
    }

    /// Stop everything, close the ports and end the sender's thread, waiting a little for it.
    pub fn close(&mut self) {
        self.send(LiveRequest::Close);
        self.to_sender = None;
        let deadline = Instant::now() + CLOSE_TIMEOUT;
        while self.is_running() && Instant::now() < deadline {
            std::thread::sleep(WAIT_STEP);
        }
    }

    /// What the sender is opened with: the ports with their kinds, the driver, the sound output found, and FluidSynth's
    /// library, SoundFont and gain where its port is among them.
    fn setup(ports: &[OpenedPort], played: PlayedOutput, buffer: Arc<OutputBuffer>) -> SenderSetup {
        let is_fluidsynth = |port: &OpenedPort| matches!(port.kind, PortKind::FluidSynth { .. });
        let plays_fluidsynth = ports.iter().any(is_fluidsynth);
        let fluid = fluidsynth_library().filter(|_| plays_fluidsynth).map(|library| FluidSetup {
            library: library.display().to_string(),
            soundfont: soundfont_path().display().to_string(),
            gain: FLUIDSYNTH_GAIN,
        });
        SenderSetup {
            ports: ports.to_vec(),
            driver: SendTiming::Timestamped,
            output: to_sound_output(played),
            buffer,
            fluid,
        }
    }

    /// The number a play's tag crosses to the sender as.
    fn tag_number(&mut self, tag: &ClipTag) -> u32 {
        let next = self.tags.len() as u32;
        *self.tags.entry(tag.clone()).or_insert(next)
    }

    /// Hand a message to the sender, unless it has gone.
    fn send(&mut self, request: LiveRequest) {
        if let Some(to_sender) = &self.to_sender {
            if to_sender.send(request).is_err() {
                self.to_sender = None;
            }
        }
    }
}

impl Sender for BackendSender {
    fn add(&mut self, events: Vec<TimelineEvent>) {
        #[cfg(feature = "testing")]
        self.sent_events.add(&events, self.now());
        let mut sent = Vec::with_capacity(events.len());
        for event in &events {
            let Some(port) = self.places.get(&event.port).copied() else {
                continue;
            };
            let delay = self.delays.get(&port).copied().unwrap_or_default();
            sent.push(TimedEvent {
                seconds: event.seconds + delay,
                tag: self.tag_number(&event.tag),
                port,
                channel: event.channel as u8,
                kind: event.kind as u8,
                number: event.number as u8,
                value: event.value as u8,
                details: event.details,
            });
        }
        self.send(LiveRequest::Add(sent));
    }

    fn forget(&mut self, tag: &ClipTag, after: f64) {
        #[cfg(feature = "testing")]
        self.sent_events.forget(tag, after);
        let tag = self.tag_number(tag);
        self.send(LiveRequest::Forget { tag, after });
    }

    fn stop_tag(&mut self, tag: &ClipTag) {
        #[cfg(feature = "testing")]
        self.sent_events.forget(tag, self.now());
        let tag = self.tag_number(tag);
        self.send(LiveRequest::StopTag(tag));
    }

    fn stop_all(&mut self) {
        #[cfg(feature = "testing")]
        self.sent_events.forget_all(self.now());
        let keys = self.tags.iter().filter(|(tag, _)| tag.is_keys());
        let kept = keys.map(|(_, number)| *number).collect();
        self.send(LiveRequest::StopAll { kept });
    }
}

impl Drop for BackendSender {
    fn drop(&mut self) {
        self.close();
    }
}

/// A channel as the sender takes it, a byte, a channel out of a byte's range held at its nearer end.
fn midi_channel(channel: i64) -> u8 {
    channel.clamp(0, i64::from(u8::MAX)) as u8
}

/// Why the sender did not start: the backend's own reason where its answer gave one, the general text where it gave
/// none in time.
fn start_refusal(answer: Option<&BackendAnswer>) -> PlaybackError {
    PlaybackError::new(match answer {
        Some(BackendAnswer::Failed(failure)) => named(
            errors::ERR_SENDER_COULD_NOT_START,
            &[(fill::PROBLEM, failure.reason.as_str().into())],
        ),
        _ => errors::ERR_SENDER_DID_NOT_START.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use llamatron_backend::protocol::answers::{BackendError, BackendErrorKind};
    use llamatron_document::testing::test_names;
    use llamatron_math::Rational;
    use llamatron_model::objects::ids::TrackId;
    use llamatron_synthesis::synth::note_details::NoteDetails;

    use super::*;
    use crate::app_files::tests::program_of_app_with;
    use crate::app_files::tests::test_names::{ANOTHER, WITH_LIBRARY};
    use crate::realtime::sound_devices::connected_outputs;
    use crate::realtime::transport::{built_in_route, opened_port};

    /// The library is the one the variable names, and no other where that one is missing; without it, the app's own,
    /// whatever the computer has installed.
    #[test]
    fn the_library_is_the_variables_or_else_the_apps_own() {
        let in_app = program_of_app_with(WITH_LIBRARY, &[APP_LIBRARY]);
        let own = app_file(&in_app, APP_LIBRARY);
        assert!(own.is_some());
        assert_eq!(chosen_library(None, &in_app), own);
        let another_app = program_of_app_with(ANOTHER, &[APP_LIBRARY]);
        let given = app_file(&another_app, APP_LIBRARY).expect("the other app's library");
        assert_eq!(chosen_library(Some(given.clone().into()), &in_app), Some(given));
        assert_eq!(chosen_library(Some("no/such/library.dylib".into()), &in_app), None);
    }

    /// A failed start says the backend's own reason; a start with no answer says the general text.
    #[test]
    fn a_failed_start_says_the_backends_reason() {
        let reason = "no sound output device called (made-up output)";
        let failure = BackendError { kind: BackendErrorKind::NoDevice, reason: reason.to_string() };
        let said = start_refusal(Some(&BackendAnswer::Failed(failure))).into_message();
        assert!(said.contains(reason), "{said}");
        assert_eq!(start_refusal(None).into_message(), errors::ERR_SENDER_DID_NOT_START);
    }

    /// A test's sender is silent: on a built-in port and a MIDI port it starts without reaching the sound card or the
    /// computer's MIDI ports, takes every message and closes.
    #[test]
    fn a_tests_sender_takes_every_message_silently_and_closes() {
        let built_in = built_in_route(test_names::LEAD, 0).port;
        let ports = [opened_port(&built_in), opened_port(test_names::NOWHERE)];
        let mut sender = BackendSender::start(&ports).expect("the sender starts silently");
        assert!(sender.is_running());
        assert!(is_silent());
        assert!(output_port_names().is_empty());
        assert!(connected_outputs().is_empty());
        let tag = ClipTag { scene: 0, track: TrackId::first_free(std::iter::empty()), play: 1 };
        let (soon, pitch, velocity, closing_milliseconds) = (0.5, 60, 100, 200);
        let event = TimelineEvent {
            whole: Rational::ZERO,
            seconds: soon,
            port: test_names::NOWHERE.to_string(),
            channel: 0,
            kind: crate::realtime::timeline::NOTE_ON,
            number: pitch,
            value: velocity,
            tag: tag.clone(),
            switch: false,
            details: NoteDetails::default(),
        };
        sender.add(vec![event]);
        sender.forget(&tag, crate::realtime::player::BEFORE_EVERYTHING);
        sender.stop_tag(&tag);
        sender.silence(&[]);
        sender.stop_all();
        assert!(sender.now() >= 0.0);
        sender.close();
        std::thread::sleep(Duration::from_millis(closing_milliseconds));
        assert!(!sender.is_running());
    }
}
