// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One plugin from its making to its end: its sound engine (the component) and its controls (the controller), their
//! connection, its buses, its processing set up and started, its delay, and its two blocks of saved state.
//!
//! The order of each step follows Ardour's `VST3PI` (`libs/ardour/vst3_plugin.cc`, GPL-2.0-or-later): the component
//! made and initialized, its controller made from its controller class or found on the component itself, the two
//! connected, the component's state given to the controller, the main buses activated, processing set up, and the
//! component activated, its delay read, and processing started; the state saved and restored as `save_state` and
//! `load_state` do, the component's block given to the controller too.

#![expect(
    unsafe_code,
    reason = "the plugin is called through VST3's C interfaces, each block saying why it is sound"
)]

use std::ffi::c_void;
use std::sync::mpsc::Sender;

use llamatron_plugin_host::commands::{ClassId, PluginRole, PluginState, ProcessingMode};
use llamatron_plugin_host::shared_block::BLOCK_CAPACITY;
use vst3::Steinberg::Vst::{
    BusDirections_, BusInfo, IAudioProcessor, IAudioProcessorTrait, IComponent, IComponentHandler,
    IComponentTrait, IConnectionPoint, IConnectionPointTrait, IEditController,
    IEditControllerTrait, MediaTypes_, ProcessModes_, ProcessSetup, SymbolicSampleSizes_,
};
use vst3::Steinberg::{kResultOk, FUnknown, IBStream, IPluginBaseTrait, IPluginFactoryTrait, TUID};
use vst3::{ComPtr, ComWrapper, Interface};

use super::host_interfaces::{ComponentHandler, HostApplication, MemoryStream};
use super::module::PluginModule;
use super::{HostNews, HostingError};

/// VST3's yes and no as bytes.
const ON: u8 = 1;
const OFF: u8 = 0;

/// A plugin made, set up and processing.
pub(crate) struct HostedPlugin {
    class: ClassId,
    component: ComPtr<IComponent>,
    processor: ComPtr<IAudioProcessor>,
    controller: Option<ComPtr<IEditController>>,
    is_controller_separate: bool,
    connection: Option<(ComPtr<IConnectionPoint>, ComPtr<IConnectionPoint>)>,
    host: ComWrapper<HostApplication>,
    _handler: ComWrapper<ComponentHandler>,
}

/// How the plugin is to process: its sample rate, mode and role.
#[derive(Clone, Copy)]
pub(crate) struct ProcessingSetup {
    pub(crate) sample_rate: f64,
    pub(crate) mode: ProcessingMode,
    pub(crate) role: PluginRole,
}

impl HostedPlugin {
    /// Make the bundle's class of the role set up: the class asked for where it is one of the bundle's in that role,
    /// else its first in that role.
    pub(crate) fn create(
        module: &PluginModule,
        wanted: Option<ClassId>,
        news: Sender<HostNews>,
        setup: ProcessingSetup,
    ) -> Result<HostedPlugin, HostingError> {
        let fitting: Vec<ClassId> = module
            .classes()
            .into_iter()
            .filter(|class| class.is_of(setup.role))
            .map(|class| class.id)
            .collect();
        let none_fits = match setup.role {
            PluginRole::Synth => HostingError::IsEffect,
            PluginRole::Effect => HostingError::IsSynth,
        };
        let class = wanted
            .filter(|wanted| fitting.contains(wanted))
            .or_else(|| fitting.first().copied())
            .ok_or(none_fits)?;
        let host = ComWrapper::new(HostApplication);
        let component: ComPtr<IComponent> = make(module, &class)?;
        // SAFETY: the component is live and initialized once, with the host's live application.
        if unsafe { component.initialize(as_unknown(&host)) } != kResultOk {
            return Err(HostingError::NotMade);
        }
        let handler = ComWrapper::new(ComponentHandler::new(news));
        let mut plugin = HostedPlugin {
            class,
            processor: component.cast().ok_or(HostingError::NotMade)?,
            controller: None,
            is_controller_separate: false,
            connection: None,
            component,
            host,
            _handler: handler,
        };
        plugin.add_controller(module)?;
        plugin.give_controller_the_state();
        plugin.start(setup)?;
        Ok(plugin)
    }

    pub(crate) fn class(&self) -> ClassId {
        self.class
    }

    pub(crate) fn processor(&self) -> &ComPtr<IAudioProcessor> {
        &self.processor
    }

