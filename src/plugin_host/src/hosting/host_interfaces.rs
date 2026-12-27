// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The host's own VST3 objects that a plugin calls: the host application, the component handler, a stream of bytes
//! in memory, a span's event list and parameter changes, and the message and attribute list a plugin's two halves
//! talk through.
//!
//! These follow Ardour's host objects (`libs/ardour/vst3_host.cc`, GPL-2.0-or-later): its HostApplication,
//! RAMStream, the event list and parameter changes of its processing, and its HostMessage and HostAttributeList.

#![expect(
    unsafe_code,
    reason = "these objects implement VST3's C interfaces, which the plugin calls with raw pointers, each block saying why it is sound"
)]

use std::collections::BTreeMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};

use llamatron_plugin_host::commands::ClassId;
use vst3::Steinberg::Vst::{
    Event, IAttributeList, IAttributeListTrait, IAttributeList_::AttrID, IComponentHandler,
    IComponentHandlerTrait, IEventList, IEventListTrait, IHostApplication, IHostApplicationTrait,
    IMessage, IMessageTrait, IParamValueQueue, IParamValueQueueTrait, IParameterChanges,
    IParameterChangesTrait, ParamID, ParamValue, RestartFlags_::kLatencyChanged, String128, TChar,
};
use vst3::Steinberg::{
    int32, int64, kInvalidArgument, kNoInterface, kResultFalse, kResultOk, tresult, uint32,
    FIDString, IBStream, IBStreamTrait, IBStream_::IStreamSeekMode_, TUID,
};
use vst3::{Class, ComWrapper, Interface};

use super::edited_parameters::EditedParameters;
use super::HostNews;
use crate::hosting::constants::{HOST_NAME, MOST_NOTE_EVENTS, MOST_PARAMETER_QUEUES, MOST_POINTS};

/// A lock of a host object's state; a plugin that panicked while holding it leaves the state as it was.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Whether two class or interface IDs are the same.
fn is_same_id(id: *const TUID, other: &ClassId) -> bool {
    // SAFETY: the plugin passes a pointer to a whole ID, or null, which is no ID.
    !id.is_null() && unsafe { *id.cast::<ClassId>() } == *other
}

/// The host application: its name, and the messages and attribute lists it makes for the plugin.
pub(crate) struct HostApplication;

impl Class for HostApplication {
    type Interfaces = (IHostApplication,);
}

impl IHostApplicationTrait for HostApplication {
    unsafe fn getName(&self, name: *mut String128) -> tresult {
        if name.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: the plugin passes room for a String128, checked not null above.
        let name = unsafe { &mut *name };
        let units: Vec<TChar> = HOST_NAME.encode_utf16().chain([0]).collect();
        name[..units.len()].copy_from_slice(&units);
        kResultOk
    }

    unsafe fn createInstance(
        &self,
        cid: *mut TUID,
        iid: *mut TUID,
        obj: *mut *mut c_void,
    ) -> tresult {
        if obj.is_null() {
            return kInvalidArgument;
        }
        let made = if is_same_id(cid, &IMessage::IID) && is_same_id(iid, &IMessage::IID) {
            ComWrapper::new(HostMessage::new())
                .to_com_ptr::<IMessage>()
                .map(|message| message.into_raw().cast())
        } else if is_same_id(cid, &IAttributeList::IID) && is_same_id(iid, &IAttributeList::IID) {
            ComWrapper::new(AttributeList::default())
                .to_com_ptr::<IAttributeList>()
                .map(|list| list.into_raw().cast())
        } else {
            None
        };
        // SAFETY: obj was checked not null; the plugin owns the reference written there.
        unsafe {
            *obj = made.unwrap_or(std::ptr::null_mut());
        }
        if made.is_some() {
            kResultOk
        } else {
            kNoInterface
        }
    }
}

/// The component handler: what the plugin's controls tell the host, sent on to the process's main loop, and the values
/// they set, on their way to the plugin's sound engine.
pub(crate) struct ComponentHandler {
    news: Mutex<Sender<HostNews>>,
    edits: Arc<EditedParameters>,
}

