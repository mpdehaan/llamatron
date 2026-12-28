// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The live loop, the real-time sender: playback's player hands it every event of what plays, and it sends each on
//! time through the MIDI ports, the built-in synths and FluidSynth, all in this one process.
//!
//! The first request opens it on its ports, each a MIDI output, a group of sixteen built-in instruments or FluidSynth.
//! The sound card's stream opens only where a built-in or FluidSynth port asks for it; a silent sender plays it on a
//! clock of its own and records what its MIDI and FluidSynth ports would send. It answers ready or failed, then takes
//! the events to send, taking them back, stopping, silencing, the instruments' sounds and the mixers, until told to
//! close, which it answers with what it sent and its timing.

use std::path::Path;
use std::sync::mpsc::Receiver;
use std::sync::{mpsc, Arc, Mutex};

use llamatron_core::data::Data;
use llamatron_midi::NOTE_ON;
use llamatron_plugin_host::shared_block::SharedBlock;
use llamatron_synthesis::dsp::{PlaySeed, MILLISECONDS_A_SECOND};

use crate::audio::player::{AudioCommand, AudioStream};
use crate::constants::wire::INSTRUMENTS_PER_PORT;
use crate::daemon::input_streams::InputStreams;
use crate::daemon::spectrum_reporter::SpectrumReporter;
use crate::daemon::{
    compiled_mixers, compiled_patch, fluid_failure, loaded_fluid, start_reporter, statistics_of,
    tell, DrumHitRequest, HitStore, OnBackendAnswer,
};
use crate::engine::metering::MeteredOutput;
use crate::engine::plugin_slot::PluginSlot;
use crate::engine::recording::RecordingTap;
use crate::engine::{InstrumentChange, MidiTarget};
use crate::mixers::OutsideSound;
use crate::protocol::answers::{BackendAnswer, BackendError, ClosingReport};
use crate::protocol::live::{
    LiveRequest, MeteredSound, OpenedPort, PlayedInput, PortKind, PortSound, SendTiming,
    SenderSetup, SoundOutput,
};
use crate::protocol::FluidSetup;
use crate::sender::engine::{SenderLoop, TimedEvent};
use crate::sender::outputs::{PortOutput, RecordedPort, Shared};
use crate::sender::{self, SenderCommand};

/// What opening made: the player, where a port needs sound, and the sender's engine.
struct OpenResult {
    player: Option<AudioStream>,
    hits: Arc<Mutex<HitStore>>,
    engine: SenderLoop,
    rate: f64,
    delay: f64,
}

/// The answer that a MIDI port could not be opened, and why.
#[cfg(not(target_os = "macos"))]
fn port_failure(problem: &impl ToString) -> BackendError {
    use crate::protocol::answers::BackendErrorKind;

    BackendError { kind: BackendErrorKind::Port, reason: problem.to_string() }
}

fn open(setup: &SenderSetup) -> Result<OpenResult, BackendError> {
    let wants_sound = setup.ports.iter().any(|port| port.kind != PortKind::Midi);
    let hits = Arc::new(Mutex::new(HitStore::default()));
    let mut player = if wants_sound {
        let started = AudioStream::start(&setup.output, &setup.buffer).map_err(|problem| {
            BackendError { kind: problem.failure_kind(), reason: problem.to_string() }
        })?;
        Some(started)
    } else {
        None
    };
    let (rate, delay) = player.as_ref().map_or((0.0, 0.0), |player| (player.rate, player.delay));
    let shared = player.as_ref().map(|player| Shared {
        commands: player.commands.clone(),
        hits: hits.clone(),
        delay,
        rate,
    });
    // Playback chooses the driver: timestamped where CoreMIDI is, immediate elsewhere.
    let scheduled = setup.driver != SendTiming::Immediate;
    let mut maker = OutputMaker {
        output: setup.output.clone(),
        scheduled,
        shared,
        #[cfg(target_os = "macos")]
        client: None,
    };
    let outputs: Vec<PortOutput> =
        setup.ports.iter().map(|port| maker.output(port)).collect::<Result<_, _>>()?;
    let plays_fluidsynth = outputs
        .iter()
        .any(|output| matches!(output, PortOutput::Outside { target: MidiTarget::FluidSynth, .. }));
    if let Some(player) = player.as_mut().filter(|_| plays_fluidsynth) {
        load_fluid(setup.fluid.as_ref(), player, rate)?;
    }
    let engine = SenderLoop::new(outputs, setup.driver, delay);
    Ok(OpenResult { player, hits, engine, rate, delay })
}

