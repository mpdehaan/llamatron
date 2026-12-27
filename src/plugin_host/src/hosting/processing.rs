// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One span played through the plugin: the span's MIDI as VST3 note events at their samples, its controllers, pitch
//! bend and channel pressure as changes of the parameters the plugin's MIDI mapping names, its timing as the process
//! context, the span's sound going in given to an effect's main input, and the plugin's main output written into the
//! shared block's two channels. The values a person set in the plugin's window go in with the span too.
//!
//! Controllers reach a VST3 plugin only through its MIDI mapping, read once on the main thread, as Ardour's
//! `VST3PI::setup_midi_mapping` and its process (`libs/ardour/vst3_plugin.cc`, GPL-2.0-or-later) do.

#![expect(
    unsafe_code,
    reason = "the plugin's processing is called through VST3's C interfaces, each block saying why it is sound"
)]

use llamatron_midi::{
    CHANNEL_MASK, CHANNEL_PRESSURE, CONTROL_CHANGE, DATA_TOP, ENDING_CONTROLS, KIND_MASK, NOTE_OFF,
    NOTE_ON, PITCH_BEND,
};
use llamatron_plugin_host::commands::ProcessingMode;
use llamatron_plugin_host::shared_block::{SpanEvent, SpanInput, BLOCK_CAPACITY};
use vst3::Steinberg::kResultOk;
use vst3::Steinberg::Vst::ControllerNumbers_::{kAfterTouch, kPitchBend};
use vst3::Steinberg::Vst::Event_::EventTypes_::{kNoteOffEvent, kNoteOnEvent};
use vst3::Steinberg::Vst::ProcessContext_::StatesAndFlags_::{
    kPlaying, kProjectTimeMusicValid, kTempoValid,
};
use vst3::Steinberg::Vst::{
    AudioBusBuffers, AudioBusBuffers__type0, Event, Event__type0, IAudioProcessor,
    IAudioProcessorTrait, IEditController, IEventList, IMidiMapping, IMidiMappingTrait,
    IParameterChanges, NoteOffEvent, NoteOnEvent, ParamID, ProcessContext, ProcessData,
    ProcessModes_, SymbolicSampleSizes_,
};
use vst3::{ComPtr, ComWrapper};

use super::edited_parameters::EditedParameters;
use super::host_interfaces::{EventList, ParameterChanges};
use crate::hosting::constants::{
    MAPPED_CONTROLLERS, MIDI_CHANNELS, MOST_EDITS_A_SPAN, PITCH_BEND_TOP, SEVEN_BITS,
};

/// A note's ID where the host gives none.
const NO_NOTE_ID: i32 = -1;
/// What two sides are each scaled by to make their average.
const HALF: f32 = 0.5;

/// The playing of spans through one plugin, on the process's audio thread.
pub(crate) struct SpanPlayer {
    processor: ComPtr<IAudioProcessor>,
    mode: ProcessingMode,
    sample_rate: f64,
    /// The parameter each channel's controller is mapped to, where the plugin maps it.
    mapping: Vec<[Option<ParamID>; MAPPED_CONTROLLERS]>,
    events: ComWrapper<EventList>,
    changes: ComWrapper<ParameterChanges>,
    /// Channels for every input bus, the main input's first given the span's sound and the rest silent, and room for
    /// every output channel past the main pair, with their pointers and buses made once, so that a span allocates
    /// nothing; the input buses' channels come first.
    rooms: Vec<Vec<f32>>,
    /// How many channels the main input bus has: two for a stereo effect, none for a synth with no audio input.
    main_input_channels: usize,
    _input_pointers: Vec<Vec<*mut f32>>,
    output_pointers: Vec<Vec<*mut f32>>,
    input_buses: Vec<AudioBusBuffers>,
    output_buses: Vec<AudioBusBuffers>,
    played: i64,
    /// The notes turned on and not yet off, a bit for each note number of each channel, so that all notes off and all
    /// sound off, which VST3 has no event for, end each of them.
    notes_on: [u128; MIDI_CHANNELS as usize],
}

/// The rooms and pointers of every bus of one direction.
struct BusRooms {
    rooms: Vec<Vec<f32>>,
    pointers: Vec<Vec<*mut f32>>,
}