impl Class for ComponentHandler {
    type Interfaces = (IComponentHandler,);
}

impl ComponentHandler {
    pub(crate) fn new(news: Sender<HostNews>, edits: Arc<EditedParameters>) -> ComponentHandler {
        ComponentHandler { news: Mutex::new(news), edits }
    }

    fn send(&self, news: HostNews) {
        let _ = locked(&self.news).send(news);
    }
}

impl IComponentHandlerTrait for ComponentHandler {
    unsafe fn beginEdit(&self, _id: ParamID) -> tresult {
        kResultOk
    }

    unsafe fn performEdit(&self, id: ParamID, value: ParamValue) -> tresult {
        self.edits.edit(id, value);
        kResultOk
    }

    unsafe fn endEdit(&self, _id: ParamID) -> tresult {
        self.send(HostNews::Edited);
        kResultOk
    }

    unsafe fn restartComponent(&self, flags: int32) -> tresult {
        if flags & kLatencyChanged != 0 {
            self.send(HostNews::DelayChanged);
        }
        kResultOk
    }
}

/// A stream of bytes in memory, read from its start, that a plugin saves its state into or restores it from.
#[derive(Default)]
pub(crate) struct MemoryStream {
    state: Mutex<(Vec<u8>, usize)>,
}

impl Class for MemoryStream {
    type Interfaces = (IBStream,);
}

impl MemoryStream {
    pub(crate) fn from_bytes(bytes: Vec<u8>) -> MemoryStream {
        MemoryStream { state: Mutex::new((bytes, 0)) }
    }

    pub(crate) fn bytes(&self) -> Vec<u8> {
        locked(&self.state).0.clone()
    }

    /// Go back to the start, to be read again.
    pub(crate) fn rewind(&self) {
        locked(&self.state).1 = 0;
    }
}

impl IBStreamTrait for MemoryStream {
    unsafe fn read(&self, buffer: *mut c_void, count: int32, read: *mut int32) -> tresult {
        let mut state = locked(&self.state);
        let (bytes, place) = &mut *state;
        let count = usize::try_from(count).unwrap_or(0).min(bytes.len().saturating_sub(*place));
        if count > 0 && buffer.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: the plugin's buffer has room for the count it asked for, at least the count copied.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes[*place..].as_ptr(), buffer.cast::<u8>(), count);
        }
        *place += count;
        if !read.is_null() {
            // SAFETY: checked not null; the plugin passes room for one int32.
            unsafe { *read = count as int32 };
        }
        kResultOk
    }

    unsafe fn write(&self, buffer: *mut c_void, count: int32, written: *mut int32) -> tresult {
        let count = usize::try_from(count).unwrap_or(0);
        if count > 0 && buffer.is_null() {
            return kInvalidArgument;
        }
        let mut state = locked(&self.state);
        let (bytes, place) = &mut *state;
        // SAFETY: the plugin's buffer has the count of bytes it gives.
        let given = unsafe { std::slice::from_raw_parts(buffer.cast::<u8>(), count) };
        let end = *place + count;
        if bytes.len() < end {
            bytes.resize(end, 0);
        }
        bytes[*place..end].copy_from_slice(given);
        *place = end;
        if !written.is_null() {
            // SAFETY: checked not null; the plugin passes room for one int32.
            unsafe { *written = count as int32 };
        }
        kResultOk
    }

    unsafe fn seek(&self, position: int64, mode: int32, result: *mut int64) -> tresult {
        let mut state = locked(&self.state);
        let (bytes, place) = &mut *state;
        let from = match mode as u32 {
            IStreamSeekMode_::kIBSeekSet => 0,
            IStreamSeekMode_::kIBSeekCur => *place as int64,
            IStreamSeekMode_::kIBSeekEnd => bytes.len() as int64,
            _ => return kInvalidArgument,
        };
        let Ok(target) = usize::try_from(from + position) else {
            return kResultFalse;
        };
        *place = target;
        if !result.is_null() {
            // SAFETY: checked not null; the plugin passes room for one int64.
            unsafe { *result = target as int64 };
        }
        kResultOk
    }

    unsafe fn tell(&self, position: *mut int64) -> tresult {
        if position.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: checked not null; the plugin passes room for one int64.
        unsafe { *position = locked(&self.state).1 as int64 };
        kResultOk
    }
}