/// What turns each opened port into the output the sender sends through: where its sound goes, whether it stamps MIDI
/// with its time, what the sound card's ports share, and on macOS the one CoreMIDI client every MIDI port opens through.
struct OutputMaker {
    output: SoundOutput,
    scheduled: bool,
    shared: Option<Shared>,
    #[cfg(target_os = "macos")]
    client: Option<Arc<coremidi::Client>>,
}

impl OutputMaker {
    /// The output a port sends through, or why it could not be opened; a silent sender's MIDI and FluidSynth ports only
    /// record, so that it opens no port and loads no SoundFont.
    fn output(&mut self, port: &OpenedPort) -> Result<PortOutput, BackendError> {
        match (port.kind, &self.shared, &self.output) {
            (PortKind::BuiltIn { group }, Some(shared), _) => Ok(PortOutput::BuiltIn {
                first: group * INSTRUMENTS_PER_PORT,
                shared: shared.clone(),
            }),
            (PortKind::Plugin { slot }, Some(shared), _) => {
                Ok(PortOutput::Outside { target: MidiTarget::Plugin(slot), shared: shared.clone() })
            }
            (PortKind::Input { slot }, Some(shared), _) => {
                Ok(PortOutput::Outside { target: MidiTarget::Input(slot), shared: shared.clone() })
            }
            (_, _, SoundOutput::Silent) => {
                Ok(PortOutput::Recording(RecordedPort::new(&port.name, self.scheduled)))
            }
            (PortKind::FluidSynth, Some(shared), _) => {
                Ok(PortOutput::Outside { target: MidiTarget::FluidSynth, shared: shared.clone() })
            }
            _ => self.midi_output(&port.name),
        }
    }

    /// A MIDI port through CoreMIDI, its client made once for every port.
    #[cfg(target_os = "macos")]
    fn midi_output(&mut self, name: &str) -> Result<PortOutput, BackendError> {
        let client = match &self.client {
            Some(client) => client.clone(),
            None => {
                let made = sender::coremidi::client()?;
                self.client = Some(made.clone());
                made
            }
        };
        Ok(PortOutput::CoreMidi(sender::coremidi::CoreMidiOutput::open(client, name)?))
    }

    /// A MIDI port through midir, a generic path for systems without CoreMIDI.
    #[cfg(not(target_os = "macos"))]
    fn midi_output(&mut self, name: &str) -> Result<PortOutput, BackendError> {
        Ok(PortOutput::Midir(midir_port(name)?))
    }
}

#[cfg(not(target_os = "macos"))]
fn midir_port(name: &str) -> Result<midir::MidiOutputConnection, BackendError> {
    use llamatron_strings::text::fill;
    use llamatron_strings::{errors, named};

    use crate::constants::wire;
    let output =
        midir::MidiOutput::new(wire::LLAMATRON).map_err(|problem| port_failure(&problem))?;
    let found = output
        .ports()
        .into_iter()
        .find(|port| output.port_name(port).is_ok_and(|found| found == name))
        .ok_or_else(|| {
            port_failure(&named(
                errors::ERR_NO_SUCH_MIDI_DESTINATION,
                &[(fill::NAME, (name).to_string().into())],
            ))
        })?;
    output.connect(&found, wire::LLAMATRON).map_err(|problem| port_failure(&problem))
}

/// FluidSynth loaded where playback gave its settings, and handed to the player.
fn load_fluid(
    settings: Option<&FluidSetup>,
    player: &mut AudioStream,
    rate: f64,
) -> Result<(), BackendError> {
    let Some(settings) = settings else {
        return Ok(());
    };
    let fluid = loaded_fluid(settings, rate).map_err(|problem| fluid_failure(&problem))?;
    player.send(AudioCommand::Fluid(fluid));
    Ok(())
}

