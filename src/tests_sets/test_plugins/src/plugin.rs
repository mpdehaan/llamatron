// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The test plugins' VST3 plugin: a synth that plays a sine for each note, writing down each note it receives, its sound
//! late by the delay it reports, at a level its state stores, MIDI's channel volume moves and its window sets as it is
//! asked for; or an effect that passes
//! its input on at that level, late by the delay it reports, and silence while the host has its main input off; either
//! one, given a level below silence, ends its process
//! at its next span, as a plugin that crashes does. One
//! object is the component, the processor and the controller, as VST3 allows, after the vst3 crate's gain example
//! (MIT OR Apache-2.0, Micah Johnston).

#![expect(
    unsafe_code,
    reason = "the test plugins implements VST3's C interfaces and exports its entry functions, each block saying why it is sound"
)]

use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use core_foundation::base::TCFType;
use core_foundation::bundle::{CFBundle, CFBundleRef};
use vst3::Steinberg::Vst::Event_::EventTypes_::{kNoteOffEvent, kNoteOnEvent};
use vst3::Steinberg::Vst::{
    BusDirection, BusDirections_, BusInfo, BusInfo_::BusFlags_, BusTypes_, CtrlNumber,
    IAudioProcessor, IAudioProcessorTrait, IComponent, IComponentHandler, IComponentHandlerTrait,
    IComponentTrait, IEditController, IEditControllerTrait, IEventListTrait, IMidiMapping,
    IMidiMappingTrait, IParamValueQueueTrait, IParameterChangesTrait, IoMode, MediaType,
    MediaTypes_, ParamID, ParamValue, ParameterInfo, ProcessData, ProcessSetup, RestartFlags_,
    RoutingInfo, SpeakerArr, SpeakerArrangement, String128, TChar,
};
use vst3::Steinberg::{
    int32, kInvalidArgument, kNotImplemented, kResultFalse, kResultOk, tresult, uint32, FIDString,
    FUnknown, IBStream, IBStreamTrait, IPlugView, IPluginBaseTrait, IPluginFactory,
    IPluginFactory2, IPluginFactory2Trait, IPluginFactoryTrait, PClassInfo, PClassInfo2,
    PFactoryInfo, TBool, TUID,
};
use vst3::{uid, Class, ComPtr, ComRef, ComWrapper, Interface};

use crate::bundles::TestPluginKind;
use crate::loading_pause::wait_while_paused;
use crate::received::{record_loaded, record_received, remember_bundle, ReceivedNote};
use crate::{synth_state, LEVEL_CONTROLLER, STARTING_DELAY, STARTING_LEVEL, WINDOW_LEVEL};

pub(crate) const SYNTH_NAME: &str = "Test Synth";
pub(crate) const EFFECT_NAME: &str = "Test Effect";
const AUDIO_MODULE_CLASS: &str = "Audio Module Class";
const SYNTH_SUB_CATEGORIES: &str = "Instrument|Synth";
const EFFECT_SUB_CATEGORIES: &str = "Fx";
const SYNTH_CLASS: TUID = uid(0x4C4C4D54, 0x52544553, 0x5453594E, 0x54480001);
const EFFECT_CLASS: TUID = uid(0x4C4C4D54, 0x52544553, 0x54454646, 0x45430001);
/// The level that the window's knob passes on its way to the level it stops at.
const PASSED_LEVEL: f32 = 0.75;
/// The level's parameter, and the bytes of the state.
const LEVEL: ParamID = 0;
const STATE_BYTES: usize = 8;
const DELAY_BYTES: usize = 4;
/// The sample rate before the host sets one up, the channels of an audio bus and of the event bus, and a class ID's
/// bytes.
const STARTING_SAMPLE_RATE: f32 = 44_100.0;
const STEREO: usize = 2;
const MIDI_CHANNELS: i32 = 16;
const ID_BYTES: usize = 16;
const A4: f32 = 440.0;
const A4_NOTE: f32 = 69.0;
const SEMITONES: f32 = 12.0;

/// Whether the bundle this library was entered from is the effect's.
static IS_EFFECT: AtomicBool = AtomicBool::new(false);

