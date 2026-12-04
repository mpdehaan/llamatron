// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The daemon as the real-time sender, `llamatron-backend send`: the tracker's player hands it every event of what plays,
//! and it sends each on time through the MIDI ports, the built-in synths and FluidSynth, all in this one process.
//!
//! The first message opens it: `["open", {ports, recording, driver, block, device, fluid}]`, each port `[name, kind,
//! group]` of the kinds `midi`, `built_in` (with its group of sixteen instruments) and `fluidsynth`. The sound card's stream
//! opens only where a built-in or FluidSynth port asks for it, and never when recording, which keeps what would be sent for
//! the tests. It answers `["ready", rate, delay]` or `["failed", problem, detail]`, then takes `start`, `add` (records, as
//! the tracker packs them), `forget`, `stop_tag`, `stop_all`, `silence`, `sounds` and `close`, which it answers with
//! `["closed", started, recordings, statistics]`.

use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Arc, Mutex};

use llamatron_names::wire::{self, INSTRUMENTS_PER_PORT};
use rmpv::Value;

use crate::audio::player::{Command, Player};
use crate::daemon::{
    item, kind_of, start_reporter, statistics_of, tell, HitStore, Output as Answer, Struck,
};
use crate::fluid::Fluid;
use crate::instrument::patch::Patch;
use crate::mixers::Mixers;
use crate::protocol::values::{as_number, field, list, truth, word};
use crate::protocol::{self, message};
use crate::sender::engine::{SenderEngine, NOTE_ON};
use crate::sender::outputs::{Output, Shared};
use crate::sender::{self, Closed, SenderCommand};

/// Where each field stands in the tracker's lists: a port's group after its name and kind, FluidSynth's gain after its
/// library and SoundFont, a forget's time after its tag, and an instrument's sound after its port and channel.
const PORT_GROUP_PLACE: usize = 2;
const FLUID_GAIN_PLACE: usize = 2;
const FORGET_AFTER_PLACE: usize = 2;
const SOUND_PLACE: usize = 2;

const DEFAULT_BLOCK: f64 = 128.0;

/// A port as the tracker names it: its name, its kind, and a built-in port's group.
struct Port {
    name: String,
    kind: String,
    group: usize,
}

fn ports_of(opened: &Value) -> Vec<Port> {
    list(opened, wire::PORTS)
        .iter()
        .filter_map(|port| {
            let items = port.as_array()?;
            let name = items.first()?.as_str()?.to_string();
            let kind = items
                .get(1)
                .and_then(Value::as_str)
                .unwrap_or(wire::MIDI)
                .to_string();
            let group = items
                .get(PORT_GROUP_PLACE)
                .and_then(as_number)
                .unwrap_or(0.0) as usize;
            Some(Port { name, kind, group })
        })
        .collect()
}

/// What opening made: the player, where a port needs sound, and the sender's engine.
struct Opened {
    player: Option<Player>,
    hits: Arc<Mutex<HitStore>>,
    engine: SenderEngine,
    rate: f64,
    delay: f64,
}