impl BusRooms {
    /// A room of a span's length for every channel of every bus.
    fn new(channels: &[usize]) -> BusRooms {
        let mut rooms: Vec<Vec<f32>> = channels
            .iter()
            .flat_map(|count| (0..*count).map(|_| vec![0.0; BLOCK_CAPACITY]))
            .collect();
        let every_pointer: Vec<*mut f32> = rooms.iter_mut().map(|room| room.as_mut_ptr()).collect();
        let mut pointers = Vec::with_capacity(channels.len());
        let mut first = 0;
        for count in channels {
            pointers.push(every_pointer[first..first + count].to_vec());
            first += count;
        }
        BusRooms { rooms, pointers }
    }
}

// SAFETY: the player is made on the main thread and then moved whole to the audio thread, which alone uses it;
// VST3 allows process to be called on a thread of the host's choosing.
unsafe impl Send for SpanPlayer {}

impl SpanPlayer {
    /// A player for a plugin's processor, its controller's MIDI mapping read now, and its buses' channels.
    pub(crate) fn new(
        processor: ComPtr<IAudioProcessor>,
        controller: Option<&ComPtr<IEditController>>,
        buses: &(Vec<usize>, Vec<usize>),
        setup: (f64, ProcessingMode),
    ) -> SpanPlayer {
        let inputs = BusRooms::new(&buses.0);
        let outputs = BusRooms::new(&buses.1);
        let mut input_pointers = inputs.pointers;
        let mut output_pointers = outputs.pointers;
        let input_buses = bus_buffers(&mut input_pointers);
        let output_buses = bus_buffers(&mut output_pointers);
        SpanPlayer {
            processor,
            mode: setup.1,
            sample_rate: setup.0,
            mapping: midi_mapping(controller),
            events: ComWrapper::new(EventList::new()),
            changes: ComWrapper::new(ParameterChanges::new()),
            rooms: inputs.rooms.into_iter().chain(outputs.rooms).collect(),
            main_input_channels: buses.0.first().copied().unwrap_or(0),
            _input_pointers: input_pointers,
            output_pointers,
            input_buses,
            output_buses,
            played: 0,
            notes_on: [0; MIDI_CHANNELS as usize],
        }
    }

    /// Point the main output's first two channels at the span's two channels, silent until the plugin writes them.
    fn point_main_output(&mut self, left: &mut [f32], right: &mut [f32]) {
        left.fill(0.0);
        right.fill(0.0);
        if let Some(main) = self.output_pointers.first_mut() {
            for (pointer, channel) in main.iter_mut().zip([left.as_mut_ptr(), right.as_mut_ptr()]) {
                *pointer = channel;
            }
        }
    }

    /// Give the main input the span's sound: each side to its channel, or both sides' average to a mono input.
    fn fill_main_input(&mut self, (left, right): (&[f32], &[f32]), frames: usize) {
        let sides = [left, right];
        match self.main_input_channels {
            0 => {}
            1 => {
                let room = &mut self.rooms[0][..frames];
                for (index, sample) in room.iter_mut().enumerate() {
                    let side = |side: &[f32]| side.get(index).copied().unwrap_or(0.0);
                    *sample = (side(left) + side(right)) * HALF;
                }
            }
            _ => {
                for (room, side) in self.rooms.iter_mut().zip(sides) {
                    let given = side.len().min(frames);
                    room[..given].copy_from_slice(&side[..given]);
                    room[given..frames].fill(0.0);
                }
            }
        }
    }

    /// Whether the main output has one channel only, which is then heard on both sides.
    fn is_main_output_mono(&self) -> bool {
        self.output_pointers.first().is_some_and(|main| main.len() == 1)
    }

    /// Play one span: the edits in the plugin's window and its events in, the main output's two channels out.
    pub(crate) fn play(
        &mut self,
        input: &SpanInput<'_>,
        edits: &EditedParameters,
        (left, right): (&mut [f32], &mut [f32]),
    ) {
        let told = self.start_changes(edits);
        for event in input.events {
            self.add_event(event);
        }
        let frames = input.frames.min(BLOCK_CAPACITY).min(left.len()).min(right.len());
        self.fill_main_input(input.sound, frames);
        self.point_main_output(left, right);
        let mut context = self.context(input);
        let mut data = ProcessData {
            numSamples: frames as i32,
            numInputs: self.input_buses.len() as i32,
            numOutputs: self.output_buses.len() as i32,
            inputs: self.input_buses.as_mut_ptr(),
            outputs: self.output_buses.as_mut_ptr(),
            processContext: &mut context,
            ..self.changes_alone()
        };
        // SAFETY: the processor is live and processing; every pointer in data points at buffers, lists and a context
        // that live through the call, each channel having room for the span's frames.
        let result = unsafe { self.processor.process(&mut data) };
        edits.finish(told);
        if result != kResultOk {
            left.fill(0.0);
            right.fill(0.0);
        } else if self.is_main_output_mono() {
            right.copy_from_slice(left);
        }
        self.played += frames as i64;
    }