/// A note sounding: its pitch, peak and the samples it starts and ends at, counted from the first span.
struct TestPluginNote {
    pitch: i16,
    peak: f32,
    starts: i64,
    ends: Option<i64>,
}

/// What the plugin stores between spans.
struct TestPluginState {
    delay: u32,
    level: f32,
    sample_rate: f32,
    played: i64,
    voices: Vec<TestPluginNote>,
    /// The effect's input not yet heard, left and right, as long as its delay.
    waiting: VecDeque<(f32, f32)>,
    handler: Option<ComPtr<IComponentHandler>>,
}

/// The test plugins' plugin, the synth or the effect.
struct TestPlugin {
    is_effect: bool,
    /// Whether the host has its main audio input on, which a plugin hears silence in place of while it is off.
    is_input_on: AtomicBool,
    playing: Mutex<TestPluginState>,
}

impl Class for TestPlugin {
    type Interfaces = (IComponent, IAudioProcessor, IEditController, IMidiMapping);
}

impl TestPlugin {
    fn new(is_effect: bool) -> TestPlugin {
        TestPlugin {
            is_effect,
            is_input_on: AtomicBool::new(true),
            playing: Mutex::new(TestPluginState {
                delay: STARTING_DELAY,
                level: STARTING_LEVEL,
                sample_rate: STARTING_SAMPLE_RATE,
                played: 0,
                voices: Vec::new(),
                waiting: VecDeque::new(),
                handler: None,
            }),
        }
    }

    /// The share of its main input the plugin hears: all of it while the host has the input on, else none.
    fn input_share(&self) -> f32 {
        match self.is_input_on.load(Ordering::Relaxed) {
            true => 1.0,
            false => 0.0,
        }
    }

    fn playing(&self) -> std::sync::MutexGuard<'_, TestPluginState> {
        self.playing.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// What the plugin stores, for a span to be played; its process ended where its level is below silence, as a
    /// plugin that crashes ends.
    fn span_state(&self) -> std::sync::MutexGuard<'_, TestPluginState> {
        let playing = self.playing();
        if playing.level.is_sign_negative() {
            std::process::abort();
        }
        playing
    }
}

impl IPluginBaseTrait for TestPlugin {
    unsafe fn initialize(&self, _context: *mut FUnknown) -> tresult {
        record_loaded(match self.is_effect {
            true => TestPluginKind::Effect,
            false => TestPluginKind::Synth,
        });
        kResultOk
    }

    unsafe fn terminate(&self) -> tresult {
        kResultOk
    }
}

impl IComponentTrait for TestPlugin {
    unsafe fn getControllerClassId(&self, _class_id: *mut TUID) -> tresult {
        kNotImplemented
    }

    unsafe fn setIoMode(&self, _mode: IoMode) -> tresult {
        kResultOk
    }

    unsafe fn getBusCount(&self, media: MediaType, direction: BusDirection) -> int32 {
        let is_input = direction == BusDirections_::kInput as BusDirection;
        match media as u32 {
            MediaTypes_::kAudio => int32::from(!is_input || self.is_effect),
            MediaTypes_::kEvent => int32::from(is_input && !self.is_effect),
            _ => 0,
        }
    }

    unsafe fn getBusInfo(
        &self,
        media: MediaType,
        direction: BusDirection,
        index: int32,
        bus: *mut BusInfo,
    ) -> tresult {
        // SAFETY: the host passes room for one bus's info.
        if index != 0 || bus.is_null() || unsafe { self.getBusCount(media, direction) } == 0 {
            return kInvalidArgument;
        }
        // SAFETY: checked not null above.
        let bus = unsafe { &mut *bus };
        bus.mediaType = media;
        bus.direction = direction;
        bus.channelCount =
            if media == MediaTypes_::kAudio as MediaType { STEREO as i32 } else { MIDI_CHANNELS };
        bus.busType = BusTypes_::kMain as i32;
        bus.flags = BusFlags_::kDefaultActive;
        kResultOk
    }

    unsafe fn getRoutingInfo(
        &self,
        _input: *mut RoutingInfo,
        _output: *mut RoutingInfo,
    ) -> tresult {
        kNotImplemented
    }