/// A span's events, given to the plugin.
pub(crate) struct EventList {
    events: Mutex<Vec<Event>>,
}

impl Class for EventList {
    type Interfaces = (IEventList,);
}

impl EventList {
    pub(crate) fn new() -> EventList {
        EventList { events: Mutex::new(Vec::with_capacity(MOST_NOTE_EVENTS)) }
    }

    /// Start a new span with no events.
    pub(crate) fn clear(&self) {
        locked(&self.events).clear();
    }

    /// Add an event, while there is room.
    pub(crate) fn push(&self, event: Event) {
        let mut events = locked(&self.events);
        if events.len() < MOST_NOTE_EVENTS {
            events.push(event);
        }
    }
}

impl IEventListTrait for EventList {
    unsafe fn getEventCount(&self) -> int32 {
        locked(&self.events).len() as int32
    }

    unsafe fn getEvent(&self, index: int32, event: *mut Event) -> tresult {
        let events = locked(&self.events);
        let found = usize::try_from(index).ok().and_then(|index| events.get(index));
        match found {
            Some(found) if !event.is_null() => {
                // SAFETY: checked not null; the plugin passes room for one event.
                unsafe { *event = *found };
                kResultOk
            }
            _ => kInvalidArgument,
        }
    }

    unsafe fn addEvent(&self, event: *mut Event) -> tresult {
        if event.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: checked not null; the plugin passes one whole event.
        self.push(unsafe { *event });
        kResultOk
    }
}

/// One parameter's changes within a span: its ID and its points, each a sample and a value from 0 to 1.
pub(crate) struct ValueQueue {
    state: Mutex<(ParamID, Vec<(int32, ParamValue)>)>,
}

impl Class for ValueQueue {
    type Interfaces = (IParamValueQueue,);
}

impl IParamValueQueueTrait for ValueQueue {
    unsafe fn getParameterId(&self) -> ParamID {
        locked(&self.state).0
    }

    unsafe fn getPointCount(&self) -> int32 {
        locked(&self.state).1.len() as int32
    }

    unsafe fn getPoint(&self, index: int32, offset: *mut int32, value: *mut ParamValue) -> tresult {
        let state = locked(&self.state);
        match usize::try_from(index).ok().and_then(|index| state.1.get(index)) {
            Some(&(at, point)) if !offset.is_null() && !value.is_null() => {
                // SAFETY: both checked not null; the plugin passes room for each.
                unsafe {
                    *offset = at;
                    *value = point;
                }
                kResultOk
            }
            _ => kInvalidArgument,
        }
    }

    unsafe fn addPoint(&self, offset: int32, value: ParamValue, index: *mut int32) -> tresult {
        let mut state = locked(&self.state);
        if state.1.len() >= MOST_POINTS {
            return kResultFalse;
        }
        state.1.push((offset, value));
        if !index.is_null() {
            // SAFETY: checked not null; the plugin passes room for one int32.
            unsafe { *index = state.1.len() as int32 - 1 };
        }
        kResultOk
    }
}

/// A span's parameter changes: a queue for each parameter changed, made once and used again every span.
pub(crate) struct ParameterChanges {
    queues: Vec<ComWrapper<ValueQueue>>,
    used: Mutex<usize>,
}

impl Class for ParameterChanges {
    type Interfaces = (IParameterChanges,);
}

impl ParameterChanges {
    pub(crate) fn new() -> ParameterChanges {
        let queues = (0..MOST_PARAMETER_QUEUES)
            .map(|_| {
                ComWrapper::new(ValueQueue {
                    state: Mutex::new((0, Vec::with_capacity(MOST_POINTS))),
                })
            })
            .collect();
        ParameterChanges { queues, used: Mutex::new(0) }
    }

    /// Start a new span with no changes.
    pub(crate) fn clear(&self) {
        *locked(&self.used) = 0;
    }