/// Serve as the sender until told to close or playback's side of the channel goes.
pub fn serve(answers: &OnBackendAnswer, requests: &Receiver<LiveRequest>) -> i32 {
    let Ok(LiveRequest::Open(setup)) = requests.recv() else {
        log::error!("the sender was not opened");
        return 1;
    };
    let opened = match open(&setup) {
        Ok(opened) => opened,
        Err(failure) => {
            log::error!("the sender could not open: {}", failure.reason);
            tell(answers, BackendAnswer::Failed(failure));
            return 1;
        }
    };
    log::info!(
        "sending to {} ports, notes held back {:.2} ms",
        setup.ports.len(),
        opened.delay * MILLISECONDS_A_SECOND
    );
    tell(answers, BackendAnswer::Ready { rate: opened.rate, delay: opened.delay });
    let OpenResult { mut player, hits, engine, rate, delay } = opened;
    let (reporting, closed_inbox) = mpsc::channel();
    let inputs = InputStreams::default();
    let reporter = player
        .as_ref()
        .map(|player| start_reporter(player, inputs.watched(), answers.clone(), closed_inbox));
    let (commands, inbox) = mpsc::channel();
    let thread = std::thread::spawn(move || sender::run(engine, &inbox, delay));
    let mut sender = SenderSession {
        ports: &setup.ports,
        player: &mut player,
        hits: &hits,
        rate,
        answers,
        spectrum: None,
        inputs,
    };
    let closed = take_until_closed(requests, &commands, &mut sender);
    drop(sender);
    drop(commands);
    let _ = thread.join();
    drop(reporting);
    if let Some(reporter) = reporter {
        let _ = reporter.join();
    }
    let statistics = player.as_ref().map(statistics_of);
    drop(player);
    if let Some(closed) = closed {
        tell(answers, BackendAnswer::Closed(ClosingReport { statistics, ..closed }));
    }
    log::info!("the sender closed");
    0
}

/// Act on playback's requests to an open sender until told to close or playback's side of the channel goes: the
/// sender's report of closing, none where the channel went first.
fn take_until_closed(
    requests: &Receiver<LiveRequest>,
    commands: &mpsc::Sender<SenderCommand>,
    sender: &mut SenderSession<'_>,
) -> Option<ClosingReport> {
    while let Ok(request) = requests.recv() {
        if matches!(request, LiveRequest::Close) {
            let (answered, answer_inbox) = mpsc::channel();
            let names = sender.ports.iter().map(|port| port.name.clone()).collect();
            let _ = commands.send(SenderCommand::Close(names, answered));
            return answer_inbox.recv().ok();
        }
        take(request, commands, sender);
    }
    None
}

/// What the daemon's reader has of an open sender: its ports, its player, the drums' hits, the sample rate, where its
/// answers go, the thread that tells the spectrum of an output, while one is metered, and the sound inputs open.
struct SenderSession<'a> {
    ports: &'a [OpenedPort],
    player: &'a mut Option<AudioStream>,
    hits: &'a Arc<Mutex<HitStore>>,
    rate: f64,
    answers: &'a OnBackendAnswer,
    spectrum: Option<SpectrumReporter>,
    inputs: InputStreams,
}

/// Act on one request from playback to an open sender, handing its thread what it is to do.
fn take(
    request: LiveRequest,
    commands: &mpsc::Sender<SenderCommand>,
    sender: &mut SenderSession<'_>,
) {
    let command = match request {
        LiveRequest::Start => SenderCommand::Start(None),
        LiveRequest::Add(events) => {
            warm_hits(&events, sender.ports, sender.hits, sender.rate);
            SenderCommand::Add(events)
        }
        LiveRequest::Forget { tag, after } => SenderCommand::Forget { tag, after },
        LiveRequest::StopTag(tag) => SenderCommand::StopTag(tag),
        LiveRequest::StopAll { kept } => SenderCommand::StopAll(kept),
        LiveRequest::Silence(channels) => SenderCommand::Silence(channels),
        LiveRequest::Sounds(sounds) => {
            set_sounds(&sounds, sender);
            return;
        }
        LiveRequest::Mixers(mixers) => {
            set_mixers(&mixers, sender);
            return;
        }
        LiveRequest::PlaySeed(seed) => {
            set_play_seed(seed, sender);
            return;
        }
        LiveRequest::Meter(sound) => {
            set_metered(sound, sender);
            return;
        }
        LiveRequest::Plugin { slot, block } => {
            set_plugin(slot, block.as_deref(), sender);
            return;
        }
        LiveRequest::Input { slot, input } => {
            set_input(slot, input.as_ref(), sender);
            return;
        }
        LiveRequest::Record(setup) => {
            let start = setup.as_ref().map_or(0.0, |setup| setup.start);
            let tap = setup.map(|setup| RecordingTap::start(setup.source, setup.recording));
            SenderCommand::Record { start, tap }
        }
        LiveRequest::Open(_) | LiveRequest::Close => {
            log::warn!("a sender request out of its place: an open after opening, or a close");
            return;
        }
    };
    let _ = commands.send(command);
}

