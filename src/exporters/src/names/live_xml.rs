// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The elements of a Live set's XML that the Live exporter reads and writes: each element's name, and each path of names
//! from an element down to one inside it, as the set's format spells them.

pub(crate) const AUTOMATION: &str = "Automation";
pub(crate) const AUTOMATION_ENVELOPES_ENVELOPES: &str = "AutomationEnvelopes/Envelopes";
pub(crate) const AUTOMATION_EVENTS: &str = "Automation/Events";
pub(crate) const AUTOMATION_TARGET: &str = "AutomationTarget";
pub(crate) const AUTOMATION_TRANSFORM_VIEW_STATE: &str = "AutomationTransformViewState";
pub(crate) const CLIP_ENVELOPE: &str = "ClipEnvelope";
pub(crate) const CLIP_SLOT_VALUE: &str = "ClipSlot/Value";
pub(crate) const COLOR: &str = "Color";
pub(crate) const CURRENT_END: &str = "CurrentEnd";
pub(crate) const CURRENT_START: &str = "CurrentStart";
pub(crate) const DEVICE_CHAIN_FREEZE_SEQUENCER_CLIP_SLOT_LIST: &str =
    "DeviceChain/FreezeSequencer/ClipSlotList";
pub(crate) const DEVICE_CHAIN_MAIN_SEQUENCER_CLIP_SLOT_LIST: &str =
    "DeviceChain/MainSequencer/ClipSlotList";
pub(crate) const DEVICE_CHAIN_MAIN_SEQUENCER_CLIP_TIMEABLE_ARRANGER_AUTOMATION_EVENTS: &str =
    "DeviceChain/MainSequencer/ClipTimeable/ArrangerAutomation/Events";
pub(crate) const DEVICE_CHAIN_MAIN_SEQUENCER_MIDI_CONTROLLERS: &str =
    "DeviceChain/MainSequencer/MidiControllers";
pub(crate) const DEVICE_CHAIN_MIXER_SPEAKER_MANUAL: &str = "DeviceChain/Mixer/Speaker/Manual";
pub(crate) const DEVICE_CHAIN_MIXER_TEMPO: &str = "DeviceChain/Mixer/Tempo";
pub(crate) const DEVICE_CHAIN_MIXER_TEMPO_MANUAL: &str = "DeviceChain/Mixer/Tempo/Manual";
pub(crate) const DEVICE_CHAIN_MIXER_TIME_SIGNATURE: &str = "DeviceChain/Mixer/TimeSignature";
pub(crate) const DEVICE_CHAIN_MIXER_TIME_SIGNATURE_MANUAL: &str =
    "DeviceChain/Mixer/TimeSignature/Manual";
pub(crate) const DURATION: &str = "Duration";
pub(crate) const ENVELOPES_ENVELOPES: &str = "Envelopes/Envelopes";
pub(crate) const ENVELOPE_TARGET: &str = "EnvelopeTarget";
pub(crate) const ENVELOPE_TARGET_POINTEE_ID: &str = "EnvelopeTarget/PointeeId";
pub(crate) const EVENTS: &str = "Events";
pub(crate) const FLOAT_EVENT: &str = "FloatEvent";
pub(crate) const GROOVE_SETTINGS_GROOVE_ID: &str = "GrooveSettings/GrooveId";
pub(crate) const HIDDEN_LOOP_END: &str = "HiddenLoopEnd";
pub(crate) const HIDDEN_LOOP_START: &str = "HiddenLoopStart";
pub(crate) const ID: &str = "Id";
pub(crate) const IS_IN_KEY: &str = "IsInKey";
pub(crate) const IS_TEMPO_ENABLED: &str = "IsTempoEnabled";
pub(crate) const IS_TRANSFORM_PENDING: &str = "IsTransformPending";
pub(crate) const KEY_TRACK: &str = "KeyTrack";
pub(crate) const KEY_TRACKS: &str = "KeyTracks";
pub(crate) const LEFT_TIME: &str = "LeftTime";
pub(crate) const LIVE_SET: &str = "LiveSet";
pub(crate) const LOOP_END: &str = "LoopEnd";
pub(crate) const LOOP_ON: &str = "LoopOn";
pub(crate) const LOOP_SLOT: &str = "LoopSlot";
pub(crate) const LOOP_START: &str = "LoopStart";
pub(crate) const MAIN_TRACK: &str = "MainTrack";
pub(crate) const MAJOR_VERSION: &str = "MajorVersion";
pub(crate) const MIDI_CLIP: &str = "MidiClip";
pub(crate) const MIDI_KEY: &str = "MidiKey";
pub(crate) const MIDI_NOTE_EVENT: &str = "MidiNoteEvent";
pub(crate) const MIDI_TRACK: &str = "MidiTrack";
pub(crate) const MINOR_VERSION: &str = "MinorVersion";
pub(crate) const NAME: &str = "Name";
pub(crate) const NAME_EFFECTIVE_NAME: &str = "Name/EffectiveName";
pub(crate) const NAME_USER_NAME: &str = "Name/UserName";
pub(crate) const NEXT_POINTEE_ID: &str = "NextPointeeId";
pub(crate) const NOTES: &str = "Notes";
pub(crate) const NOTE_ID: &str = "NoteId";
pub(crate) const NOTE_ID_GENERATOR_NEXT_ID: &str = "NoteIdGenerator/NextId";
pub(crate) const OFF_VELOCITY: &str = "OffVelocity";
pub(crate) const OUT_MARKER: &str = "OutMarker";
pub(crate) const POINTEE: &str = "Pointee";
pub(crate) const POINTEE_ID: &str = "PointeeId";
pub(crate) const RETURN_TRACK: &str = "ReturnTrack";
pub(crate) const RIGHT_TIME: &str = "RightTime";
pub(crate) const SCENES: &str = "Scenes";
pub(crate) const SCROLLER_TIME_PRESERVER: &str = "ScrollerTimePreserver";
pub(crate) const START_RELATIVE: &str = "StartRelative";
pub(crate) const TAKE_ID: &str = "TakeId";
pub(crate) const TARGET: &str = "Target";
pub(crate) const TARGETS_PREFIX: &str = "Targets.";
pub(crate) const TEMPO: &str = "Tempo";
pub(crate) const TIME: &str = "Time";
pub(crate) const TIME_AND_VALUE_TRANSFORMS: &str = "TimeAndValueTransforms";
pub(crate) const TIME_SIGNATURE_TIME_SIGNATURES_REMOTEABLE_TIME_SIGNATURE_DENOMINATOR: &str =
    "TimeSignature/TimeSignatures/RemoteableTimeSignature/Denominator";
pub(crate) const TIME_SIGNATURE_TIME_SIGNATURES_REMOTEABLE_TIME_SIGNATURE_NUMERATOR: &str =
    "TimeSignature/TimeSignatures/RemoteableTimeSignature/Numerator";
pub(crate) const TRACKS: &str = "Tracks";
pub(crate) const VALUE: &str = "Value";
pub(crate) const VELOCITY: &str = "Velocity";

/// The versions a set saved by Live 12 names: its major version, and the start of its minor one.
pub(crate) const LIVE_12_MAJOR_VERSION: &str = "5";
pub(crate) const LIVE_12_MINOR_VERSION: &str = "12.";
/// A time or a value of nothing, a track's first color, and a clip's first take.
pub(crate) const ZERO: &str = "0";
pub(crate) const FIRST_COLOR: &str = "0";
pub(crate) const FIRST_TAKE: &str = "1";