    /// Add a point to a parameter's queue, where there is room.
    pub(crate) fn add(&self, id: ParamID, offset: int32, value: ParamValue) {
        if let Some(queue) = self.queue_of(id) {
            let mut state = locked(&queue.state);
            if state.1.len() < MOST_POINTS {
                state.1.push((offset, value));
            }
        }
    }

    /// The queue of a parameter, a new one where it has none yet in this span.
    fn queue_of(&self, id: ParamID) -> Option<&ComWrapper<ValueQueue>> {
        let mut used = locked(&self.used);
        if let Some(found) = self.queues[..*used].iter().find(|queue| locked(&queue.state).0 == id)
        {
            return Some(found);
        }
        let queue = self.queues.get(*used)?;
        let mut state = locked(&queue.state);
        state.0 = id;
        state.1.clear();
        drop(state);
        *used += 1;
        Some(queue)
    }

    /// A queue's raw pointer, which the plugin uses without counting a reference.
    fn pointer(queue: &ComWrapper<ValueQueue>) -> *mut IParamValueQueue {
        queue.as_com_ref::<IParamValueQueue>().map_or(std::ptr::null_mut(), |queue| queue.as_ptr())
    }
}

impl IParameterChangesTrait for ParameterChanges {
    unsafe fn getParameterCount(&self) -> int32 {
        *locked(&self.used) as int32
    }

    unsafe fn getParameterData(&self, index: int32) -> *mut IParamValueQueue {
        let used = *locked(&self.used);
        usize::try_from(index)
            .ok()
            .filter(|index| *index < used)
            .map_or(std::ptr::null_mut(), |index| ParameterChanges::pointer(&self.queues[index]))
    }

    unsafe fn addParameterData(
        &self,
        id: *const ParamID,
        index: *mut int32,
    ) -> *mut IParamValueQueue {
        if id.is_null() {
            return std::ptr::null_mut();
        }
        // SAFETY: checked not null; the plugin passes one parameter ID.
        let Some(queue) = self.queue_of(unsafe { *id }) else {
            return std::ptr::null_mut();
        };
        if !index.is_null() {
            // SAFETY: checked not null; the plugin passes room for one int32.
            unsafe { *index = *locked(&self.used) as int32 - 1 };
        }
        ParameterChanges::pointer(queue)
    }
}

/// A message between the plugin's two halves: its ID and its attributes.
pub(crate) struct HostMessage {
    id: Mutex<CString>,
    attributes: ComWrapper<AttributeList>,
}

impl Class for HostMessage {
    type Interfaces = (IMessage,);
}

impl HostMessage {
    fn new() -> HostMessage {
        HostMessage {
            id: Mutex::new(CString::default()),
            attributes: ComWrapper::new(AttributeList::default()),
        }
    }
}

impl IMessageTrait for HostMessage {
    unsafe fn getMessageID(&self) -> FIDString {
        locked(&self.id).as_ptr()
    }

    unsafe fn setMessageID(&self, id: FIDString) {
        if !id.is_null() {
            // SAFETY: checked not null; the plugin passes a C string.
            *locked(&self.id) = unsafe { CStr::from_ptr(id) }.to_owned();
        }
    }

    unsafe fn getAttributes(&self) -> *mut IAttributeList {
        self.attributes
            .as_com_ref::<IAttributeList>()
            .map_or(std::ptr::null_mut(), |list| list.as_ptr())
    }
}

/// One attribute's value.
enum AttributeValue {
    Whole(int64),
    Number(f64),
    Text(Vec<TChar>),
    Bytes(Vec<u8>),
}

/// A message's attributes, each by its name.
#[derive(Default)]
pub(crate) struct AttributeList {
    values: Mutex<BTreeMap<CString, AttributeValue>>,
}

impl Class for AttributeList {
    type Interfaces = (IAttributeList,);
}