    unsafe fn activateBus(
        &self,
        media: MediaType,
        direction: BusDirection,
        index: int32,
        state: TBool,
    ) -> tresult {
        let is_audio_input = media == MediaTypes_::kAudio as MediaType
            && direction == BusDirections_::kInput as BusDirection;
        if is_audio_input && index == 0 {
            self.is_input_on.store(state != 0, Ordering::Relaxed);
        }
        kResultOk
    }

    unsafe fn setActive(&self, _state: TBool) -> tresult {
        kResultOk
    }

    unsafe fn setState(&self, state: *mut IBStream) -> tresult {
        // SAFETY: the host passes a live stream or null.
        let Some(stream) = (unsafe { ComRef::from_raw(state) }) else {
            return kInvalidArgument;
        };
        let mut bytes = [0u8; STATE_BYTES];
        let mut read = 0;
        // SAFETY: the stream writes at most the room given.
        if unsafe { stream.read(bytes.as_mut_ptr().cast(), STATE_BYTES as i32, &mut read) }
            != kResultOk
            || read != STATE_BYTES as i32
        {
            return kResultFalse;
        }
        let (delay, level) = bytes.split_at(DELAY_BYTES);
        let delay = u32::from_le_bytes(delay.try_into().unwrap_or_default());
        let level = f32::from_le_bytes(level.try_into().unwrap_or_default());
        let mut playing = self.playing();
        let is_delay_changed = playing.delay != delay;
        playing.delay = delay;
        playing.level = level;
        let handler = playing.handler.clone();
        drop(playing);
        if let (true, Some(handler)) = (is_delay_changed, handler) {
            // SAFETY: the handler is live while the host has set it.
            unsafe { handler.restartComponent(RestartFlags_::kLatencyChanged) };
        }
        kResultOk
    }

    unsafe fn getState(&self, state: *mut IBStream) -> tresult {
        // SAFETY: the host passes a live stream or null.
        let Some(stream) = (unsafe { ComRef::from_raw(state) }) else {
            return kInvalidArgument;
        };
        let playing = self.playing();
        let mut bytes = synth_state(playing.delay, playing.level);
        let mut written = 0;
        // SAFETY: the stream reads the bytes given.
        unsafe { stream.write(bytes.as_mut_ptr().cast(), bytes.len() as i32, &mut written) };
        kResultOk
    }
}

impl IAudioProcessorTrait for TestPlugin {
    unsafe fn setBusArrangements(
        &self,
        _inputs: *mut SpeakerArrangement,
        _input_count: int32,
        _outputs: *mut SpeakerArrangement,
        _output_count: int32,
    ) -> tresult {
        kResultOk
    }

    unsafe fn getBusArrangement(
        &self,
        _direction: BusDirection,
        index: int32,
        arrangement: *mut SpeakerArrangement,
    ) -> tresult {
        if index != 0 || arrangement.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: checked not null; the host passes room for one arrangement.
        unsafe { *arrangement = SpeakerArr::kStereo };
        kResultOk
    }

    unsafe fn canProcessSampleSize(&self, size: int32) -> tresult {
        if size == 0 {
            kResultOk
        } else {
            kNotImplemented
        }
    }

    unsafe fn getLatencySamples(&self) -> uint32 {
        self.playing().delay
    }

    unsafe fn setupProcessing(&self, setup: *mut ProcessSetup) -> tresult {
        if !setup.is_null() {
            // SAFETY: checked not null; the host passes one setup.
            self.playing().sample_rate = unsafe { (*setup).sampleRate } as f32;
        }
        kResultOk
    }

    unsafe fn setProcessing(&self, _state: TBool) -> tresult {
        kResultOk
    }

    unsafe fn process(&self, data: *mut ProcessData) -> tresult {
        if data.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: the host passes one whole ProcessData whose pointers live through the call.
        unsafe { self.process_span(&*data) };
        kResultOk
    }

    unsafe fn getTailSamples(&self) -> uint32 {
        0
    }
}