/// Why opening failed: the problem's word for the tracker and what it was.
struct Failed(&'static str, String);

fn open(opened: &Value) -> Result<Opened, Failed> {
    let ports = ports_of(opened);
    let recording_unless_asked = false;
    let recording = truth(opened, wire::RECORDING, recording_unless_asked);
    // The tracker chooses the driver, as before: timestamped where CoreMIDI is, immediate elsewhere.
    let scheduled = word(opened, wire::DRIVER, wire::TIMESTAMPED) != wire::IMMEDIATE;
    let wants_sound = !recording
        && ports
            .iter()
            .any(|port| port.kind == wire::BUILT_IN || port.kind == wire::FLUIDSYNTH);
    let hits = Arc::new(Mutex::new(HitStore::default()));
    let mut player = None;
    let (mut rate, mut delay) = (0.0, 0.0);
    if wants_sound {
        let block = protocol::values::number(opened, wire::BLOCK, DEFAULT_BLOCK) as usize;
        let device = field(opened, wire::DEVICE).and_then(Value::as_str);
        let started = Player::start(block, device)
            .map_err(|problem| Failed(problem.code(), problem.to_string()))?;
        rate = started.rate;
        delay = started.delay;
        player = Some(started);
    }
    let plays_fluidsynth = ports.iter().any(|port| port.kind == wire::FLUIDSYNTH);
    if let Some(player) = player.as_mut().filter(|_| plays_fluidsynth) {
        load_fluid(opened, player, rate)?;
    }
    let shared = player.as_ref().map(|player| Shared {
        commands: player.commands.clone(),
        hits: hits.clone(),
        delay,
        rate,
    });
    let mut outputs = Vec::with_capacity(ports.len());
    #[cfg(target_os = "macos")]
    let mut client: Option<Arc<coremidi::Client>> = None;
    for port in &ports {
        let output = match (recording, port.kind.as_str(), &shared) {
            (true, _, _) => Output::Recording {
                sent: Vec::new(),
                scheduled,
            },
            (false, wire::BUILT_IN, Some(shared)) => Output::BuiltIn {
                first: port.group * INSTRUMENTS_PER_PORT,
                shared: shared.clone(),
            },
            (false, wire::FLUIDSYNTH, Some(shared)) => Output::Fluid {
                shared: shared.clone(),
            },
            #[cfg(target_os = "macos")]
            _ => {
                let made = match &client {
                    Some(made) => made.clone(),
                    None => {
                        let made = sender::coremidi::client()
                            .map_err(|problem| Failed(wire::PORT, problem.to_string()))?;
                        client = Some(made.clone());
                        made
                    }
                };
                let opened = sender::coremidi::CoreMidiOutput::open(made, &port.name);
                Output::CoreMidi(opened.map_err(|problem| Failed(wire::PORT, problem.to_string()))?)
            }
            #[cfg(not(target_os = "macos"))]
            _ => Output::Midir(midir_port(&port.name)?),
        };
        outputs.push(output);
    }
    Ok(Opened {
        player,
        hits,
        engine: SenderEngine::new(outputs, scheduled),
        rate,
        delay,
    })
}

#[cfg(not(target_os = "macos"))]
fn midir_port(name: &str) -> Result<midir::MidiOutputConnection, Failed> {
    use llamatron_names::fill;
    use llamatron_strings::{errors, named};
    let output = midir::MidiOutput::new(wire::LLAMATRON)
        .map_err(|problem| Failed(wire::PORT, problem.to_string()))?;
    let found = output
        .ports()
        .into_iter()
        .find(|port| {
            output
                .port_name(port)
                .is_ok_and(|found| found == name || found.starts_with(name))
        })
        .ok_or_else(|| {
            Failed(
                wire::PORT,
                named(
                    errors::ERR_NO_SUCH_MIDI_DESTINATION,
                    &[(fill::NAME, (name).to_string().into())],
                ),
            )
        })?;
    output
        .connect(&found, wire::LLAMATRON)
        .map_err(|problem| Failed(wire::PORT, problem.to_string()))
}

fn load_fluid(opened: &Value, player: &mut Player, rate: f64) -> Result<(), Failed> {
    let Some(given) = field(opened, wire::FLUID).and_then(Value::as_array) else {
        return Ok(());
    };
    let text = |place: usize| given.get(place).and_then(Value::as_str).unwrap_or("");
    let gain = given
        .get(FLUID_GAIN_PLACE)
        .and_then(as_number)
        .unwrap_or(super::FLUID_GAIN);
    let fluid = Fluid::load(text(0), text(1), rate, gain)
        .map_err(|problem| Failed(wire::FLUIDSYNTH, problem.to_string()))?;
    log::info!("FluidSynth ready with {}", text(1));
    player.send(Command::Fluid(Box::new(fluid)));
    Ok(())
}

/// Serve as the sender until told to close or the input ends.
pub fn serve(answer: &Answer, input: &mut dyn protocol::Inbox) -> i32 {
    let first = match input.next_message() {
        Ok(Some(first)) if kind_of(&first) == wire::OPEN => first,
        _ => {
            log::error!("the sender was not opened");
            return 1;
        }
    };
    let ports: Vec<Port> = ports_of(item(&first, 1).unwrap_or(&Value::Nil));
    let opened = match open(item(&first, 1).unwrap_or(&Value::Nil)) {
        Ok(opened) => opened,
        Err(Failed(problem, detail)) => {
            log::error!("the sender could not open: {detail}");
            tell(
                answer,
                &message(wire::FAILED, vec![problem.into(), detail.into()]),
            );
            return 1;
        }
    };
    log::info!(
        "sending to {} ports, notes held back {:.2} ms",
        ports.len(),
        opened.delay * crate::dsp::MILLISECONDS_A_SECOND
    );
    tell(
        answer,
        &message(wire::READY, vec![opened.rate.into(), opened.delay.into()]),
    );
    let Opened {
        mut player,
        hits,
        engine,
        rate,
        delay,
    } = opened;
    let reporting = Arc::new(AtomicBool::new(true));
    let reporter = player
        .as_ref()
        .map(|player| start_reporter(player, answer.clone(), reporting.clone()));
    let (commands, inbox) = mpsc::channel();
    let thread = std::thread::spawn(move || sender::run(engine, &inbox, delay));
    let mut closed = None;
    let mut sender = OpenSender {
        ports: &ports,
        player: &mut player,
        hits: &hits,
        rate,
    };
    loop {
        let received = match input.next_message() {
            Ok(Some(received)) => received,
            Ok(None) => break,
            Err(problem) => {
                log::error!("could not read the tracker's message: {problem}");
                break;
            }
        };
        if kind_of(&received) == wire::CLOSE {
            let (answered, answer_inbox) = mpsc::channel();
            let _ = commands.send(SenderCommand::Close(answered));
            closed = answer_inbox.recv().ok();
            break;
        }
        take(&received, &commands, &mut sender);
    }
    drop(commands);
    let _ = thread.join();
    reporting.store(false, std::sync::atomic::Ordering::Relaxed);
    if let Some(reporter) = reporter {
        let _ = reporter.join();
    }
    let statistics = player.as_ref().map(statistics_of).unwrap_or(Value::Nil);
    if let Some(player) = player.as_mut() {
        player.stop();
    }
    drop(player);
    if let Some(closed) = closed {
        tell(answer, &closed_message(&closed, &ports, statistics));
    }
    log::info!("the sender closed");
    0
}

/// What the daemon's reader keeps of an open sender: its ports, its player, the drums' hits and the sample rate.
struct OpenSender<'a> {
    ports: &'a [Port],
    player: &'a mut Option<Player>,
    hits: &'a Arc<Mutex<HitStore>>,
    rate: f64,
}