impl AttributeList {
    fn set(&self, id: AttrID, value: AttributeValue) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: checked not null; the plugin passes a C string.
        let name = unsafe { CStr::from_ptr(id as *const c_char) }.to_owned();
        locked(&self.values).insert(name, value);
        kResultOk
    }

    /// Run a reading of an attribute's value, where it has one.
    fn with<T>(&self, id: AttrID, read: impl FnOnce(&AttributeValue) -> Option<T>) -> Option<T> {
        if id.is_null() {
            return None;
        }
        // SAFETY: checked not null; the plugin passes a C string.
        let name = unsafe { CStr::from_ptr(id as *const c_char) };
        locked(&self.values).get(name).and_then(read)
    }
}

impl IAttributeListTrait for AttributeList {
    unsafe fn setInt(&self, id: AttrID, value: int64) -> tresult {
        self.set(id, AttributeValue::Whole(value))
    }

    unsafe fn getInt(&self, id: AttrID, value: *mut int64) -> tresult {
        match self.with(id, |found| {
            if let AttributeValue::Whole(whole) = found {
                Some(*whole)
            } else {
                None
            }
        }) {
            Some(whole) if !value.is_null() => {
                // SAFETY: checked not null; the plugin passes room for one int64.
                unsafe { *value = whole };
                kResultOk
            }
            _ => kResultFalse,
        }
    }

    unsafe fn setFloat(&self, id: AttrID, value: f64) -> tresult {
        self.set(id, AttributeValue::Number(value))
    }

    unsafe fn getFloat(&self, id: AttrID, value: *mut f64) -> tresult {
        match self.with(id, |found| {
            if let AttributeValue::Number(number) = found {
                Some(*number)
            } else {
                None
            }
        }) {
            Some(number) if !value.is_null() => {
                // SAFETY: checked not null; the plugin passes room for one f64.
                unsafe { *value = number };
                kResultOk
            }
            _ => kResultFalse,
        }
    }

    unsafe fn setString(&self, id: AttrID, string: *const TChar) -> tresult {
        if string.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: the plugin passes a text ended by a zero unit.
        let length = (0..).take_while(|place| unsafe { *string.add(*place) } != 0).count();
        // SAFETY: the text has that many units before its zero.
        let units = unsafe { std::slice::from_raw_parts(string, length) }.to_vec();
        self.set(id, AttributeValue::Text(units))
    }

    unsafe fn getString(&self, id: AttrID, string: *mut TChar, room: uint32) -> tresult {
        let units = self.with(id, |found| {
            if let AttributeValue::Text(text) = found {
                Some(text.clone())
            } else {
                None
            }
        });
        let room = room as usize / size_of::<TChar>();
        match units {
            Some(units) if !string.is_null() && room > 0 => {
                let count = units.len().min(room - 1);
                // SAFETY: the plugin's room has `room` units, and count is less than it, leaving one for the zero.
                unsafe {
                    std::ptr::copy_nonoverlapping(units.as_ptr(), string, count);
                    *string.add(count) = 0;
                }
                kResultOk
            }
            _ => kResultFalse,
        }
    }

    unsafe fn setBinary(&self, id: AttrID, data: *const c_void, size: uint32) -> tresult {
        if data.is_null() && size > 0 {
            return kInvalidArgument;
        }
        // SAFETY: the plugin passes `size` bytes at data.
        let bytes =
            unsafe { std::slice::from_raw_parts(data.cast::<u8>(), size as usize) }.to_vec();
        self.set(id, AttributeValue::Bytes(bytes))
    }

    unsafe fn getBinary(&self, id: AttrID, data: *mut *const c_void, size: *mut uint32) -> tresult {
        if id.is_null() || data.is_null() || size.is_null() {
            return kInvalidArgument;
        }
        let values = locked(&self.values);
        // SAFETY: checked not null above; the plugin passes a C string.
        let name = unsafe { CStr::from_ptr(id as *const c_char) };
        match values.get(name) {
            Some(AttributeValue::Bytes(bytes)) => {
                // SAFETY: both checked not null; the bytes stay in the list as long as the plugin reads them, as
                // VST3 asks of a message's attributes.
                unsafe {
                    *data = bytes.as_ptr().cast();
                    *size = bytes.len() as uint32;
                }
                kResultOk
            }
            _ => kResultFalse,
        }
    }
}