/// Render now, on the reader, the drum hits a batch's notes on built-in ports will need, so that the sender's thread finds
/// each kept and never waits for one.
fn warm_hits(events: &[TimedEvent], ports: &[OpenedPort], hits: &Arc<Mutex<HitStore>>, rate: f64) {
    let Ok(mut hits) = hits.lock() else { return };
    for event in events {
        let Some(first) = ports.get(event.port).and_then(OpenedPort::first_instrument) else {
            continue;
        };
        if event.kind == NOTE_ON && event.value > 0 {
            let instrument = first + event.channel as usize;
            let struck = DrumHitRequest {
                instrument,
                pitch: event.number as f64,
                velocity: event.value as f64,
            };
            hits.hit(&struck, rate);
        }
    }
}

/// Give the drums' hits and the player a new play's seed, ahead of the sounds and mixers compiled from it.
fn set_play_seed(seed: PlaySeed, sender: &mut SenderSession<'_>) {
    if let Ok(mut hits) = sender.hits.lock() {
        hits.set_play_seed(seed);
    }
    if let Some(player) = sender.player.as_mut() {
        player.send(AudioCommand::PlaySeed(seed));
    }
}

/// The output of a port's channel; none for a MIDI port's, whose sound is made elsewhere and has no spectrum here.
fn channel_output(port: &OpenedPort, channel: usize) -> Option<MeteredOutput> {
    match port.kind {
        PortKind::BuiltIn { group } => {
            Some(MeteredOutput::Instrument(group * INSTRUMENTS_PER_PORT + channel))
        }
        PortKind::FluidSynth => Some(MeteredOutput::Outside(OutsideSound::FluidChannel(channel))),
        PortKind::Plugin { slot } => Some(MeteredOutput::Outside(OutsideSound::Plugin(slot))),
        PortKind::Input { slot } => Some(MeteredOutput::Outside(OutsideSound::Input(slot))),
        PortKind::Midi => None,
    }
}

/// Meter a sound, or nothing.
fn set_metered(metered: Option<MeteredSound>, sender: &mut SenderSession<'_>) {
    let Some(player) = sender.player.as_mut() else { return };
    let output = metered.and_then(|sound| match sound {
        MeteredSound::Channel { port, channel } => channel_output(sender.ports.get(port)?, channel),
        MeteredSound::Mixer(mixer) => Some(MeteredOutput::Mixer(mixer)),
    });
    let started =
        output.map(|output| SpectrumReporter::start(output, sender.rate, sender.answers.clone()));
    let (reporter, tap) = started.unzip();
    sender.spectrum = reporter;
    player.send(AudioCommand::Tap(tap));
}

/// Give the song's mixers their settings, compiled here and handed to the player.
fn set_mixers(mixers: &Data, sender: &mut SenderSession<'_>) {
    let Some(player) = sender.player.as_mut() else {
        return;
    };
    player.send(AudioCommand::Mixers(compiled_mixers(mixers, sender.rate)));
}

/// Put a plugin in a slot, its block opened here and handed to the player, or empty the slot; a block that cannot be
/// opened leaves the slot empty, its track silent.
fn set_plugin(slot: usize, block: Option<&Path>, sender: &mut SenderSession<'_>) {
    let Some(player) = sender.player.as_mut() else {
        return;
    };
    let opened = block.and_then(|block| {
        SharedBlock::open(block)
            .inspect_err(|problem| log::warn!("a plugin's block could not be opened: {problem}"))
            .ok()
    });
    let plugin = opened.map(|block| Box::new(PluginSlot::new(block)));
    player.send(AudioCommand::Plugin { slot, plugin });
}

/// Play a sound input in a slot, or nothing, telling playback where it cannot be opened, its track silent.
fn set_input(slot: usize, input: Option<&PlayedInput>, sender: &mut SenderSession<'_>) {
    let Some(player) = sender.player.as_mut() else {
        return;
    };
    if let Some(problem) = sender.inputs.play(slot, input, player) {
        tell(sender.answers, BackendAnswer::Input(problem));
    }
}