/// Act on one message from the tracker to an open sender, handing its thread what it is to do.
fn take(received: &Value, commands: &mpsc::Sender<SenderCommand>, sender: &mut OpenSender<'_>) {
    let number = |place: usize| item(received, place).and_then(as_number);
    let command = match kind_of(received) {
        wire::START => SenderCommand::Start(number(1)),
        wire::ADD => {
            let events =
                sender::events_of(item(received, 1).and_then(Value::as_slice).unwrap_or(&[]));
            warm_hits(&events, sender.ports, sender.hits, sender.rate);
            SenderCommand::Add(events)
        }
        wire::FORGET => SenderCommand::Forget {
            tag: number(1).unwrap_or(0.0) as u32,
            after: number(FORGET_AFTER_PLACE).unwrap_or(0.0),
        },
        wire::STOP_TAG => SenderCommand::StopTag(number(1).unwrap_or(0.0) as u32),
        wire::STOP_ALL => SenderCommand::StopAll,
        wire::SILENCE => SenderCommand::Silence(pairs_of(item(received, 1))),
        wire::SOUNDS => {
            set_sounds(item(received, 1), sender);
            return;
        }
        wire::MIXERS => {
            set_mixers(item(received, 1), sender);
            return;
        }
        other => {
            log::warn!("a sender message of a kind the daemon does not know: {other}");
            return;
        }
    };
    let _ = commands.send(command);
}