impl TestPlugin {
    /// Read the span's events and level changes, then write its sound.
    ///
    /// # Safety
    /// Every pointer of the data must be live, its buses as many as the plugin has, each with room for its frames.
    unsafe fn process_span(&self, data: &ProcessData) {
        let mut playing = self.span_state();
        // SAFETY: as the caller promises.
        unsafe {
            if let Some(changes) = ComRef::from_raw(data.inputParameterChanges) {
                read_level(&changes, &mut playing);
            }
            if let Some(events) = ComRef::from_raw(data.inputEvents) {
                read_notes(&events, &mut playing);
            }
        }
        let frames = usize::try_from(data.numSamples).unwrap_or(0);
        if data.numOutputs < 1 || data.outputs.is_null() {
            return;
        }
        // SAFETY: as the caller promises: one output bus of two channels with room for the frames.
        let (left, right) = unsafe {
            let channels =
                std::slice::from_raw_parts((*data.outputs).__field0.channelBuffers32, STEREO);
            (
                std::slice::from_raw_parts_mut(channels[0], frames),
                std::slice::from_raw_parts_mut(channels[1], frames),
            )
        };
        if self.is_effect {
            // SAFETY: as the caller promises: one input bus of two channels with room for the frames.
            let (in_left, in_right) = unsafe {
                let channels =
                    std::slice::from_raw_parts((*data.inputs).__field0.channelBuffers32, STEREO);
                (
                    std::slice::from_raw_parts(channels[0], frames),
                    std::slice::from_raw_parts(channels[1], frames),
                )
            };
            let heard_in = self.input_share();
            for index in 0..frames {
                playing.waiting.push_back((in_left[index] * heard_in, in_right[index] * heard_in));
                let delay = usize::try_from(playing.delay).unwrap_or(0);
                let (heard_left, heard_right) = match playing.waiting.len() > delay {
                    true => playing.waiting.pop_front().unwrap_or_default(),
                    false => (0.0, 0.0),
                };
                left[index] = heard_left * playing.level;
                right[index] = heard_right * playing.level;
            }
        } else {
            write_sines(&mut playing, left, right);
        }
        playing.played += frames as i64;
        let played = playing.played;
        playing.voices.retain(|voice| voice.ends.is_none_or(|ends| ends > played));
    }
}

/// The level's last change in the span.
///
/// # Safety
/// The changes must be live.
unsafe fn read_level(
    changes: &ComRef<'_, vst3::Steinberg::Vst::IParameterChanges>,
    playing: &mut TestPluginState,
) {
    // SAFETY: as the caller promises; each queue is live while the changes are.
    unsafe {
        for index in 0..changes.getParameterCount() {
            let Some(queue) = ComRef::from_raw(changes.getParameterData(index)) else {
                continue;
            };
            let (mut offset, mut value) = (0, 0.0);
            let last = queue.getPointCount() - 1;
            if queue.getParameterId() == LEVEL
                && last >= 0
                && queue.getPoint(last, &mut offset, &mut value) == kResultOk
            {
                playing.level = value as f32;
            }
        }
    }
}

/// Start and end the span's notes, each late by the delay.
///
/// # Safety
/// The events must be live.
unsafe fn read_notes(
    events: &ComRef<'_, vst3::Steinberg::Vst::IEventList>,
    playing: &mut TestPluginState,
) {
    // SAFETY: as the caller promises; each event is written whole into a zeroed one.
    unsafe {
        for index in 0..events.getEventCount() {
            let mut event = std::mem::zeroed();
            if events.getEvent(index, &mut event) != kResultOk {
                continue;
            }
            let received = playing.played + i64::from(event.sampleOffset);
            let at = received + i64::from(playing.delay);
            if u32::from(event.r#type) == kNoteOnEvent {
                let note = event.__field0.noteOn;
                record_received(ReceivedNote { pitch: note.pitch, sample: received });
                playing.voices.push(TestPluginNote {
                    pitch: note.pitch,
                    peak: note.velocity,
                    starts: at,
                    ends: None,
                });
            } else if u32::from(event.r#type) == kNoteOffEvent {
                let pitch = event.__field0.noteOff.pitch;
                for voice in playing
                    .voices
                    .iter_mut()
                    .filter(|voice| voice.pitch == pitch && voice.ends.is_none())
                {
                    voice.ends = Some(at);
                }
            }
        }
    }
}