    pub(crate) fn controller(&self) -> Option<&ComPtr<IEditController>> {
        self.controller.as_ref()
    }

    /// The plugin's delay in samples, as it reports it now.
    pub(crate) fn delay(&self) -> u32 {
        // SAFETY: the processor is live and active.
        unsafe { self.processor.getLatencySamples() }
    }

    /// Each audio bus's channels in a direction, input or output.
    pub(crate) fn bus_channels(&self, direction: u32) -> Vec<usize> {
        let media = MediaTypes_::kAudio as i32;
        // SAFETY: the component is live; each info is written by the plugin into a zeroed structure of its type.
        unsafe {
            (0..self.component.getBusCount(media, direction as i32))
                .map(|index| {
                    let mut info: BusInfo = std::mem::zeroed();
                    let found =
                        self.component.getBusInfo(media, direction as i32, index, &mut info);
                    if found == kResultOk {
                        usize::try_from(info.channelCount).unwrap_or(0)
                    } else {
                        0
                    }
                })
                .collect()
        }
    }

    /// The plugin's two blocks of saved state.
    pub(crate) fn state(&self) -> PluginState {
        let component = ComWrapper::new(MemoryStream::default());
        let controller = ComWrapper::new(MemoryStream::default());
        // SAFETY: the component and controller are live, and each stream lives through the call.
        unsafe {
            self.component.getState(as_stream(&component));
            if let Some(edit) = &self.controller {
                edit.getState(as_stream(&controller));
            }
        }
        PluginState { component: component.bytes(), controller: controller.bytes() }
    }

    /// Give the plugin back its two blocks of saved state.
    pub(crate) fn restore(&self, state: &PluginState) {
        let component = ComWrapper::new(MemoryStream::from_bytes(state.component.clone()));
        let controller = ComWrapper::new(MemoryStream::from_bytes(state.controller.clone()));
        // SAFETY: the component and controller are live, and each stream lives through the call.
        unsafe {
            self.component.setState(as_stream(&component));
            if let Some(edit) = &self.controller {
                component.rewind();
                edit.setComponentState(as_stream(&component));
                edit.setState(as_stream(&controller));
            }
        }
    }

    /// Find or make the controller, and connect it to the component.
    fn add_controller(&mut self, module: &PluginModule) -> Result<(), HostingError> {
        if let Some(controller) = self.component.cast::<IEditController>() {
            self.controller = Some(controller);
        } else {
            self.controller = self.make_separate_controller(module)?;
            self.is_controller_separate = self.controller.is_some();
        }
        if let Some(controller) = &self.controller {
            // SAFETY: the handler lives as long as the plugin, which clears it before it ends.
            unsafe {
                controller.setComponentHandler(
                    self._handler
                        .as_com_ref::<IComponentHandler>()
                        .map_or(std::ptr::null_mut(), |handler| handler.as_ptr()),
                );
            }
        }
        self.connect();
        Ok(())
    }

    /// Make and initialize the controller of the component's controller class, where it names one.
    fn make_separate_controller(
        &self,
        module: &PluginModule,
    ) -> Result<Option<ComPtr<IEditController>>, HostingError> {
        // SAFETY: TUID is plain data, written whole by the component where it has a controller class.
        let mut id: TUID = unsafe { std::mem::zeroed() };
        // SAFETY: the component is live and writes the ID into the room given.
        if unsafe { self.component.getControllerClassId(&mut id) } != kResultOk {
            return Ok(None);
        }
        let controller: ComPtr<IEditController> = make(module, &id.map(|byte| byte as u8))?;
        // SAFETY: the controller is live and initialized once, with the host's live application.
        if unsafe { controller.initialize(as_unknown(&self.host)) } != kResultOk {
            return Err(HostingError::NotMade);
        }
        Ok(Some(controller))
    }

    /// Connect the component's and controller's connection points, where both have one and are apart.
    fn connect(&mut self) {
        let points = self.controller.as_ref().filter(|_| self.is_controller_separate).and_then(
            |controller| {
                Some((
                    self.component.cast::<IConnectionPoint>()?,
                    controller.cast::<IConnectionPoint>()?,
                ))
            },
        );
        if let Some((component, controller)) = points {
            // SAFETY: both points are live and stay connected until the plugin disconnects them in drop.
            unsafe {
                component.connect(controller.as_ptr());
                controller.connect(component.as_ptr());
            }
            self.connection = Some((component, controller));
        }
    }