    /// Tell the plugin of every edit in its window between two spans, by VST3's call that has parameter changes and no
    /// samples.
    pub(crate) fn tell_edits(&mut self, edits: &EditedParameters) {
        while edits.is_waiting() {
            let told = self.start_changes(edits);
            let mut data = self.changes_alone();
            // SAFETY: the processor is live and processing; the lists in data live through the call, and it has no
            // buses, no samples and no context.
            unsafe { self.processor.process(&mut data) };
            edits.finish(told);
        }
    }

    /// Start a span with no events and the edits in the plugin's window as its changes, at its first sample; how many
    /// edits the plugin has been told of once it has played them.
    fn start_changes(&self, edits: &EditedParameters) -> u64 {
        self.events.clear();
        self.changes.clear();
        edits.take(MOST_EDITS_A_SPAN, |id, value| self.changes.add(id, 0, value))
    }

    /// What the plugin is given to process where it is given its parameter changes and events alone.
    fn changes_alone(&self) -> ProcessData {
        ProcessData {
            processMode: match self.mode {
                ProcessingMode::Realtime => ProcessModes_::kRealtime as i32,
                ProcessingMode::Offline => ProcessModes_::kOffline as i32,
            },
            symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
            numSamples: 0,
            numInputs: 0,
            numOutputs: 0,
            inputs: std::ptr::null_mut(),
            outputs: std::ptr::null_mut(),
            inputParameterChanges: self
                .changes
                .as_com_ref::<IParameterChanges>()
                .map_or(std::ptr::null_mut(), |changes| changes.as_ptr()),
            outputParameterChanges: std::ptr::null_mut(),
            inputEvents: self
                .events
                .as_com_ref::<IEventList>()
                .map_or(std::ptr::null_mut(), |events| events.as_ptr()),
            outputEvents: std::ptr::null_mut(),
            processContext: std::ptr::null_mut(),
        }
    }

    /// The span's place in the song, as VST3's process context.
    fn context(&self, input: &SpanInput<'_>) -> ProcessContext {
        // SAFETY: ProcessContext is plain data, valid zeroed, every field not set below meaning "not given".
        let mut context: ProcessContext = unsafe { std::mem::zeroed() };
        context.state = kTempoValid | kProjectTimeMusicValid;
        if input.timing.playing != 0 {
            context.state |= kPlaying;
        }
        context.sampleRate = self.sample_rate;
        context.projectTimeSamples = input.timing.sample;
        context.continousTimeSamples = self.played;
        context.projectTimeMusic = input.timing.quarter_notes;
        context.tempo = input.timing.tempo;
        context
    }

    /// Add one MIDI message of the span, as a note event or a mapped parameter's change; all notes off and all sound off
    /// as a note off for each note of the channel that is on.
    fn add_event(&mut self, event: &SpanEvent) {
        let [status, first, second] = event.bytes;
        let channel = status & CHANNEL_MASK;
        let offset = event.offset as i32;
        let at = EventPlace { channel, offset };
        match status & KIND_MASK {
            NOTE_ON if second > 0 => {
                self.mark_note_on(channel, first);
                self.events.push(note_on(offset, channel, first, second));
            }
            NOTE_ON | NOTE_OFF => {
                self.mark_note_off(channel, first);
                self.events.push(note_off(offset, channel, first, second));
            }
            CONTROL_CHANGE if ENDING_CONTROLS.contains(&first) => self.end_every_note(at),
            CONTROL_CHANGE => self.change(at, usize::from(first), scaled(second, DATA_TOP)),
            PITCH_BEND => {
                let bend = u16::from(second) << SEVEN_BITS | u16::from(first);
                self.change(at, kPitchBend as usize, f64::from(bend) / f64::from(PITCH_BEND_TOP));
            }
            CHANNEL_PRESSURE => self.change(at, kAfterTouch as usize, scaled(first, DATA_TOP)),
            _ => {}
        }
    }