/// Give built-in ports' channels their sounds, compiled here, and end those with none, all handed to the player at once.
fn set_sounds(sounds: &[PortSound], sender: &mut SenderSession<'_>) {
    let SenderSession { ports, player, hits, rate, .. } = sender;
    let Some(player) = player.as_mut() else {
        return;
    };
    let mut changes = Vec::with_capacity(sounds.len());
    for sound in sounds {
        let Some(first) = ports.get(sound.port).and_then(OpenedPort::first_instrument) else {
            continue;
        };
        let number = first + sound.channel;
        let patch = sound.sound.as_ref().map(|sound| compiled_patch(sound, *rate));
        if let (Some(patch), Ok(mut hits)) = (&patch, hits.lock()) {
            hits.set_instrument(number, patch);
        }
        changes.push(InstrumentChange { number, patch });
    }
    player.send(AudioCommand::Instruments(changes));
}

#[cfg(test)]
mod tests {
    use llamatron_synthesis::synth::note_details::NoteDetails;

    use super::*;
    use crate::audio::output_buffer::OutputBuffer;
    use crate::daemon::BackendAnswers;
    use crate::engine::span::SPAN;
    use crate::protocol::answers::PortRecording;
    use crate::waiting::wait_for;

    /// A built-in port, a MIDI port and FluidSynth's, as a test names them; FluidSynth's library and SoundFont, which a
    /// silent sender never loads; a note's pitch and velocity; and its seconds, before the timeline starts, so that it
    /// is due when the sender takes it, and is sent before the sender takes the close after it, however late either is.
    const BUILT_IN: &str = "built-in";
    const MIDI_PORT: &str = "a MIDI port";
    const FLUIDSYNTH_PORT: &str = "FluidSynth";
    const NO_FILE: &str = "no such file";
    const FULL: f64 = 1.0;
    const PITCH: u8 = 60;
    const VELOCITY: u8 = 100;
    const DUE_ALREADY: f64 = -1.0;

    /// A silent sender plays its built-in port's sound on a clock of its own and only records its MIDI and FluidSynth
    /// ports, loading no FluidSynth: closing, it answers with the note each was sent and the chunks its stream played.
    #[test]
    fn a_silent_sender_plays_its_stream_and_records_its_midi_and_fluidsynth_ports() {
        let ports = vec![
            OpenedPort { name: BUILT_IN.to_string(), kind: PortKind::BuiltIn { group: 0 } },
            OpenedPort { name: MIDI_PORT.to_string(), kind: PortKind::Midi },
            OpenedPort { name: FLUIDSYNTH_PORT.to_string(), kind: PortKind::FluidSynth },
        ];
        let port_count = ports.len();
        let fluid =
            FluidSetup { library: NO_FILE.to_string(), soundfont: NO_FILE.to_string(), gain: FULL };
        let setup = SenderSetup {
            ports,
            driver: SendTiming::Timestamped,
            output: SoundOutput::Silent,
            buffer: Arc::new(OutputBuffer::new(SPAN)),
            fluid: Some(fluid),
        };
        let (requests, inbox) = mpsc::channel();
        let BackendAnswers { callback, receiver: answers } = BackendAnswers::default();
        let serving = std::thread::spawn(move || serve(&callback, &inbox));
        let note = |port| TimedEvent {
            seconds: DUE_ALREADY,
            tag: 0,
            port,
            channel: 0,
            kind: NOTE_ON,
            number: PITCH,
            value: VELOCITY,
            details: NoteDetails::default(),
        };
        requests.send(LiveRequest::Open(setup)).expect("the sender takes its ports");
        let opened = wait_for("the sender to open", || answers.try_recv().ok());
        assert!(matches!(opened, BackendAnswer::Ready { .. }), "{opened:?}");
        for request in [
            LiveRequest::Start,
            LiveRequest::Add((0..port_count).map(note).collect()),
            LiveRequest::Close,
        ] {
            requests.send(request).expect("the sender takes a request");
        }
        let closed = wait_for("the sender to close", || answers.try_recv().ok());
        let BackendAnswer::Closed(report) = closed else {
            panic!("the sender answers its close, not {closed:?}");
        };
        assert_eq!(serving.join().expect("the sender ends"), 0);
        let note_on = vec![NOTE_ON, PITCH, VELOCITY];
        for port in [MIDI_PORT, FLUIDSYNTH_PORT] {
            let recorded = report.recordings.iter().find(|recording| recording.port == port);
            let sent = recorded.map(|PortRecording { sent, .. }| sent.iter().map(|item| &item.1));
            assert!(sent.is_some_and(|mut sent| sent.any(|bytes| *bytes == note_on)), "{port}");
        }
        assert!(report.statistics.is_some_and(|statistics| statistics.chunks > 0));
    }
}