/// Write the span's sines, each note a sine at its pitch from its start to its end.
fn write_sines(playing: &mut TestPluginState, left: &mut [f32], right: &mut [f32]) {
    for index in 0..left.len() {
        let sample = playing.played + index as i64;
        let sound: f32 = playing
            .voices
            .iter()
            .filter(|voice| voice.starts <= sample && voice.ends.is_none_or(|ends| sample < ends))
            .map(|voice| {
                let frequency = A4 * ((f32::from(voice.pitch) - A4_NOTE) / SEMITONES).exp2();
                let seconds = (sample - voice.starts) as f32 / playing.sample_rate;
                (TAU * frequency * seconds).sin() * voice.peak
            })
            .sum();
        left[index] = sound * playing.level;
        right[index] = sound * playing.level;
    }
}

impl IEditControllerTrait for TestPlugin {
    unsafe fn setComponentState(&self, _state: *mut IBStream) -> tresult {
        kResultOk
    }

    unsafe fn setState(&self, _state: *mut IBStream) -> tresult {
        kResultOk
    }

    unsafe fn getState(&self, _state: *mut IBStream) -> tresult {
        kResultOk
    }

    unsafe fn getParameterCount(&self) -> int32 {
        1
    }

    unsafe fn getParameterInfo(&self, index: int32, info: *mut ParameterInfo) -> tresult {
        if index != 0 || info.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: checked not null; the host passes room for one info.
        let info = unsafe { &mut *info };
        info.id = LEVEL;
        info.defaultNormalizedValue = f64::from(STARTING_LEVEL);
        kResultOk
    }

    unsafe fn getParamStringByValue(
        &self,
        _id: ParamID,
        _value: ParamValue,
        _string: *mut String128,
    ) -> tresult {
        kNotImplemented
    }

    unsafe fn getParamValueByString(
        &self,
        _id: ParamID,
        _string: *mut TChar,
        _value: *mut ParamValue,
    ) -> tresult {
        kNotImplemented
    }

    unsafe fn normalizedParamToPlain(&self, _id: ParamID, value: ParamValue) -> ParamValue {
        value
    }

    unsafe fn plainParamToNormalized(&self, _id: ParamID, value: ParamValue) -> ParamValue {
        value
    }

    unsafe fn getParamNormalized(&self, _id: ParamID) -> ParamValue {
        f64::from(self.playing().level)
    }

    unsafe fn setParamNormalized(&self, _id: ParamID, value: ParamValue) -> tresult {
        self.playing().level = value as f32;
        kResultOk
    }

    unsafe fn setComponentHandler(&self, handler: *mut IComponentHandler) -> tresult {
        // SAFETY: the host passes a live handler or null; a reference is counted while it is stored.
        self.playing().handler =
            unsafe { ComRef::from_raw(handler) }.map(|handler| handler.to_com_ptr());
        kResultOk
    }

    /// No window is shown; asked for one, the level is edited as a person turning its knob there would edit it, through
    /// another level on its way, and the host told of the edit, so that a test follows a change in a plugin's own window
    /// without opening one. The synth's sound takes the level at once; the effect's learns it from the host alone.
    unsafe fn createView(&self, _name: FIDString) -> *mut IPlugView {
        let mut playing = self.playing();
        if !self.is_effect {
            playing.level = WINDOW_LEVEL;
        }
        let handler = playing.handler.clone();
        drop(playing);
        if let Some(handler) = handler {
            // SAFETY: the handler is live while the host has set it.
            unsafe {
                handler.beginEdit(LEVEL);
                for level in [PASSED_LEVEL, WINDOW_LEVEL] {
                    handler.performEdit(LEVEL, f64::from(level));
                }
                handler.endEdit(LEVEL);
            }
        }
        std::ptr::null_mut()
    }
}

impl IMidiMappingTrait for TestPlugin {
    unsafe fn getMidiControllerAssignment(
        &self,
        _bus: int32,
        _channel: i16,
        number: CtrlNumber,
        id: *mut ParamID,
    ) -> tresult {
        if number != CtrlNumber::from(LEVEL_CONTROLLER) || id.is_null() {
            return kResultFalse;
        }
        // SAFETY: checked not null; the host passes room for one ID.
        unsafe { *id = LEVEL };
        kResultOk
    }
}