    /// Record a note of a channel as on.
    fn mark_note_on(&mut self, channel: u8, pitch: u8) {
        if let Some(notes) = self.notes_on.get_mut(usize::from(channel)) {
            *notes |= note_bit(pitch);
        }
    }

    /// Record a note of a channel as off.
    fn mark_note_off(&mut self, channel: u8, pitch: u8) {
        if let Some(notes) = self.notes_on.get_mut(usize::from(channel)) {
            *notes &= !note_bit(pitch);
        }
    }

    /// End every note of a channel that is on, each by a note off at the message's sample.
    fn end_every_note(&mut self, at: EventPlace) {
        let Some(notes) = self.notes_on.get_mut(usize::from(at.channel)) else { return };
        let on = std::mem::take(notes);
        for pitch in (0..u128::BITS as u8).filter(|pitch| on >> pitch & 1 == 1) {
            self.events.push(note_off(at.offset, at.channel, pitch, 0));
        }
    }

    /// A change of the parameter a channel's controller is mapped to, where it is mapped.
    fn change(&self, at: EventPlace, controller: usize, value: f64) {
        let channel = self.mapping.get(usize::from(at.channel));
        if let Some(parameter) =
            channel.and_then(|channel| channel.get(controller)).copied().flatten()
        {
            self.changes.add(parameter, at.offset, value);
        }
    }
}

/// A note number's bit among a channel's notes that are on; none past the last note number.
fn note_bit(pitch: u8) -> u128 {
    1u128.checked_shl(u32::from(pitch)).unwrap_or(0)
}

/// Where a MIDI message is: its channel and its sample in the span.
#[derive(Clone, Copy)]
struct EventPlace {
    channel: u8,
    offset: i32,
}

/// A data byte as a value from 0 to 1.
fn scaled(value: u8, top: u8) -> f64 {
    f64::from(value) / f64::from(top)
}

fn note_on(offset: i32, channel: u8, pitch: u8, velocity: u8) -> Event {
    let mut event = blank_event(offset, kNoteOnEvent);
    event.__field0 = Event__type0 {
        noteOn: NoteOnEvent {
            channel: i16::from(channel),
            pitch: i16::from(pitch),
            tuning: 0.0,
            velocity: scaled(velocity, DATA_TOP) as f32,
            length: 0,
            noteId: NO_NOTE_ID,
        },
    };
    event
}

fn note_off(offset: i32, channel: u8, pitch: u8, velocity: u8) -> Event {
    let mut event = blank_event(offset, kNoteOffEvent);
    event.__field0 = Event__type0 {
        noteOff: NoteOffEvent {
            channel: i16::from(channel),
            pitch: i16::from(pitch),
            velocity: scaled(velocity, DATA_TOP) as f32,
            noteId: NO_NOTE_ID,
            tuning: 0.0,
        },
    };
    event
}

/// An event of a type at a sample, its fields to be filled.
fn blank_event(offset: i32, kind: u32) -> Event {
    // SAFETY: Event is plain data, valid zeroed.
    let mut event: Event = unsafe { std::mem::zeroed() };
    event.sampleOffset = offset;
    event.r#type = kind as u16;
    event
}

/// Each channel's controllers' parameters, read from the controller's MIDI mapping.
fn midi_mapping(
    controller: Option<&ComPtr<IEditController>>,
) -> Vec<[Option<ParamID>; MAPPED_CONTROLLERS]> {
    let mapping = controller.and_then(|controller| controller.cast::<IMidiMapping>());
    (0..MIDI_CHANNELS)
        .map(|channel| {
            std::array::from_fn(|number| {
                let mapping = mapping.as_ref()?;
                let mut parameter: ParamID = 0;
                // SAFETY: the mapping is live, read on the main thread, and writes one ID into the room given.
                let found = unsafe {
                    mapping.getMidiControllerAssignment(0, channel, number as i16, &mut parameter)
                };
                (found == kResultOk).then_some(parameter)
            })
        })
        .collect()
}

/// The buses' buffers, each pointing at its channel pointers.
fn bus_buffers(pointers: &mut [Vec<*mut f32>]) -> Vec<AudioBusBuffers> {
    pointers
        .iter_mut()
        .map(|channels| AudioBusBuffers {
            numChannels: channels.len() as i32,
            silenceFlags: 0,
            __field0: AudioBusBuffers__type0 { channelBuffers32: channels.as_mut_ptr() },
        })
        .collect()
}