/// Render now, on the reader, the drum hits a batch's notes on built-in ports will need, so that the sender's thread finds
/// each kept and never waits for one.
fn warm_hits(
    events: &[sender::engine::Sent],
    ports: &[Port],
    hits: &Arc<Mutex<HitStore>>,
    rate: f64,
) {
    let Ok(mut hits) = hits.lock() else { return };
    for event in events {
        let Some(port) = ports.get(event.port) else {
            continue;
        };
        if port.kind == wire::BUILT_IN && event.kind == NOTE_ON && event.value > 0 {
            let instrument = port.group * INSTRUMENTS_PER_PORT + event.channel as usize;
            let struck = Struck {
                instrument,
                pitch: event.number as f64,
                velocity: event.value as f64,
            };
            hits.hit(&struck, rate);
        }
    }
}

/// Give the song's mixers their settings, compiled here and handed to the player.
fn set_mixers(given: Option<&Value>, sender: &mut OpenSender<'_>) {
    let Some(player) = sender.player.as_mut() else {
        return;
    };
    let mixers = Mixers::compiled(given.unwrap_or(&Value::Nil), sender.rate);
    player.send(Command::Mixers(Box::new(mixers)));
}

/// Give built-in ports' channels their sounds, each (port's place, channel, spec), compiled here and handed to the player.
fn set_sounds(given: Option<&Value>, sender: &mut OpenSender<'_>) {
    let OpenSender {
        ports,
        player,
        hits,
        rate,
    } = sender;
    let Some(player) = player.as_mut() else {
        return;
    };
    for sound in given
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        let Some(items) = sound.as_array() else {
            continue;
        };
        let place = items.first().and_then(as_number).unwrap_or(-1.0);
        let channel = items.get(1).and_then(as_number).unwrap_or(0.0) as usize;
        let Some(port) = ports
            .get(place as usize)
            .filter(|port| port.kind == wire::BUILT_IN && place >= 0.0)
        else {
            continue;
        };
        let number = port.group * INSTRUMENTS_PER_PORT + channel;
        let patch = Box::new(Patch::compiled(
            items.get(SOUND_PLACE).unwrap_or(&Value::Nil),
            *rate,
        ));
        if let Ok(mut hits) = hits.lock() {
            hits.set_instrument(number, &patch);
        }
        player.send(Command::Instrument { number, patch });
    }
}

fn pairs_of(value: Option<&Value>) -> Vec<(usize, u8)> {
    value
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .filter_map(|pair| {
            let items = pair.as_array()?;
            Some((
                as_number(items.first()?)? as usize,
                as_number(items.get(1)?)? as u8,
            ))
        })
        .collect()
}

fn closed_message(closed: &Closed, ports: &[Port], statistics: Value) -> Value {
    let started = closed.started.map(Value::from).unwrap_or(Value::Nil);
    let recordings: Vec<(Value, Value)> = ports
        .iter()
        .zip(closed.recordings.iter())
        .map(|(port, sent)| {
            let items = sent
                .iter()
                .map(|(moment, data)| {
                    Value::Array(vec![
                        Value::from(*moment),
                        Value::Array(data.iter().map(|byte| Value::from(*byte)).collect()),
                    ])
                })
                .collect();
            (Value::from(port.name.as_str()), Value::Array(items))
        })
        .collect();
    message(
        wire::CLOSED,
        vec![started, Value::Map(recordings), statistics],
    )
}