/// The factory of the test plugins' one class, the synth's or the effect's.
struct TestPluginFactory;

impl Class for TestPluginFactory {
    type Interfaces = (IPluginFactory2,);
}

/// Copy a text into a fixed field of C characters, ended by a zero.
fn copy_text(text: &str, field: &mut [c_char]) {
    for (place, byte) in field.iter_mut().zip(text.bytes().chain([0])) {
        *place = byte as c_char;
    }
}

fn class_id() -> TUID {
    if IS_EFFECT.load(Ordering::Relaxed) {
        EFFECT_CLASS
    } else {
        SYNTH_CLASS
    }
}

impl IPluginFactoryTrait for TestPluginFactory {
    unsafe fn getFactoryInfo(&self, _info: *mut PFactoryInfo) -> tresult {
        kResultOk
    }

    unsafe fn countClasses(&self) -> int32 {
        1
    }

    unsafe fn getClassInfo(&self, index: int32, info: *mut PClassInfo) -> tresult {
        if index != 0 || info.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: checked not null; the host passes room for one info.
        let info = unsafe { &mut *info };
        info.cid = class_id();
        copy_text(AUDIO_MODULE_CLASS, &mut info.category);
        kResultOk
    }

    unsafe fn createInstance(
        &self,
        cid: FIDString,
        iid: FIDString,
        obj: *mut *mut c_void,
    ) -> tresult {
        if cid.is_null() || iid.is_null() || obj.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: the host passes whole IDs; checked not null.
        let (cid, iid) = unsafe { (*cid.cast::<TUID>(), *iid.cast::<[u8; ID_BYTES]>()) };
        if cid != class_id() {
            return kInvalidArgument;
        }
        let plugin = ComWrapper::new(TestPlugin::new(IS_EFFECT.load(Ordering::Relaxed)));
        let made = if iid == IComponent::IID {
            plugin.to_com_ptr::<IComponent>().map(|made| made.into_raw().cast())
        } else if iid == IEditController::IID {
            plugin.to_com_ptr::<IEditController>().map(|made| made.into_raw().cast())
        } else {
            None
        };
        // SAFETY: checked not null; the host owns the reference written there.
        unsafe { *obj = made.unwrap_or(std::ptr::null_mut()) };
        if made.is_some() {
            kResultOk
        } else {
            kResultFalse
        }
    }
}

impl IPluginFactory2Trait for TestPluginFactory {
    unsafe fn getClassInfo2(&self, index: int32, info: *mut PClassInfo2) -> tresult {
        if index != 0 || info.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: checked not null; the host passes room for one info.
        let info = unsafe { &mut *info };
        info.cid = class_id();
        copy_text(AUDIO_MODULE_CLASS, &mut info.category);
        let sub_categories = if IS_EFFECT.load(Ordering::Relaxed) {
            EFFECT_SUB_CATEGORIES
        } else {
            SYNTH_SUB_CATEGORIES
        };
        copy_text(sub_categories, &mut info.subCategories);
        kResultOk
    }
}

/// VST3's entry on macOS: the bundle the library was loaded from, which says whether it is the effect.
#[no_mangle]
extern "C" fn bundleEntry(bundle: CFBundleRef) -> bool {
    if !bundle.is_null() {
        // SAFETY: the host passes the live bundle the library belongs to; it is borrowed, not released.
        let bundle = unsafe { CFBundle::wrap_under_get_rule(bundle) };
        let path = bundle.path().unwrap_or_default();
        IS_EFFECT.store(path.to_string_lossy().contains(EFFECT_NAME), Ordering::Relaxed);
        remember_bundle(&path);
        path.parent().into_iter().for_each(wait_while_paused);
    }
    true
}

#[no_mangle]
extern "C" fn bundleExit() -> bool {
    true
}

/// VST3's factory, a new reference the host releases.
#[no_mangle]
extern "C" fn GetPluginFactory() -> *mut IPluginFactory {
    ComWrapper::new(TestPluginFactory)
        .to_com_ptr::<IPluginFactory>()
        .map_or(std::ptr::null_mut(), ComPtr::into_raw)
}