    /// Give the controller the component's state, so that its controls show the sound engine's settings.
    fn give_controller_the_state(&self) {
        let Some(controller) = self.controller.as_ref().filter(|_| self.is_controller_separate)
        else {
            return;
        };
        let stream = ComWrapper::new(MemoryStream::default());
        // SAFETY: the component and controller are live, and the stream lives through both calls.
        unsafe {
            if self.component.getState(as_stream(&stream)) == kResultOk {
                stream.rewind();
                controller.setComponentState(as_stream(&stream));
            }
        }
    }

    /// Activate the main buses, set up processing, activate the component and start processing.
    fn start(&self, setup: ProcessingSetup) -> Result<(), HostingError> {
        let mut process_setup = ProcessSetup {
            processMode: match setup.mode {
                ProcessingMode::Realtime => ProcessModes_::kRealtime as i32,
                ProcessingMode::Offline => ProcessModes_::kOffline as i32,
            },
            symbolicSampleSize: SymbolicSampleSizes_::kSample32 as i32,
            maxSamplesPerBlock: BLOCK_CAPACITY as i32,
            sampleRate: setup.sample_rate,
        };
        // SAFETY: the component and processor are live and not yet active.
        unsafe {
            self.activate_main_buses(setup.role);
            if self.processor.setupProcessing(&mut process_setup) != kResultOk {
                return Err(HostingError::NotMade);
            }
            if self.component.setActive(ON) != kResultOk {
                return Err(HostingError::NotMade);
            }
            self.processor.setProcessing(ON);
        }
        Ok(())
    }

    /// Turn on the main event input and the main audio output, and of the audio inputs only an effect's main one, which
    /// the sound to be shaped comes in on; a plugin may give silence in place of an input that is off.
    ///
    /// # Safety
    /// The component must be live and not active.
    unsafe fn activate_main_buses(&self, role: PluginRole) {
        let (audio, event) = (MediaTypes_::kAudio as i32, MediaTypes_::kEvent as i32);
        let (input, output) = (BusDirections_::kInput as i32, BusDirections_::kOutput as i32);
        // SAFETY: as the caller promises, the component is live and not active.
        unsafe {
            if self.component.getBusCount(event, input) > 0 {
                self.component.activateBus(event, input, 0, ON);
            }
            for index in 0..self.component.getBusCount(audio, input) {
                let state = match index == 0 && role == PluginRole::Effect {
                    true => ON,
                    false => OFF,
                };
                self.component.activateBus(audio, input, index, state);
            }
            if self.component.getBusCount(audio, output) > 0 {
                self.component.activateBus(audio, output, 0, ON);
            }
        }
    }
}

impl Drop for HostedPlugin {
    fn drop(&mut self) {
        // SAFETY: every object is live; each is stopped, disconnected and terminated once, in Ardour's order.
        unsafe {
            self.processor.setProcessing(OFF);
            self.component.setActive(OFF);
            if let Some((component, controller)) = self.connection.take() {
                component.disconnect(controller.as_ptr());
                controller.disconnect(component.as_ptr());
            }
            if let Some(controller) = &self.controller {
                controller.setComponentHandler(std::ptr::null_mut());
                if self.is_controller_separate {
                    controller.terminate();
                }
            }
            self.component.terminate();
        }
    }
}

/// Make an object of a class, for an interface.
fn make<I: Interface>(module: &PluginModule, class: &ClassId) -> Result<ComPtr<I>, HostingError> {
    let mut made: *mut c_void = std::ptr::null_mut();
    // SAFETY: the factory is live; the class and interface IDs are whole TUIDs; the factory writes an owned
    // reference of the interface asked for, or nothing.
    unsafe {
        let result = module.factory().createInstance(
            class.as_ptr().cast(),
            I::IID.as_ptr().cast(),
            &mut made,
        );
        if result != kResultOk {
            return Err(HostingError::NotMade);
        }
        ComPtr::from_raw(made.cast()).ok_or(HostingError::NotMade)
    }
}

/// The host application as the plugin's context.
fn as_unknown(host: &ComWrapper<HostApplication>) -> *mut FUnknown {
    host.as_com_ref::<vst3::Steinberg::Vst::IHostApplication>()
        .map_or(std::ptr::null_mut(), |application| application.as_ptr().cast())
}

/// A memory stream as the plugin's stream.
fn as_stream(stream: &ComWrapper<MemoryStream>) -> *mut IBStream {
    stream.as_com_ref::<IBStream>().map_or(std::ptr::null_mut(), |stream| stream.as_ptr())
}
