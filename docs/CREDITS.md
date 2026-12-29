# Credits

llamatron is Copyright (C) 2026 Michael DeHaan, released under the GNU General
Public License, version 3 or later. The license's full text is the file `LICENSE`
beside llamatron's [source](https://github.com/mpdehaan/llamatron). The Mac app
has it too, with the licenses of FluidSynth and GeneralUser GS: Control-click
llamatron, choose Show Package Contents, and open `Contents/Resources/licenses`.

llamatron has benefited from the open source projects and public domain music
below. [Notices](#notices), at the end, has the notices and the full licenses of
what is built into it.

## Code we've read

The built-in synths and effects have learned significantly or in part from many open source projects, whose licenses are
compatible with llamatron's. The implementations are llamatron's own and are frequently modified. In the
code, a comment above each algorithm names the work it follows and its license.

| Work | Author | License | What llamatron uses |
| --- | --- | --- | --- |
| [sst-effects](https://github.com/surge-synthesizer/sst-effects) | the Surge Synth Team | GPL-3.0-or-later | MultiTap's crossfade to a changed tap time: half the delay long, held between 10 and 500 ms, a change during a fade waiting for it to end (`src/synthesis/src/effects/multitap/sound.rs`) |
| [sst-basic-blocks](https://github.com/surge-synthesizer/sst-basic-blocks) | the Surge Synth Team | GPL-3.0-or-later | The places of Ultrasawrus's saws from left to right, neighbors in tune on opposite sides (`src/synthesis/src/dsp/unison.rs`) |
| [Mesen2](https://github.com/SourMesen/Mesen2) | Sour | GPL-3.0 | PowerCart's duties, noise periods and sweep, its triangle through the mixer's curve, and the Chip fall envelope (`src/synthesis/src/synth/oscillators/power_cart/sound.rs`) |
| [setBfree](https://github.com/pantherb/setBfree) | Fredrik Kilander, Robin Gareus and others | GPL-2.0-or-later | Rotary's rotors: their speeds, inertia, sizes and reflections (`src/synthesis/src/effects/rotary/sound.rs`); the Organ's key click, each contact making and breaking as it closes and switching its footage's wheel on and off, and over them a short burst of the key's sixth harmonic, after the key click of Jussi Pekonen, Tapani Pihlajamäki and Vesa Välimäki's tonewheel organ model, DAFx-11 (`src/synthesis/src/synth/oscillators/organ/sound.rs`) |
| [AnalogTapeModel](https://github.com/jatinchowdhury18/AnalogTapeModel) | Jatin Chowdhury, the drift after Michael Hampton's ZetaCarinaeModules | GPL-3.0 | Wow & Flutter's measured capstan wave, and its drift (`src/synthesis/src/effects/wow_flutter/sound.rs`) |
| [Airwindows](https://github.com/airwindows/airwindows) | Chris Johnson | MIT | Wow & Flutter's uneven turns (`src/synthesis/src/effects/wow_flutter/sound.rs`) |
| [hiir](http://ldesoras.free.fr/prod.html#src_hiir) | Laurent de Soras | WTFPL | The halfband that oversamples the saturating filters and Drone's overdriven band-pass: its polyphase all-pass design's coefficients, after its Upsampler2x and Downsampler2x (`src/synthesis/src/dsp/oversample.rs`); the same coefficients in the low-pass that keeps Texture Space's shimmer from folding (`src/synthesis/src/dsp/halfband.rs`) |
| [chowdsp_utils](https://github.com/Chowdhury-DSP/chowdsp_utils) | Jatin Chowdhury | GPL-3.0 (its DSP modules) | MultiTap's Analog mode: the bucket-brigade device's input and output filters as sums of complex one-poles and their stepping at the clock's ticks, after Martin Holters and Julian Parker, "A Combined Model for a Bucket Brigade Device and its Input and Output Filters", DAFx-18 (`src/synthesis/src/effects/multitap/bucket_brigade.rs`) |
| [Streams](https://github.com/pichenettes/eurorack/tree/master/streams), Mutable Instruments | Emilie Gillet, 2014 | MIT | The photoresistor cell's light history, the vactrol's: a cell tiring under light and resting in the dark; its rise and fall each in a quick part and a slow one. The fall's quick part and the dose of light that lengthens its slow one follow Antonin Najnudel, Rémy Müller, Thomas Hélie and David Roze, "Power-balanced dynamic modeling of vactrols", DAFx 2023 (CC BY 4.0) (`src/synthesis/src/synth/photocell.rs`) |
| [stmlib](https://github.com/pichenettes/stmlib) | Emilie Gillet | MIT | The polyBLEP that smooths the jumps of the LFOs', Basic's, the SID pulse's, Asheville's, Drone's and Growl's waves, the one-sample-delayed BLEP of the SID's hard sync, and the same BLEP writing each step of Speech's Toy into the output (`src/synthesis/src/dsp/blep.rs`); the soft limit after Drone's band-pass, after its SoftLimit (`src/synthesis/src/dsp/saturation.rs`) |
| [Plaits](https://github.com/pichenettes/eurorack/tree/master/plaits), Mutable Instruments | Emilie Gillet, 2016 | MIT | Asheville's variable-shape waves and its Snap, the detuning curve that settles on unison, fifths and octaves (`src/synthesis/src/synth/oscillators/asheville/sound.rs`), the band-limited hard sync of the SID (`src/synthesis/src/synth/oscillators/sid/synced.rs`), Bitcrush's Rate, its holds falling between samples (`src/synthesis/src/effects/bitcrush/sound.rs`), and Speech's Toy voice restarted at its exact fractional pitch period, so that high notes stay in tune (`src/synthesis/src/synth/oscillators/speech/toy.rs`) |
| [reSID](https://github.com/libsidplayfp/resid) | Dag Lem, 2010 | GPL-2.0-or-later | The SID engine's waveform converter: the uneven, unterminated resistor ladder its saw, triangle and noise go through (`src/synthesis/src/synth/oscillators/sid/converter.rs`); and its noise's shift register (`src/synthesis/src/synth/oscillators/sid/noise.rs`) |
| [SameBoy](https://github.com/LIJI32/SameBoy) | Lior Halphon, 2015 to 2026 | MIT (Expat) | The band-limited steps that SID's and Pocket's noise is drawn with (`src/synthesis/src/dsp/steps.rs`), and Pocket's noise register (`src/synthesis/src/synth/oscillators/pocket/noise.rs`) |
| [Open303](https://sourceforge.net/p/open303/code) | Robin Schmidt, www.rs-met.com, 2009 | MIT | Oh3's saw and square, the coupling filters around the Diode filter and after each of Growl's oscillators, the Diode filter itself and its measured Env amount mapping, and the all-passes that make Drone's stereo side (`src/synthesis/src/synth/oscillators/oh3/sound.rs`, `src/synthesis/src/dsp/one_pole.rs` and `src/synthesis/src/synth/filters/diode/sound.rs`) |
| [EQP-WDF-1A](https://github.com/ABSounds/EQP-WDF-1A) | Alberto Barrera | GPL-3.0 | The Program EQ's passive network: its circuit, its component values and its tree of series and parallel joins (`src/synthesis/src/effects/program_eq/network.rs`) |
| [model909](https://github.com/DMDaudio/model909) | DMDaudio | MIT | The times and levels of the 1983 machine's circuits that MechaDrum's Held kick, Gated snare, Even clap, Clipped rim and Triangle tom follow, from its write-up (`src/synthesis/src/drums/`) |
| [MAME](https://github.com/mamedev/mame) | Frank Palazzolo, Aaron Giles, Jonathan Gevaryahu, Raphael Nabet, Couriersud and Michael Zapf | BSD-3-Clause | Speech's Toy mode (`src/synthesis/src/synth/oscillators/speech/toy.rs` and `src/synthesis/src/synth/oscillators/speech/constants/chip.rs`) |
| The letter-to-sound program of John A. Wasser, 1985, after NRL Report 7948 by H. S. Elovitz, R. W. Johnson, A. McHugh and J. E. Shore, 1976 | John A. Wasser; the U.S. Naval Research Laboratory | public domain | Speech's letter rules, which turn spelling into speech sounds, and its reading of digits as words (`src/synthesis/src/synth/oscillators/speech/letter_rules.rs`) |
| [The CMU Pronouncing Dictionary](https://github.com/cmusphinx/cmudict) | Carnegie Mellon University, 1993 to 2015 | BSD-2-Clause | Speech's word list: every word's sounds and stress, looked up before the letter rules, the dictionary built into the program unchanged with its notice (`src/synthesis/src/synth/oscillators/speech/cmudict.dict`, `cmudict_license.txt` and `dictionary.rs`) |
| [Festival](https://github.com/festvox/festival) | the Centre for Speech Technology Research, University of Edinburgh | its own permissive license | Speech's lengths of its sounds: Klatt's duration rules, and each sound's inherent and shortest length (`src/synthesis/src/synth/oscillators/speech/lengths.rs` and `src/synthesis/src/synth/oscillators/speech/sounds.rs`) |
| [eSpeak NG](https://github.com/espeak-ng/espeak-ng) | the eSpeak NG contributors, after Jonathan Duddington's eSpeak | GPL-3.0-or-later | Speech's breath under the voice: noise through a one-pole and halved in the second half of each pitch period (`src/synthesis/src/synth/oscillators/speech/toy.rs`); the Computer mode's cascade order, the parallel branch's alternating signs and the noise's one-pole (`src/synthesis/src/synth/oscillators/speech/computer.rs`); how each consonant bends the vowels beside it, its `Vowelin` and `Vowelout` lines and `AdjustFormants`'s moves (`src/synthesis/src/synth/oscillators/speech/constants/sounds.rs`, `sounds.rs`, `frames.rs`); its English vowels' amplitudes by stress (`frames.rs`); the voice's top, F6 to F8 fixed in the cascade (`computer.rs`); the Robot 1 voice's formants, from its UniversalRobot voice variant (`constants/voices.rs`) |
| [Ardour](https://github.com/Ardour/ardour) | Paul Davis, Robin Gareus and the Ardour contributors | GPL-2.0-or-later | How a VST3 plugin is hosted: its bundle opened and its factory read, a synth told from an effect by its "Instrument" sub-category, the order its sound engine and controls are made, connected, set up and started, its saved state's two blocks, the host's own objects it calls, its controllers through its MIDI mapping, and its own window (`src/plugin_host/src/found.rs`, `src/plugin_host/src/hosting/`); and how an audio input on a second interface follows the clock of the one that plays: a delay-locked loop, with its coefficients, that steers the place the input is read from (`src/backend/src/input/slot.rs`) |
| [Pink Trombone](https://dood.al/pinktrombone/), as the [Faust libraries](https://github.com/grame-cncm/faustlibraries)' `pinktrombone.lib` holds it | Neil Thapen | MIT | The Computer mode's LF glottal pulse from Rd (`src/synthesis/src/synth/oscillators/speech/glottal.rs`) |

[The CMU Pronouncing Dictionary's notice](#the-cmu-pronouncing-dictionary) is at
the end of this page.

The application's code is compiled with these libraries:

| Work | Author | License | What llamatron uses |
| --- | --- | --- | --- |
| [serde](https://github.com/serde-rs/serde) | Erick Tryzelaar and David Tolnay | MIT or Apache-2.0 | Writing what the application shows for its page to draw, and reading what the page reports back (`src/ux/`) |
| [serde_json](https://github.com/serde-rs/json) | Erick Tryzelaar and David Tolnay | MIT or Apache-2.0 | That writing and reading as JSON text, and the application's sample pages read from JSON files (`src/ux/`) |
| [ts-rs](https://github.com/Aleph-Alpha/ts-rs) | Moritz Bischof | MIT | The page's TypeScript types, written from the application's Rust types (`src/ux/`) |
| [yaml-rust2](https://github.com/Ethiraric/yaml-rust2) | Yuheng Chen, Ethiraric and David Aguilar | MIT or Apache-2.0 | Reading a set's file (`src/model/src/file/data/loading.rs`) |
| [flate2](https://github.com/rust-lang/flate2-rs) | Alex Crichton and Josh Triplett | MIT or Apache-2.0 | Compressing the Live set that an export writes, and reading the compressed template it starts from (`src/exporters/src/live.rs`) |
| [sha2](https://github.com/RustCrypto/hashes) | the RustCrypto Developers | MIT or Apache-2.0 | Turning a seed written as text into the random source's first numbers (`src/math/src/mersenne_twister.rs`) |
| [unicode-width](https://github.com/unicode-rs/unicode-width) | kwantam and Manish Goregaokar | MIT or Apache-2.0 | How many character cells wide each character of a drawing's text is (`src/drawing/src/text.rs`) |
| [rustfft](https://github.com/ejmahler/RustFFT) | Allen Welkie and Elliott Mahler | MIT or Apache-2.0 | Building the oscillators' wavetables with no harmonic above half the sample rate (`src/synthesis/src/synth/oscillators/tables.rs`), and the spectrum the synths' tests measure a sound by (`src/synthesis/src/dsp/spectrum.rs`) |
| [cpal](https://github.com/RustAudio/cpal) | the RustAudio contributors | Apache-2.0 | The stream of sound to the computer's sound output (`src/backend/src/audio/player.rs`), and the streams from its audio inputs (`src/backend/src/input/stream.rs`) |
| [rtrb](https://github.com/mgeier/rtrb) | Stjepan Glavina and Matthias Geier | MIT or Apache-2.0 | The queues between the audio thread and the other threads, which take no lock (`src/backend/src/engine/events.rs`) |
| [midir](https://github.com/Boddlnagg/midir) | Patrick Reisert | MIT | The computer's MIDI inputs (`src/backend/src/midi_input.rs`), and its MIDI outputs where CoreMIDI is not (`src/backend/src/sender/outputs.rs`) |
| [coremidi](https://github.com/chris-zen/coremidi) | Christian Perez-Llamas | MIT | The MIDI outputs on macOS (`src/backend/src/sender/coremidi.rs`) |
| [libloading](https://github.com/nagisa/rust_libloading) | Simonas Kazlauskas | ISC | Loading the FluidSynth library while the program runs (`src/backend/src/fluid/mod.rs`) |
| [libc](https://github.com/rust-lang/libc) | the Rust Project's contributors | MIT or Apache-2.0 | The system's clock that notes are timed on (`src/backend/src/audio/clock.rs`), and the audio threads' priority (`src/audio_thread/src/lib.rs`); the memory and pipes shared with a plugin's process (`src/plugin_host/src/shared_block.rs`); Ctrl+C in a terminal, which cancels an export (`src/ux/tauri/src/platform.rs`) |
| [thiserror](https://github.com/dtolnay/thiserror) | David Tolnay | MIT or Apache-2.0 | The error types of the sound output, the MIDI outputs and FluidSynth (`src/backend/src/`) |
| [log](https://github.com/rust-lang/log) | the Rust Project Developers | MIT or Apache-2.0 | The warnings of the sound output and the MIDI outputs (`src/backend/src/`) |
| [Tauri](https://github.com/tauri-apps/tauri), with its [wry](https://github.com/tauri-apps/wry) and [tao](https://github.com/tauri-apps/tao) | the Tauri Programme within The Commons Conservancy; tao with the winit contributors | MIT or Apache-2.0 (tao Apache-2.0) | The application itself: the system's web engine showing the page, and the calls between the page and llamatron (`src/ux/tauri/`) |
| [Tauri's dialog plugin](https://github.com/tauri-apps/plugins-workspace), with its file system plugin | the Tauri Programme within The Commons Conservancy | MIT or Apache-2.0 | The system's own chooser of files and folders, from Open… and Export (`src/ux/tauri/src/file_chooser.rs`) |
| [rfd](https://github.com/PolyMeilex/rfd) | Bartłomiej Maryńczak | MIT | The dialog plugin's way to the system's chooser |
| [objc2](https://github.com/madsmtm/objc2), with objc2-app-kit and objc2-uniform-type-identifiers | Mads Marquart | MIT (objc2-app-kit and objc2-uniform-type-identifiers Zlib, Apache-2.0 or MIT) | Asking macOS for its own About panel (`src/ux/tauri/src/platform.rs`), and the chooser's file kinds; a VST3 plugin's own window (`src/plugin_host/src/hosting/window.rs`) |
| [vst3](https://github.com/coupler-rs/vst3-rs), with com-scrape-types | Micah Johnston | MIT or Apache-2.0 | The VST3 interfaces, generated from Steinberg's headers, that llamatron's own hosting of a plugin calls and implements (`src/plugin_host/src/hosting/`) |
| [core-foundation](https://github.com/servo/core-foundation-rs) | the Servo Project Developers | MIT or Apache-2.0 | Opening a VST3 plugin's bundle on macOS (`src/plugin_host/src/hosting/module.rs`) |
| [option-ext](https://github.com/soc/option-ext) | Simon Ochsenreither | MPL-2.0 | A helper of the library that finds the system's folders for Tauri, built into the application's program; its source is on crates.io under its license |
| [cssparser](https://github.com/servo/rust-cssparser) and cssparser-macros | Simon Sapin | MPL-2.0 | Only while building: Tauri reads the built page with them before embedding it |
| [selectors](https://github.com/servo/stylo) | the Servo Project Developers | MPL-2.0 | Only while building, as cssparser |
| [dtoa-short](https://github.com/upsuper/dtoa-short) | Xidorn Quan | MPL-2.0 | Only while building, as cssparser |
| [Preact](https://github.com/preactjs/preact) | Jason Miller | MIT | Putting what the application shows on its page, changing only what differs (`src/ux/tauri/web/`) |
| [Tauri's JavaScript library](https://github.com/tauri-apps/tauri) | the Tauri Programme within The Commons Conservancy | MIT or Apache-2.0 | The page's calls to llamatron (`src/ux/tauri/web/src/bridge.ts`) |
| [Font Awesome Free](https://github.com/FortAwesome/Font-Awesome), its solid icons | the Font Awesome Team, Fonticons, Inc. | the icons CC-BY-4.0, the code MIT | The icons on the application's page, only those it draws (`src/ux/tauri/web/src/icons.tsx`) |
| [Inter](https://github.com/rsms/inter) | the Inter Project Authors | OFL-1.1 | The type of the application's labels and headings, its latin letters as the Fontsource project publishes them, with its license (`src/ux/tauri/web/fonts/labels/`) |
| [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) | the JetBrains Mono Project Authors | OFL-1.1 | The type of the application's numbers, as Inter, with its license (`src/ux/tauri/web/fonts/numbers/`) |
| [VT323](https://github.com/phoikoi/VT323) | the VT323 Project Authors (Peter Hull) | OFL-1.1 | The pixel type of the application's display, as Inter, with its license (`src/ux/tauri/web/fonts/glass/`) |

llamatron plays General MIDI sounds through the following, which are sometimes installed separately ([Installing](INSTALLING.md)) and are then not always part of the program depending on build parameters:

| Work | Author | License | What llamatron uses |
| --- | --- | --- | --- |
| [FluidSynth](https://github.com/FluidSynth/fluidsynth) | Peter Hanappe and others | LGPL-2.1-or-later | Plays the General MIDI sounds. The llamatron app includes version 2.6.4 ([source code](https://github.com/FluidSynth/fluidsynth/tree/v2.6.4)). |
| [GCE-Math](https://github.com/kthohr/gcem) | Keith O'Hara | Apache-2.0 | The mathematics FluidSynth's tables are calculated with, compiled into the packaged app's FluidSynth |
| [GeneralUser GS](https://github.com/mrbumpy409/GeneralUser-GS) | S. Christian Collins | the GeneralUser GS license, version 2.0 | The SoundFont that FluidSynth plays, inside the packaged app or downloaded by `make install-fluidsynth` (`user_scripts/install_fluidsynth.sh`) |

Other tools used include:

| Work | Author | License | What llamatron uses |
| --- | --- | --- | --- |
| [Vite](https://github.com/vitejs/vite) | Evan You and the Vite contributors | MIT | Building the page into the files the program embeds |
| [@preact/preset-vite](https://github.com/preactjs/preset-vite) | the Preact Team | MIT | Building the page's Preact code |
| [TypeScript](https://github.com/microsoft/TypeScript) | the TypeScript authors | Apache-2.0 | Checking the page's types |
| [ESLint](https://github.com/eslint/eslint), with its rules (@eslint/js) | the OpenJS Foundation and the ESLint contributors | MIT | Linting the page's code (`src/ux/tauri/web/eslint.config.js`) |
| [typescript-eslint](https://github.com/typescript-eslint/typescript-eslint) | the typescript-eslint contributors | MIT | ESLint's rules for the page's TypeScript, which read its types |
| [Prettier](https://github.com/prettier/prettier) | James Long and the Prettier contributors | MIT | The layout of the page's code and style sheets (`src/ux/tauri/web/.prettierrc.json`) |
| [Lightning CSS](https://github.com/parcel-bundler/lightningcss) | Devon Govett and the Parcel contributors | MPL-2.0 | Vite's reading of the page's style sheets |
| [Tauri's command-line tool](https://github.com/tauri-apps/tauri) | the Tauri Programme within The Commons Conservancy | MIT or Apache-2.0 | Packaging the application as a Mac app (`make build-app`), and its copy of [create-dmg](https://github.com/create-dmg/create-dmg) (Andrey Tarantsov, MIT) the disk image (`make -f Makefile.dev build-download`) |
| [dmgbuild](https://github.com/dmgbuild/dmgbuild), with [ds_store](https://github.com/al45stair/ds_store) and [mac_alias](https://github.com/al45stair/mac_alias) | Alastair Houghton; dmgbuild with The Qt Company | MIT | Writing the saved arrangement of the disk image's window (`src/ux/tauri/disk_image/arrangement.ds_store`) |
| [CMake](https://gitlab.kitware.com/cmake/cmake) | Kitware and the CMake contributors | BSD-3-Clause | Building the packaged app's FluidSynth (`development/scripts/make_app_parts.sh`) |
| [Playwright](https://github.com/microsoft/playwright) | the Playwright authors | Apache-2.0 | Running the built page headless for its tests (`make -f Makefile.dev test-page`) |
| [WebKit](https://github.com/WebKit/WebKit), as Playwright builds it | the WebKit authors | BSD-2-Clause and LGPL-2.1 | The web engine the page's tests run in, fetched by Playwright into the scratch folder |
| [resvg](https://github.com/linebender/resvg), with usvg and tiny-skia | Yevhenii Reizner and the Linebender contributors | MIT or Apache-2.0 (tiny-skia BSD-3-Clause) | Drawing the circuit board of the application's boot into its picture (`development/helper/src/circuit_board/`) |
| [jpeg-encoder](https://github.com/vstroebel/jpeg-encoder) | Volker Ströbel, and in part the Independent JPEG Group | MIT or Apache-2.0, and IJG | Saving the circuit board's picture as a JPEG; this software is based in part on the work of the Independent JPEG Group |
| [caniuse-lite](https://github.com/browserslist/caniuse-lite) | Ben Briggs, from the data of caniuse.com by Alexis Deveria | CC-BY-4.0 | Which web engines the built page must work in, for Vite's tools |
| [syn](https://github.com/dtolnay/syn), with [proc-macro2](https://github.com/dtolnay/proc-macro2) and [quote](https://github.com/dtolnay/quote) | David Tolnay; proc-macro2 with Alex Crichton | MIT or Apache-2.0 | Reading the Rust code for the checks of its style (`development/checks/`) |
| [toml_edit](https://github.com/toml-rs/toml) | the toml-rs contributors | MIT or Apache-2.0 | Reading the crates' manifests and the lint limits for those checks (`development/checks/src/crate_lines.rs`) |
| [sha2](https://github.com/RustCrypto/hashes) | the RustCrypto Developers | MIT or Apache-2.0 | The checksums of the comparisons' recorded answers (`development/helper/src/digests.rs`) |
| [assert_no_alloc](https://github.com/Windfisch/rust-assert-no-alloc) | Florian Jung | BSD-1-Clause | The tests that the audio callback allocates nothing (`src/backend/src/engine/tests.rs`) |
| [cargo-nextest](https://github.com/nextest-rs/nextest) | the nextest contributors | MIT or Apache-2.0 | Running the tests, each in a process of its own (`make -f Makefile.dev check`) |
| [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) | Embark Studios and Jake Shadle | MIT or Apache-2.0 | Checking that the license of every library is compatible with llamatron's (`src/deny.toml`) |
| [cargo-machete](https://github.com/bnjbvr/cargo-machete) | Benjamin Bouvier | MIT | Finding libraries a crate names and does not use |
| [VitePress](https://github.com/vuejs/vitepress) | Evan You | MIT | Building the documentation website from these pages (`make build-site`) |
| [Mermaid](https://github.com/mermaid-js/mermaid), with [vitepress-plugin-mermaid](https://github.com/emersonbottero/vitepress-plugin-mermaid) | the Mermaid contributors; the plugin by Emerson Bottero | MIT | Drawing the website's diagrams |

JetBrains Mono is a trademark of JetBrains s.r.o. Font Awesome is a trademark
of Fonticons, Inc.

## Research Consulted

These projects and papers were read to check how sounds behave and to choose
designs. The projects whose algorithms are used are in the table at the top of
this page. The papers whose equations or measurements are used are here, each
with what was taken from it.

| Work | License | What was read |
| --- | --- | --- |
| [Mutable Instruments eurorack](https://github.com/pichenettes/eurorack) | MIT (the STM32 modules), GPL-3.0-or-later (Edges, Grids, Branches) | Oscillators, filters, envelopes and effects across Plaits, Braids, Rings, Elements, Clouds, Beads, Warps, Tides, Stages and Peaks |
| [VCV Fundamental](https://github.com/VCVRack/Fundamental) | GPL-3.0-or-later | The VCO's minBLEP and sync, the VCF's oversampling, the wavetable VCO, the ADSR |
| [Befaco for VCV](https://github.com/VCVRack/Befaco) | GPL-3.0-or-later | Through-zero FM, DPW waves and ADAA wavefolding |
| [Bogaudio Modules](https://github.com/bogaudio/BogaudioModules) | GPL-3.0-or-later | Oscillators, multimode filters and the low-pass gate |
| [Audible Instruments](https://github.com/VCVRack/AudibleInstruments) | GPL-3.0-or-later | The Ripples OTA filter emulation |
| [Surge XT](https://github.com/surge-synthesizer/surge) | GPL-3.0-or-later | Its oscillators, including the Modern oscillator's DPW |
| [Pult-EQ](https://github.com/consint/Pult-EQ) | GPL-3.0 | Its passive program equalizer and its knobs' ranges |
| [faust-wdf-library](https://github.com/droosenb/faust-wdf-library) | MIT | Its wave digital filter adaptors and its passive program equalizer example |
| [Faust libraries](https://github.com/grame-cncm/faustlibraries) | STK-4.3 | `wdmodels.lib`, its wave digital filters, and `filters.lib`'s peaking and shelving equalizers |
| [Vital](https://github.com/mtytel/vital) | GPL-3.0-or-later | Its unison: the levels, detuning and stereo of its stacked waves |
| [sst-waveshapers](https://github.com/surge-synthesizer/sst-waveshapers) | GPL-3.0 | Wavefolders with antiderivative anti-aliasing |
| [sst-filters](https://github.com/surge-synthesizer/sst-filters), by the Surge Synth Team, 2019 to 2025 | GPL-3.0-or-later | Its ResonanceWarp, where clipping a state-variable filter's band-pass state rounds a loud resonant peak, and its resonant two-pole filter with a high-pass in its loop, solved with no delay in the loop. The Multimode followed the first until it came to add damping as its peak grows, and a filter since removed followed the second |
| [Odin 2](https://github.com/TheWaveWarden/odin2), by TheWaveWarden | GPL-3.0-or-later | The resonant two-pole filter that sst-filters adapted from it, after Will Pirkle's virtual-analog design |
| [Ladder models](https://github.com/ddiakopoulos/MoogLadders) | each model its own: ISC, LGPL-3.0, Unlicense, BSD | Ladder filter models, among them the improved D'Angelo and Välimäki model |
| [libsidplayfp](https://github.com/libsidplayfp/libsidplayfp) | GPL-2.0-or-later | The SID chip's waveforms, envelopes and filter |
| [Calf Studio Gear](https://github.com/calf-studio-gear/calf) | LGPL-2.1-or-later | Its organ's voices, for how it starts a key; it models no key click |
| [diy-eurorack](https://github.com/erica-synths/diy-eurorack) | CC-BY-SA-3.0 | Its third oscillator module's schematic, revision 3.0, for the facts of Growl's oscillators: the ramp and its latch, the triangle's rectifier and the pulses' comparator |
| [rust-vst3-host](https://github.com/HelgeSverre/rust-vst3-host), by Helge Sverre | MIT | Two ideas, no code: a plugin's slow commands sent over a pipe apart from its sound (`src/plugin_host/src/commands.rs`), and a plugin's moduleinfo.json read once its comments and trailing commas are taken out (`src/plugin_host/src/found.rs`) |
| D. H. Klatt, "Software for a cascade/parallel formant synthesizer", *JASA* 67(3), 1980 | a paper | Speech: each speech sound's formants, levels and resonators (`src/synthesis/src/synth/oscillators/speech/sounds.rs` and `src/synthesis/src/synth/oscillators/speech/computer.rs`) |
| H. Fujisaki and K. Hirose, "Analysis of voice fundamental frequency contours for declarative sentences of Japanese", 1984 | a paper | Speech: the Spoken pitch of a line (`src/synthesis/src/synth/oscillators/speech/intonation.rs`) |
| G. Fant, *Acoustic Theory of Speech Production*, 1960 | a book | Speech: the formants of the weak vowel (`src/synthesis/src/synth/oscillators/speech/sounds.rs`) |
| C. F. Sacia and C. J. Beck, "The power of fundamental speech sounds", *Bell System Technical Journal* 5(3), 1926 | a paper | Speech: how loud each sound is against the others (`src/synthesis/src/synth/oscillators/speech/constants/sounds.rs`) |
| J. Bensa, S. Bilbao, R. Kronland-Martinet and J. O. Smith, "The simulation of piano string vibration: from physical models to finite difference schemes and digital waveguides", *JASA* 114(2), 2003 | a paper | Guitar: the stiff, damped string's equation that each string's partials are worked out from (`src/synthesis/src/synth/oscillators/guitar/modal.rs`) |
| N. H. Fletcher and T. D. Rossing, *The Physics of Musical Instruments*, 1998 | a book | Guitar: a stiff string's partials (`src/synthesis/src/synth/oscillators/guitar/strings.rs`) |
| C. Valette, "The mechanics of vibrating strings", in *Mechanics of Musical Instruments*, 1995 | a chapter of a book | Guitar: how fast each partial dies away (`src/synthesis/src/synth/oscillators/guitar/strings.rs`) |
| A. Paté, J.-L. Le Carrou and B. Fabre, "Predicting the decay time of solid body electric guitar tones", *JASA* 135(5), 2014 | a paper | Guitar: the form and constants of Valette's law of how fast each partial dies away (`src/synthesis/src/synth/oscillators/guitar/strings.rs`) |
| J. Woodhouse, "On the synthesis of guitar plucks", *Acta Acustica united with Acustica* 90, 2004 | a paper | Guitar: the loss at a fret and in the body, which takes the same each second from every partial (`src/synthesis/src/synth/oscillators/guitar/strings.rs`) |
| J. Pakarinen, T. Puputti and V. Välimäki, "Virtual slide guitar", *Computer Music Journal* 32(3), 2008 | a paper | Guitar: the squeak of a finger that moves along a wound string (`src/synthesis/src/synth/oscillators/guitar/noises.rs`) |
| Recommendation ITU-R BS.1770-4, *Algorithms to measure audio programme loudness and true-peak audio level*, 2015 | a standard | How the ear weighs each frequency, by which the Guitar's strings are made equally loud (`src/synthesis/src/dsp/ear_weighting.rs`) |
| B. De Man, "Evaluation of Implementations of the EBU R128 Loudness Measurement", AES Convention 145, 2018 | a paper | That weighting at any sample rate (`src/synthesis/src/dsp/ear_weighting.rs`) |
| T. Jungmann, "Theoretical and practical studies on the behaviour of electric guitar pickups", Helsinki University of Technology, 1994 | a thesis | Guitar: the pickups' circuit and how a pickup hears a string (`src/synthesis/src/synth/oscillators/guitar/electric.rs`) |
| R. Paiva, J. Pakarinen and V. Välimäki, "Acoustics and modeling of pickups", *Journal of the Audio Engineering Society* 60(10), 2012 | a paper | Guitar: the pickups' circuit and how a pickup hears a string (`src/synthesis/src/synth/oscillators/guitar/electric.rs`) |
| M. van Walstijn, J. Bridges and S. Mehes, "A real-time synthesis oriented tanpura model", *Proceedings of the International Conference on Digital Audio Effects (DAFx-16)*, 2016 | a paper | Guitar's Bass mode: the fretless's fingertip and fingerboard and the frets under a slapped string, as patches acting on the string's partials (`src/synthesis/src/synth/oscillators/guitar/board.rs`) |
| C. Issanchou, V. Acary, F. Pérignon, C. Touzé and J.-L. Le Carrou, "Nonsmooth contact dynamics for the numerical simulation of collisions in musical string instruments", *JASA* 143(5), 2018 | a paper | Guitar's Bass mode: a bass string's measured mass, tension and loss (`src/synthesis/src/synth/oscillators/guitar/strings.rs`) |
| G. Fant, "The LF-model revisited", *STL-QPSR* 36(2-3), 1995 | a paper | Speech: the shape of the glottal pulse, worked out from the one number Rd (`src/synthesis/src/synth/oscillators/speech/glottal.rs`) |
| A. Jongman, R. Wayland and S. Wong, "Acoustic characteristics of English fricatives", *JASA* 108(3), 2000 | a paper | Speech: where each fricative's hiss peaks, and how loud it is under the vowel after it (`src/synthesis/src/synth/oscillators/speech/constants/sounds.rs`) |
| V. Välimäki, J. Pekonen and J. Nam, "Perceptually informed synthesis of bandlimited classical waveforms using integrated polynomial interpolation", *JASA*, 2012 | a paper | The B-spline polyBLEP that smooths a wave's jumps (`src/synthesis/src/dsp/blep.rs`) |
| Esqueda, Välimäki and Bilbao, "Rounding corners with BLAMP", DAFx 2016 | a paper | The polyBLAMP that smooths a wave's corners (`src/synthesis/src/dsp/blep.rs`) |
| Andrew Simper, "Linear Trap Integrated SVF", Cytomic, 2013 | a technical paper | The state-variable filter (`src/synthesis/src/dsp/svf.rs`) and the shelving equalizer (`src/synthesis/src/effects/shelf_eq/sound.rs`) |
| Vadim Zavalishin, *The Art of VA Filter Design*, 2018 | a book | The state-variable filter (`src/synthesis/src/dsp/svf.rs`) and the solving of Growl's filter (`src/synthesis/src/synth/filters/growl/sound.rs`) |
| Parker, Zavalishin and Le Bivic, "Reducing the aliasing of nonlinear waveshaping using continuous-time convolution", DAFx 2016 | a paper | The antiderivative anti-aliasing of the saturation curves (`src/synthesis/src/dsp/saturation.rs`), Drive (`src/synthesis/src/effects/drive/sound.rs`), and Drone's, Growl's and Glitch1's distortion |
| Bilbao, Esqueda, Parker and Välimäki, "Antiderivative antialiasing for memoryless nonlinearities", *IEEE Signal Processing Letters*, 2017 | a paper | The same anti-aliasing in Drive (`src/synthesis/src/effects/drive/sound.rs`) and in the Amplifier's tubes (`src/synthesis/src/dsp/averaged_table.rs`) |
| Norman Koren, "Improved vacuum tube models for SPICE simulations", *Glass Audio* 8(5), 1996 | an article | Amplifier: the current of a tube's plate (`src/synthesis/src/dsp/triode.rs`) |
| D. T. Yeh and J. O. Smith, on the discretization of a guitar amplifier's tone network, DAFx 2006 | a paper | Amplifier: the network of Bass, Middle and Treble and its response (`src/synthesis/src/dsp/tone_network.rs`) |
| D. T. Yeh, B. Bank and M. Karjalainen, "Nonlinear modeling of a guitar loudspeaker cabinet", DAFx 2008 | a paper | Amplifier: a cabinet as filters with the cone's limit before them, only in the lows (`src/synthesis/src/effects/amplifier/cabinets.rs`) |
| J. Macak, "Real-Time Digital Simulation of Guitar Amplifiers as Audio Effects", Brno University of Technology, 2012 | a thesis | Amplifier: the power stage's parts, and the solving of its feedback within a sample (`src/synthesis/src/effects/amplifier/power_stage.rs`) |
| M. Vicanek, "Matched Second Order Digital Filters", 2016 | a paper | Amplifier: the low-pass of a speaker's top, true up to half the sample rate (`src/synthesis/src/dsp/matched_low_pass.rs`) |

## Public Domain Music

The song wizard's music theory logic was partly measured from these collections of public
domain scores and traditional tunes. Only the measurements are in llamatron.
The collections are not included with it. Some demos, such as the mashups, play
classical and traditional pieces from them.

| Collection | Edited or kept by | Terms | What it holds | Folder |
| --- | --- | --- | --- | --- |
| [Scott Joplin's piano works](https://github.com/craigsapp/joplin) | Craig Stuart Sapp | public domain music, the encoding its editor's | Ragtime | `joplin` |
| [Chopin's mazurkas](https://github.com/craigsapp/chopin-mazurkas) | Craig Stuart Sapp | public domain music, the encoding its editor's | Piano | `chopin-mazurkas` |
| [Haydn's piano sonatas](https://github.com/craigsapp/haydn-piano-sonatas) | Craig Stuart Sapp | public domain music, the encoding its editor's | Piano | `haydn-piano-sonatas` |
| [Mozart's piano sonatas](https://github.com/craigsapp/mozart-piano-sonatas) | Craig Stuart Sapp | public domain music, the encoding its editor's | Piano | `mozart-piano-sonatas` |
| [Beethoven's piano sonatas](https://github.com/craigsapp/beethoven-piano-sonatas) | Craig Stuart Sapp | public domain music, the encoding its editor's | Piano | `beethoven-piano-sonatas` |
| [Beethoven's string quartets](https://github.com/craigsapp/beethoven-string-quartets) | Craig Stuart Sapp | public domain music, the encoding its editor's | Strings | `beethoven-string-quartets` |
| [Bach's Art of Fugue](https://github.com/craigsapp/art-of-the-fugue) | Craig Stuart Sapp | public domain music, the encoding its editor's | Counterpoint | `bach-art-of-fugue` |
| [Vivaldi's Opus 6](https://github.com/craigsapp/vivaldi-op6) | Craig Stuart Sapp | public domain music, the encoding its editor's | Concertos | `vivaldi-op6` |
| [Public Domain Song Anthology](https://doi.org/10.18130/V3/C4RD06) | David Berger and Chuck Israels, University of Virginia | CC0 | Lead sheets of songs out of copyright | `song-anthology` |
| [The Session's tunes](https://github.com/adactio/TheSession-data) | The Session | published openly for reuse; the tunes are traditional | Traditional dance tunes | `thesession` |

## Trademarks

Ableton and Ableton Live are trademarks of Ableton AG. Monomachine is a
trademark of Elektron Music Machines MAV AB. Cirklon is a trademark of
Sequentix. GarageBand is a trademark of Apple Inc. VST is a registered
trademark of Steinberg Media Technologies GmbH.

[The VST3 interfaces' notice](#the-vst3-interfaces) is at the end of this page.

## Notices

These are the notices and the full licenses of what is built into llamatron.

### The CMU Pronouncing Dictionary

Speech's dictionary is built into the program under this notice:

```
Copyright (C) 1993-2015 Carnegie Mellon University. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
   The contents of this file are deemed to be source code.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in
   the documentation and/or other materials provided with the
   distribution.

This work was supported in part by funding from the Defense Advanced
Research Projects Agency, the Office of Naval Research and the National
Science Foundation of the United States of America, and by member
companies of the Carnegie Mellon Sphinx Speech Consortium. We acknowledge
the contributions of many volunteers to the expansion and improvement of
this dictionary.

THIS SOFTWARE IS PROVIDED BY CARNEGIE MELLON UNIVERSITY ``AS IS'' AND
ANY EXPRESSED OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO,
THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL CARNEGIE MELLON UNIVERSITY
NOR ITS EMPLOYEES BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### The VST3 interfaces

The VST3 interfaces llamatron's plugin hosting calls, through the vst3
library's definitions generated from Steinberg's headers, are under this
notice:

```
MIT License

Copyright (c) 2026, Steinberg Media Technologies GmbH

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### Libraries, fonts and icons

These are the libraries, fonts and icons that the Mac app is built from, with
their copyright lines and licenses. The source of each is at its address, and
that of every Rust library, at the version named, also at
[crates.io](https://crates.io). Where a library offers a choice of licenses,
llamatron uses it under the one it is listed under.

<!-- What follows is written by make -f Makefile.dev build-notices, never edited by hand. -->

#### Apache-2.0

```
cpal 0.18.2, Apache-2.0, https://github.com/RustAudio/cpal
dpi 0.1.2, Apache-2.0 AND MIT, https://github.com/rust-windowing/winit
dunce 1.0.5, CC0-1.0 OR MIT-0 OR Apache-2.0, https://gitlab.com/kornelski/dunce
    Kornel <kornel@geekhood.net>
ryu 1.0.23, Apache-2.0 OR BSL-1.0, https://github.com/dtolnay/ryu
tao 0.38.0, Apache-2.0, https://github.com/tauri-apps/tao
```

```
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS
```

#### ISC

```
libloading 0.8.9, ISC, https://github.com/nagisa/rust_libloading/
    Copyright © 2015, Simonas Kazlauskas
```

```
Permission to use, copy, modify, and/or distribute this software for any purpose with or without
fee is hereby granted, provided that the above copyright notice and this permission notice appear
in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS
SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT,
NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
THIS SOFTWARE.
```

#### MIT

```
adler2 2.0.1, 0BSD OR MIT OR Apache-2.0, https://github.com/oyvindln/adler2
aho-corasick 1.1.5, Unlicense OR MIT, https://github.com/BurntSushi/aho-corasick
    Copyright (c) 2015 Andrew Gallant
anyhow 1.0.105, MIT OR Apache-2.0, https://github.com/dtolnay/anyhow
arraydeque 0.5.1, MIT/Apache-2.0, https://github.com/andylokandy/arraydeque
    Copyright (c) 2018 Andy Lok <andylokandy@hotmail.com>
base64 0.21.7, MIT OR Apache-2.0, https://github.com/marshallpierce/rust-base64
    Copyright (c) 2015 Alice Maz
base64 0.22.1, MIT OR Apache-2.0, https://github.com/marshallpierce/rust-base64
    Copyright (c) 2015 Alice Maz
base64 0.23.1, MIT OR Apache-2.0, https://github.com/marshallpierce/rust-base64
    Copyright (c) 2025 Alice Maz, Marshall Pierce
bit-set 0.11.1, Apache-2.0 OR MIT, https://github.com/contain-rs/bit-vec
    Copyright (c) 2023 The Rust Project Developers
bit-vec 0.10.2, Apache-2.0 OR MIT, https://github.com/contain-rs/bit-vec
    Copyright (c) 2023 The Rust Project Developers
bitflags 2.13.2, MIT OR Apache-2.0, https://github.com/bitflags/bitflags
    Copyright (c) 2014 The Rust Project Developers
block-buffer 0.10.4, MIT OR Apache-2.0, https://github.com/RustCrypto/utils
    Copyright (c) 2018-2019 The RustCrypto Project Developers
block-buffer 0.12.2, MIT OR Apache-2.0, https://github.com/RustCrypto/utils
    Copyright (c) 2018-2025 The RustCrypto Project Developers
block2 0.6.2, MIT, https://github.com/madsmtm/objc2
    Mads Marquart <mads@marquart.dk>
byteorder 1.5.1, Unlicense OR MIT, https://github.com/BurntSushi/byteorder
    Copyright (c) 2015 Andrew Gallant
bytes 1.12.2, MIT, https://github.com/tokio-rs/bytes
    Copyright (c) 2018 Carl Lerche
camino 1.2.6, MIT OR Apache-2.0, https://github.com/camino-rs/camino
cargo-platform 0.3.3, MIT OR Apache-2.0, https://github.com/rust-lang/cargo
cargo_metadata 0.23.1, MIT, https://github.com/oli-obk/cargo_metadata
cfb 0.14.0, MIT, https://github.com/mdsteele/rust-cfb
    Copyright (c) 2017 Matthew D. Steele
cfg-if 1.0.5, MIT OR Apache-2.0, https://github.com/rust-lang/cfg-if
    Copyright (c) 2014 Alex Crichton
com-scrape-types 0.1.1, MIT OR Apache-2.0, https://github.com/coupler-rs/vst3-rs
    Micah Johnston <micahrjohnston@gmail.com>
const-oid 0.10.3, Apache-2.0 OR MIT, https://github.com/RustCrypto/formats
    Copyright (c) 2020-2026 The RustCrypto Project Developers
cookie 0.18.4, MIT OR Apache-2.0, https://github.com/SergioBenitez/cookie-rs
    Copyright (c) 2017 Sergio Benitez
    Copyright (c) 2014 Alex Crichton
core-foundation 0.10.1, MIT OR Apache-2.0, https://github.com/servo/core-foundation-rs
    Copyright (c) 2012-2013 Mozilla Foundation
core-foundation-sys 0.8.7, MIT OR Apache-2.0, https://github.com/servo/core-foundation-rs
    Copyright (c) 2012-2013 Mozilla Foundation
core-graphics 0.25.0, MIT OR Apache-2.0, https://github.com/servo/core-foundation-rs
    Copyright (c) 2012-2013 Mozilla Foundation
core-graphics-types 0.2.0, MIT OR Apache-2.0, https://github.com/servo/core-foundation-rs
    Copyright (c) 2012-2013 Mozilla Foundation
coreaudio-rs 0.14.2, MIT/Apache-2.0, https://github.com/RustAudio/coreaudio-rs.git
    Copyright (c) 2015
coremidi 0.9.2, MIT, https://github.com/chris-zen/coremidi
    Copyright (c) 2016 Christian Perez-Llamas
coremidi-sys 3.2.1, MIT, https://github.com/jonas-k/coremidi-sys
    Copyright (c) 2015 Jonas Klesy
cpufeatures 0.2.17, MIT OR Apache-2.0, https://github.com/RustCrypto/utils
    Copyright (c) 2020-2025 The RustCrypto Project Developers
cpufeatures 0.3.2, MIT OR Apache-2.0, https://github.com/RustCrypto/utils
    Copyright (c) 2020-2026 The RustCrypto Project Developers
crc32fast 1.5.6, MIT OR Apache-2.0, https://github.com/srijs/rust-crc32fast
    Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors
crossbeam-channel 0.5.17, MIT OR Apache-2.0, https://github.com/crossbeam-rs/crossbeam
    Copyright (c) 2019 The Crossbeam Project Developers
crossbeam-utils 0.8.23, MIT OR Apache-2.0, https://github.com/crossbeam-rs/crossbeam
    Copyright (c) 2019 The Crossbeam Project Developers
crypto-common 0.1.7, MIT OR Apache-2.0, https://github.com/RustCrypto/traits
    Copyright (c) 2021 RustCrypto Developers
crypto-common 0.2.2, MIT OR Apache-2.0, https://github.com/RustCrypto/traits
    Copyright (c) 2021-2026 RustCrypto Developers
ctor 1.0.14, Apache-2.0 OR MIT, https://github.com/mmastrac/linktime
darling 0.21.3, MIT, https://github.com/TedDriggs/darling
    Copyright (c) 2017 Ted Driggs
darling_core 0.21.3, MIT, https://github.com/TedDriggs/darling
    Copyright (c) 2017 Ted Driggs
darling_macro 0.21.3, MIT, https://github.com/TedDriggs/darling
    Copyright (c) 2017 Ted Driggs
dasp_sample 0.11.0, MIT OR Apache-2.0, https://github.com/rustaudio/sample.git
    mitchmindtree <mitchell.nordine@gmail.com>
deranged 0.5.9, MIT OR Apache-2.0, https://github.com/jhpratt/deranged
    Copyright (c) 2024 Jacob Pratt et al.
derive_more 2.1.1, MIT, https://github.com/JelteF/derive_more
    Copyright (c) 2016 Jelte Fennema
derive_more-impl 2.1.1, MIT, https://github.com/JelteF/derive_more
    Copyright (c) 2016 Jelte Fennema
digest 0.10.7, MIT OR Apache-2.0, https://github.com/RustCrypto/traits
    Copyright (c) 2017 Artyom Pavlov
digest 0.11.3, MIT OR Apache-2.0, https://github.com/RustCrypto/traits
    Copyright (c) 2017-2025 RustCrypto Developers
    Copyright (c) 2017 Artyom Pavlov
dirs 7.0.0, MIT OR Apache-2.0, https://codeberg.org/dirs/dirs-rs
    Copyright (c) 2018-2019 dirs-rs contributors
dirs-sys 0.5.0, MIT OR Apache-2.0, https://github.com/dirs-dev/dirs-sys-rs
    Copyright (c) 2018-2019 dirs-rs contributors
dispatch2 0.3.1, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    Mads Marquart <mads@marquart.dk>
    Mary <mary@mary.zone>
displaydoc 0.2.7, MIT OR Apache-2.0, https://github.com/yaahc/displaydoc
dtoa 1.0.11, MIT OR Apache-2.0, https://github.com/dtolnay/dtoa
dyn-clone 1.0.20, MIT OR Apache-2.0, https://github.com/dtolnay/dyn-clone
embed_plist 1.2.2, MIT OR Apache-2.0, https://github.com/nvzqz/embed-plist-rs
    Copyright (c) 2020 Nikolai Vazquez
equivalent 1.0.3, Apache-2.0 OR MIT, https://github.com/indexmap-rs/equivalent
    Copyright (c) 2016--2023
erased-serde 0.4.11, MIT OR Apache-2.0, https://github.com/dtolnay/erased-serde
fastrand 2.5.0, Apache-2.0 OR MIT, https://github.com/smol-rs/fastrand
fdeflate 0.3.7, MIT OR Apache-2.0, https://github.com/image-rs/fdeflate
flate2 1.1.11, MIT OR Apache-2.0, https://github.com/rust-lang/flate2-rs
    Copyright (c) 2014-2026 Alex Crichton
fnv 1.0.7, Apache-2.0 / MIT, https://github.com/servo/rust-fnv
    Copyright (c) 2017 Contributors
foreign-types 0.5.0, MIT/Apache-2.0, https://github.com/sfackler/foreign-types
    Copyright (c) 2017 The foreign-types Developers
foreign-types-macros 0.2.4, MIT/Apache-2.0, https://github.com/sfackler/foreign-types
    Copyright (c) 2017 The foreign-types Developers
foreign-types-shared 0.3.1, MIT/Apache-2.0, https://github.com/sfackler/foreign-types
    Copyright (c) 2017 The foreign-types Developers
form_urlencoded 1.2.3, MIT OR Apache-2.0, https://github.com/servo/rust-url
    Copyright (c) 2013-2016 The rust-url developers
generic-array 0.14.7, MIT, https://github.com/fizyk20/generic-array.git
    Copyright (c) 2015 Bartłomiej Kamiński
getrandom 0.3.4, MIT OR Apache-2.0, https://github.com/rust-random/getrandom
    Copyright (c) 2018-2025 The rust-random Project Developers
    Copyright (c) 2014 The Rust Project Developers
getrandom 0.4.4, MIT OR Apache-2.0, https://github.com/rust-random/getrandom
    Copyright (c) 2018-2026 The rust-random Project Developers
    Copyright (c) 2014 The Rust Project Developers
glob 0.3.4, MIT OR Apache-2.0, https://github.com/rust-lang/glob
    Copyright (c) 2014 The Rust Project Developers
hashbrown 0.12.3, MIT OR Apache-2.0, https://github.com/rust-lang/hashbrown
    Copyright (c) 2016 Amanieu d'Antras
hashbrown 0.15.5, MIT OR Apache-2.0, https://github.com/rust-lang/hashbrown
    Copyright (c) 2016 Amanieu d'Antras
hashbrown 0.17.2, MIT OR Apache-2.0, https://github.com/rust-lang/hashbrown
    Copyright (c) 2016 Amanieu d'Antras
hashlink 0.10.0, MIT OR Apache-2.0, https://github.com/kyren/hashlink
    This work is derived in part from the `linked-hash-map` crate, Copyright (c)
    2015 The Rust Project Developers
heck 0.5.0, MIT OR Apache-2.0, https://github.com/withoutboats/heck
    Copyright (c) 2015 The Rust Project Developers
hex 0.4.3, MIT OR Apache-2.0, https://github.com/KokaKiwi/rust-hex
    Copyright (c) 2013-2014 The Rust Project Developers.
    Copyright (c) 2015-2020 The rust-hex Developers
html5ever 0.40.1, MIT OR Apache-2.0, https://github.com/servo/html5ever
    Copyright (c) 2014 The html5ever Project Developers
http 1.6.0, MIT OR Apache-2.0, https://github.com/hyperium/http
    Copyright (c) 2017 http-rs authors
hybrid-array 0.4.16, MIT OR Apache-2.0, https://github.com/RustCrypto/hybrid-array
    Copyright (c) 2022-2026 The RustCrypto Project Developers
iana-time-zone 0.1.65, MIT OR Apache-2.0, https://github.com/strawlab/iana-time-zone
    Copyright (c) 2020 Andrew D. Straw
ico 0.6.0, MIT, https://github.com/mdsteele/rust-ico
    Copyright (c) 2018 Matthew D. Steele
ident_case 1.0.1, MIT/Apache-2.0, https://github.com/TedDriggs/ident_case
idna 1.1.0, MIT OR Apache-2.0, https://github.com/servo/rust-url/
    Copyright (c) 2013-2025 The rust-url developers
idna_adapter 1.2.2, Apache-2.0 OR MIT, https://github.com/hsivonen/idna_adapter
    Copyright (c) The rust-url developers
indexmap 1.9.3, Apache-2.0 OR MIT, https://github.com/bluss/indexmap
    Copyright (c) 2016--2017
indexmap 2.14.2, Apache-2.0 OR MIT, https://github.com/indexmap-rs/indexmap
    Copyright (c) 2016--2017
infer 0.22.0, MIT, https://github.com/bojand/infer
    Copyright (c) 2019 Bojan
itoa 1.0.19, MIT OR Apache-2.0, https://github.com/dtolnay/itoa
json-patch 5.0.0, MIT/Apache-2.0, https://github.com/idubrov/json-patch
    Copyright (c) 2017 Ivan Dubrov
jsonptr 0.8.2, MIT OR Apache-2.0, https://github.com/chanced/jsonptr
    Copyright (c) 2022 Chance Dinkins
keyboard-types 0.8.3, MIT OR Apache-2.0, https://github.com/rust-windowing/keyboard-types
    Copyright (c) 2017 Pyfisch
libc 0.2.191, MIT OR Apache-2.0, https://github.com/rust-lang/libc
    Copyright (c) The Rust Project Developers
lock_api 0.4.14, MIT OR Apache-2.0, https://github.com/Amanieu/parking_lot
    Copyright (c) 2016 The Rust Project Developers
log 0.4.35, MIT OR Apache-2.0, https://github.com/rust-lang/log
    Copyright (c) 2014 The Rust Project Developers
mach2 0.6.0, BSD-2-Clause OR MIT OR Apache-2.0, https://github.com/JohnTitor/mach2
    Copyright (c) 2019 Nick Fitzgerald, 2021 Yuki Okushi
markup5ever 0.40.0, MIT OR Apache-2.0, https://github.com/servo/html5ever
    Copyright (c) 2014 The html5ever Project Developers
memchr 2.8.3, Unlicense OR MIT, https://github.com/BurntSushi/memchr
    Copyright (c) 2015 Andrew Gallant
midir 0.11.2, MIT, https://github.com/Boddlnagg/midir
    Copyright (c) 2015 Patrick Reisert and the RtMidi contributors
mime 0.3.18, MIT OR Apache-2.0, https://github.com/hyperium/mime
    Copyright (c) 2014 Sean McArthur
miniz_oxide 0.8.9, MIT OR Zlib OR Apache-2.0, https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide
    Copyright 2013-2014 RAD Game Tools and Valve Software
    Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
    Copyright (c) 2017 Frommi
    Copyright (c) 2017-2024 oyvindln
miniz_oxide 0.9.1, MIT OR Zlib OR Apache-2.0, https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide
    Copyright 2013-2014 RAD Game Tools and Valve Software
    Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
    Copyright (c) 2017 Frommi
    Copyright (c) 2017-2024 oyvindln
mio 1.2.5, MIT, https://github.com/tokio-rs/mio
    Copyright (c) 2014 Carl Lerche and other MIO contributors
muda 0.22.2, Apache-2.0 OR MIT, https://github.com/tauri-apps/muda
    Copyright (c) 2022-2022 Tauri Programme within The Commons Conservancy
new_debug_unreachable 1.0.6, MIT, https://github.com/mbrubeck/rust-debug-unreachable
    Copyright (c) 2015 Jonathan Reem
num-complex 0.4.6, MIT OR Apache-2.0, https://github.com/rust-num/num-complex
    Copyright (c) 2014 The Rust Project Developers
num-conv 0.2.2, MIT OR Apache-2.0, https://github.com/jhpratt/num-conv
    Copyright (c) Jacob Pratt
num-integer 0.1.47, MIT OR Apache-2.0, https://github.com/rust-num/num-integer
    Copyright (c) 2014 The Rust Project Developers
num-traits 0.2.19, MIT OR Apache-2.0, https://github.com/rust-num/num-traits
    Copyright (c) 2014 The Rust Project Developers
objc2 0.6.5, MIT, https://github.com/madsmtm/objc2
    Mads Marquart <mads@marquart.dk>
objc2-app-kit 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-audio-toolbox 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-core-audio 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-core-audio-types 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-core-foundation 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-core-graphics 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-encode 4.1.0, MIT, https://github.com/madsmtm/objc2
    Mads Marquart <mads@marquart.dk>
objc2-exception-helper 0.1.1, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    Mads Marquart <mads@marquart.dk>
objc2-foundation 0.3.2, MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-io-surface 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-quartz-core 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-uniform-type-identifiers 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
objc2-web-kit 0.3.2, Zlib OR Apache-2.0 OR MIT, https://github.com/madsmtm/objc2
    (its package names nobody; see its address)
parking_lot 0.12.5, MIT OR Apache-2.0, https://github.com/Amanieu/parking_lot
    Copyright (c) 2016 The Rust Project Developers
parking_lot_core 0.9.12, MIT OR Apache-2.0, https://github.com/Amanieu/parking_lot
    Copyright (c) 2016 The Rust Project Developers
percent-encoding 2.3.2, MIT OR Apache-2.0, https://github.com/servo/rust-url/
    Copyright (c) 2013-2025 The rust-url developers
phf 0.14.0, MIT, https://github.com/rust-phf/rust-phf
    Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_generator 0.14.0, MIT, https://github.com/rust-phf/rust-phf
    Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_macros 0.14.0, MIT, https://github.com/rust-phf/rust-phf
    Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
phf_shared 0.14.0, MIT, https://github.com/rust-phf/rust-phf
    Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
pin-project-lite 0.2.18, Apache-2.0 OR MIT, https://github.com/taiki-e/pin-project-lite
plist 1.10.5, MIT, https://github.com/ebarnard/rust-plist/
    Copyright (c) 2015 Edward Barnard
png 0.18.1, MIT OR Apache-2.0, https://github.com/image-rs/image-png
    Copyright (c) 2015 nwin
powerfmt 0.2.1, MIT OR Apache-2.0, https://github.com/jhpratt/powerfmt
    Copyright (c) 2023 Jacob Pratt et al.
precomputed-hash 0.1.1, MIT, https://github.com/emilio/precomputed-hash
    Copyright (c) 2017 Emilio Cobos Álvarez
primal-check 0.3.4, MIT OR Apache-2.0, https://github.com/huonw/primal
    Copyright (c) 2014 Huon Wilson
proc-macro2 1.0.107, MIT OR Apache-2.0, https://github.com/dtolnay/proc-macro2
quick-xml 0.42.0, MIT, https://github.com/tafia/quick-xml
    Copyright (c) 2016 Johann Tuffe
quote 1.0.47, MIT OR Apache-2.0, https://github.com/dtolnay/quote
raw-window-handle 0.6.2, MIT OR Apache-2.0 OR Zlib, https://github.com/rust-windowing/raw-window-handle
    Copyright (c) 2019 Osspial
ref-cast 1.0.27, MIT OR Apache-2.0, https://github.com/dtolnay/ref-cast
ref-cast-impl 1.0.27, MIT OR Apache-2.0, https://github.com/dtolnay/ref-cast
regex 1.13.2, MIT OR Apache-2.0, https://github.com/rust-lang/regex
    Copyright (c) 2014 The Rust Project Developers
regex-automata 0.4.19, MIT OR Apache-2.0, https://github.com/rust-lang/regex
    Copyright (c) 2014 The Rust Project Developers
regex-syntax 0.8.12, MIT OR Apache-2.0, https://github.com/rust-lang/regex
    Copyright (c) 2014 The Rust Project Developers
rfd 0.18.0, MIT, https://github.com/PolyMeilex/rfd
    Copyright (c) 2022 Bartłomiej Maryńczak
rtrb 0.3.6, MIT OR Apache-2.0, https://github.com/mgeier/rtrb
rustc-hash 2.1.4, Apache-2.0 OR MIT, https://github.com/rust-lang/rustc-hash
rustfft 6.4.1, MIT OR Apache-2.0, https://github.com/ejmahler/RustFFT
    Copyright (c) 2015 The RustFFT Developers
same-file 1.0.6, Unlicense/MIT, https://github.com/BurntSushi/same-file
    Copyright (c) 2017 Andrew Gallant
schemars 0.8.22, MIT, https://github.com/GREsau/schemars
    Copyright (c) 2019 Graham Esau
schemars 0.9.0, MIT, https://github.com/GREsau/schemars
    Copyright (c) 2019 Graham Esau
schemars 1.2.3, MIT, https://github.com/GREsau/schemars
    Copyright (c) 2019 Graham Esau
schemars_derive 0.8.22, MIT, https://github.com/GREsau/schemars
    Copyright (c) 2019 Graham Esau
scopeguard 1.2.0, MIT OR Apache-2.0, https://github.com/bluss/scopeguard
    Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers
semver 1.0.28, MIT OR Apache-2.0, https://github.com/dtolnay/semver
serde 1.0.230, MIT OR Apache-2.0, https://github.com/serde-rs/serde
serde-untagged 0.1.9, MIT OR Apache-2.0, https://github.com/dtolnay/serde-untagged
serde_core 1.0.230, MIT OR Apache-2.0, https://github.com/serde-rs/serde
serde_derive 1.0.230, MIT OR Apache-2.0, https://github.com/serde-rs/serde
serde_derive_internals 0.29.1, MIT OR Apache-2.0, https://github.com/serde-rs/serde
serde_json 1.0.144, MIT OR Apache-2.0, https://github.com/serde-rs/json
serde_repr 0.1.21, MIT OR Apache-2.0, https://github.com/dtolnay/serde-repr
serde_spanned 1.1.3, MIT OR Apache-2.0, https://github.com/toml-rs/toml
    Copyright (c) Individual contributors
serde_with 3.14.1, MIT OR Apache-2.0, https://github.com/jonasbb/serde_with/
    Copyright (c) 2015
serde_with_macros 3.14.1, MIT OR Apache-2.0, https://github.com/jonasbb/serde_with/
    Copyright (c) 2015
serialize-to-javascript 0.1.2, MIT OR Apache-2.0, https://github.com/chippers/serialize-to-javascript
    Copyright (c) 2021 Chip Reed
serialize-to-javascript-impl 0.1.2, MIT OR Apache-2.0, https://github.com/chippers/serialize-to-javascript
    Copyright (c) 2021 Chip Reed
servo_arc 0.5.0, MIT OR Apache-2.0, https://github.com/servo/stylo
sha2 0.10.9, MIT OR Apache-2.0, https://github.com/RustCrypto/hashes
    Copyright (c) 2006-2009 Graydon Hoare
    Copyright (c) 2009-2013 Mozilla Foundation
    Copyright (c) 2016 Artyom Pavlov
sha2 0.11.3, MIT OR Apache-2.0, https://github.com/RustCrypto/hashes
    Copyright (c) 2016-2026 The RustCrypto Project Developers
    Copyright (c) 2016 Artyom Pavlov
    Copyright (c) 2009-2013 Mozilla Foundation
    Copyright (c) 2006-2009 Graydon Hoare
simd-adler32 0.3.10, MIT, https://github.com/mcountryman/simd-adler32
    Copyright (c) [2021] [Marvin Countryman]
siphasher 1.0.5, MIT OR Apache-2.0, https://github.com/jedisct1/rust-siphash
smallvec 1.16.6, MIT OR Apache-2.0, https://github.com/smallvec/smallvec
    Copyright (c) 2018 The Servo Project Developers
socket2 0.6.5, MIT OR Apache-2.0, https://github.com/rust-lang/socket2
    Copyright (c) 2014 Alex Crichton
stable_deref_trait 1.2.1, MIT OR Apache-2.0, https://github.com/storyyeller/stable_deref_trait
    Copyright (c) 2017 Robert Grosse
strength_reduce 0.2.4, MIT OR Apache-2.0, http://github.com/ejmahler/strength_reduce
    Copyright (c) 2015 The RustFFT Developers
string_cache 0.11.0, MIT OR Apache-2.0, https://github.com/servo/string-cache
    Copyright (c) 2012-2013 Mozilla Foundation
strsim 0.11.1, MIT, https://github.com/rapidfuzz/strsim-rs
    Copyright (c) 2015 Danny Guo
    Copyright (c) 2016 Titus Wormer <tituswormer@gmail.com>
    Copyright (c) 2018 Akash Kurdekar
swift-rs 1.0.9, MIT OR Apache-2.0, https://github.com/Brendonovich/swift-rs
    Copyright (c) 2023 The swift-rs Developers
syn 2.0.119, MIT OR Apache-2.0, https://github.com/dtolnay/syn
syn 3.0.10, MIT OR Apache-2.0, https://github.com/dtolnay/syn
synstructure 0.14.0, MIT, https://github.com/mystor/synstructure
    Copyright 2016 Nika Layzell
tauri 2.13.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/tauri
    Copyright (c) 2017 - Present Tauri Apps Contributors
tauri-codegen 2.8.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/tauri
    Copyright (c) 2017 - Present Tauri Apps Contributors
tauri-macros 2.8.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/tauri
    Copyright (c) 2017 - Present Tauri Apps Contributors
tauri-plugin-dialog 2.9.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/plugins-workspace
    Copyright (c) 2017 - Present Tauri Apps Contributors
tauri-plugin-fs 2.8.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/plugins-workspace
    Copyright (c) 2017 - Present Tauri Apps Contributors
tauri-runtime 2.13.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/tauri
    Copyright (c) 2017 - Present Tauri Apps Contributors
tauri-runtime-wry 2.13.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/tauri
    Copyright (c) 2017 - Present Tauri Apps Contributors
tauri-utils 2.11.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/tauri
    Copyright (c) 2017 - Present Tauri Apps Contributors
tendril 0.5.1, MIT OR Apache-2.0, https://github.com/servo/html5ever
    Copyright (c) 2015 Keegan McAllister
termcolor 1.4.1, Unlicense OR MIT, https://github.com/BurntSushi/termcolor
    Copyright (c) 2015 Andrew Gallant
thiserror 1.0.69, MIT OR Apache-2.0, https://github.com/dtolnay/thiserror
thiserror 2.0.21, MIT OR Apache-2.0, https://github.com/dtolnay/thiserror
thiserror-impl 1.0.69, MIT OR Apache-2.0, https://github.com/dtolnay/thiserror
thiserror-impl 2.0.21, MIT OR Apache-2.0, https://github.com/dtolnay/thiserror
time 0.3.55, MIT OR Apache-2.0, https://github.com/time-rs/time
    Copyright (c) Jacob Pratt et al.
time-core 0.1.9, MIT OR Apache-2.0, https://github.com/time-rs/time
    Copyright (c) Jacob Pratt et al.
time-macros 0.2.32, MIT OR Apache-2.0, https://github.com/time-rs/time
    Copyright (c) Jacob Pratt et al.
tokio 1.54.1, MIT, https://github.com/tokio-rs/tokio
    Copyright (c) Tokio Contributors
toml 1.2.3+spec-1.1.0, MIT OR Apache-2.0, https://github.com/toml-rs/toml
    Copyright (c) Individual contributors
toml_datetime 1.1.3+spec-1.1.0, MIT OR Apache-2.0, https://github.com/toml-rs/toml
    Copyright (c) Individual contributors
toml_parser 1.1.7+spec-1.1.0, MIT OR Apache-2.0, https://github.com/toml-rs/toml
    Copyright (c) Individual contributors
toml_writer 1.2.0+spec-1.1.0, MIT OR Apache-2.0, https://github.com/toml-rs/toml
    Copyright (c) Individual contributors
transpose 0.2.3, MIT OR Apache-2.0, https://github.com/ejmahler/transpose
    Copyright (c) 2022 The transpose Developers
tray-icon 0.27.0, MIT OR Apache-2.0, https://github.com/tauri-apps/tray-icon
    Copyright (c) 2022-2022 Tauri Programme within The Commons Conservancy
ts-rs 12.0.1, MIT, https://github.com/Aleph-Alpha/ts-rs
    Moritz Bischof <moritz.bischof1@gmail.com>
ts-rs-macros 12.0.1, MIT, https://github.com/Aleph-Alpha/ts-rs
    Moritz Bischof <moritz.bischof1@gmail.com>
typeid 1.0.3, MIT OR Apache-2.0, https://github.com/dtolnay/typeid
typenum 1.20.1, MIT OR Apache-2.0, https://github.com/paholg/typenum
    Copyright (c) 2014 Paho Lurie-Gregg
unicode-ident 1.0.27, (MIT OR Apache-2.0) AND Unicode-3.0, https://github.com/dtolnay/unicode-ident
unicode-width 0.2.3, MIT OR Apache-2.0, https://github.com/unicode-rs/unicode-width
    Copyright (c) 2015 The Rust Project Developers
url 2.5.9, MIT OR Apache-2.0, https://github.com/servo/rust-url
    Copyright (c) 2013-2025 The rust-url developers
urlpattern 0.6.0, MIT, https://github.com/denoland/rust-urlpattern
    Copyright (c) 2021 the Deno authors
utf8_iter 1.1.0, Apache-2.0 OR MIT, https://github.com/hsivonen/utf8_iter
    Copyright Mozilla Foundation
utf_types 1.0.0, Apache-2.0 OR MIT, https://github.com/hsivonen/utf_types
    Copyright Mozilla Foundation
uuid 1.29.3, Apache-2.0 OR MIT, https://github.com/uuid-rs/uuid
    Copyright (c) 2014 The Rust Project Developers
    Copyright (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC, Hunar Roop Kahlon
vst3 0.3.0, MIT OR Apache-2.0, https://github.com/coupler-rs/vst3-rs
walkdir 2.5.1, Unlicense/MIT, https://github.com/BurntSushi/walkdir
    Copyright (c) 2015 Andrew Gallant
web-time 1.1.0, MIT OR Apache-2.0, https://github.com/daxpedda/web-time
    Copyright (c) 2023 dAxpeDDa
web_atoms 0.3.0, MIT OR Apache-2.0, https://github.com/servo/html5ever
    Copyright (c) 2014 The html5ever Project Developers
window-vibrancy 0.8.1, Apache-2.0 OR MIT, https://github.com/tauri-apps/tauri-plugin-vibrancy
    Copyright (c) 2020-2022 Tauri Programme within The Commons Conservancy
winnow 1.0.5, MIT, https://github.com/winnow-rs/winnow
wry 0.58.2, Apache-2.0 OR MIT, https://github.com/tauri-apps/wry
    Copyright (c) 2020-2023 Ngo Iok Ui & Tauri Programme within The Commons Conservancy
yaml-rust2 0.10.4, MIT OR Apache-2.0, https://github.com/Ethiraric/yaml-rust2
    Yuheng Chen <yuhengchen@sensetime.com>
    Ethiraric <ethiraric@gmail.com>
    David Aguilar <davvid@gmail.com>
Rust's standard library, MIT, https://github.com/rust-lang/rust
    Copyright (c) The Rust Project Developers (see https://thanks.rust-lang.org)
    Copyright (c) 2014 Alex Crichton (its backtraces)
    Copyright (c) 2019 The Crossbeam Project Developers (its channels)
    Copyright (c) 1991-2024 Unicode, Inc. (its tables of characters, under the Unicode license below)
@tauri-apps/api 2.13.0, Apache-2.0 OR MIT, https://github.com/tauri-apps/tauri#readme
    Copyright (c) 2017 - Present Tauri Apps Contributors
preact 11.3.0, MIT, https://preactjs.com
    Copyright (c) 2015-present Jason Miller
```

```
Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

#### MIT, as worded by dom_query

```
dom_query 0.30.0, MIT, https://github.com/niklak/dom_query
    Copyright (c) 2023 Mykola Humanov
```

```
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

This project contains portions of code and architectural concepts originally
derived from the "nipper" project (https://github.com/importcjj/nipper),
developed by Chen Jiaju, licensed under the MIT License and the Apache License 2.0 (dual licensed).
```

#### MIT, as worded by dpi

```
dpi 0.1.2, Apache-2.0 AND MIT, https://github.com/rust-windowing/winit
    rust-lang/libm as a whole is available for use under the MIT license:
```

```
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
------------------------------------------------------------------------------

This Rust library contains the following copyrights:

    Copyright (c) 2018 Jorge Aparicio

Portions of this software are derived from third-party works licensed under
terms compatible with the above MIT license:

* musl libc https://www.musl-libc.org/. This library contains the following
  copyright:

      Copyright © 2005-2020 Rich Felker, et al.

* The CORE-MATH project https://core-math.gitlabpages.inria.fr/. CORE-MATH
  routines are available under the MIT license on a per-file basis.

The musl libc COPYRIGHT file also includes the following notice relevant to
math portions of the library:

------------------------------------------------------------------------------
Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.
------------------------------------------------------------------------------
```

#### MPL-2.0

```
cssparser 0.38.0, MPL-2.0, https://github.com/servo/rust-cssparser
cssparser-macros 0.7.1, MPL-2.0, https://github.com/servo/rust-cssparser
dtoa-short 0.3.5, MPL-2.0, https://github.com/upsuper/dtoa-short
option-ext 0.2.0, MPL-2.0, https://github.com/soc/option-ext.git
selectors 0.41.0, MPL-2.0, https://github.com/servo/stylo
    The Servo Project Developers
```

```
Mozilla Public License Version 2.0
==================================

1. Definitions
--------------

1.1. "Contributor"
    means each individual or legal entity that creates, contributes to
    the creation of, or owns Covered Software.

1.2. "Contributor Version"
    means the combination of the Contributions of others (if any) used
    by a Contributor and that particular Contributor's Contribution.

1.3. "Contribution"
    means Covered Software of a particular Contributor.

1.4. "Covered Software"
    means Source Code Form to which the initial Contributor has attached
    the notice in Exhibit A, the Executable Form of such Source Code
    Form, and Modifications of such Source Code Form, in each case
    including portions thereof.

1.5. "Incompatible With Secondary Licenses"
    means

    (a) that the initial Contributor has attached the notice described
        in Exhibit B to the Covered Software; or

    (b) that the Covered Software was made available under the terms of
        version 1.1 or earlier of the License, but not also under the
        terms of a Secondary License.

1.6. "Executable Form"
    means any form of the work other than Source Code Form.

1.7. "Larger Work"
    means a work that combines Covered Software with other material, in
    a separate file or files, that is not Covered Software.

1.8. "License"
    means this document.

1.9. "Licensable"
    means having the right to grant, to the maximum extent possible,
    whether at the time of the initial grant or subsequently, any and
    all of the rights conveyed by this License.

1.10. "Modifications"
    means any of the following:

    (a) any file in Source Code Form that results from an addition to,
        deletion from, or modification of the contents of Covered
        Software; or

    (b) any new file in Source Code Form that contains any Covered
        Software.

1.11. "Patent Claims" of a Contributor
    means any patent claim(s), including without limitation, method,
    process, and apparatus claims, in any patent Licensable by such
    Contributor that would be infringed, but for the grant of the
    License, by the making, using, selling, offering for sale, having
    made, import, or transfer of either its Contributions or its
    Contributor Version.

1.12. "Secondary License"
    means either the GNU General Public License, Version 2.0, the GNU
    Lesser General Public License, Version 2.1, the GNU Affero General
    Public License, Version 3.0, or any later versions of those
    licenses.

1.13. "Source Code Form"
    means the form of the work preferred for making modifications.

1.14. "You" (or "Your")
    means an individual or a legal entity exercising rights under this
    License. For legal entities, "You" includes any entity that
    controls, is controlled by, or is under common control with You. For
    purposes of this definition, "control" means (a) the power, direct
    or indirect, to cause the direction or management of such entity,
    whether by contract or otherwise, or (b) ownership of more than
    fifty percent (50%) of the outstanding shares or beneficial
    ownership of such entity.

2. License Grants and Conditions
--------------------------------

2.1. Grants

Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license:

(a) under intellectual property rights (other than patent or trademark)
    Licensable by such Contributor to use, reproduce, make available,
    modify, display, perform, distribute, and otherwise exploit its
    Contributions, either on an unmodified basis, with Modifications, or
    as part of a Larger Work; and

(b) under Patent Claims of such Contributor to make, use, sell, offer
    for sale, have made, import, and otherwise transfer either its
    Contributions or its Contributor Version.

2.2. Effective Date

The licenses granted in Section 2.1 with respect to any Contribution
become effective for each Contribution on the date the Contributor first
distributes such Contribution.

2.3. Limitations on Grant Scope

The licenses granted in this Section 2 are the only rights granted under
this License. No additional rights or licenses will be implied from the
distribution or licensing of Covered Software under this License.
Notwithstanding Section 2.1(b) above, no patent license is granted by a
Contributor:

(a) for any code that a Contributor has removed from Covered Software;
    or

(b) for infringements caused by: (i) Your and any other third party's
    modifications of Covered Software, or (ii) the combination of its
    Contributions with other software (except as part of its Contributor
    Version); or

(c) under Patent Claims infringed by Covered Software in the absence of
    its Contributions.

This License does not grant any rights in the trademarks, service marks,
or logos of any Contributor (except as may be necessary to comply with
the notice requirements in Section 3.4).

2.4. Subsequent Licenses

No Contributor makes additional grants as a result of Your choice to
distribute the Covered Software under a subsequent version of this
License (see Section 10.2) or under the terms of a Secondary License (if
permitted under the terms of Section 3.3).

2.5. Representation

Each Contributor represents that the Contributor believes its
Contributions are its original creation(s) or it has sufficient rights
to grant the rights to its Contributions conveyed by this License.

2.6. Fair Use

This License is not intended to limit any rights You have under
applicable copyright doctrines of fair use, fair dealing, or other
equivalents.

2.7. Conditions

Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the licenses granted
in Section 2.1.

3. Responsibilities
-------------------

3.1. Distribution of Source Form

All distribution of Covered Software in Source Code Form, including any
Modifications that You create or to which You contribute, must be under
the terms of this License. You must inform recipients that the Source
Code Form of the Covered Software is governed by the terms of this
License, and how they can obtain a copy of this License. You may not
attempt to alter or restrict the recipients' rights in the Source Code
Form.

3.2. Distribution of Executable Form

If You distribute Covered Software in Executable Form then:

(a) such Covered Software must also be made available in Source Code
    Form, as described in Section 3.1, and You must inform recipients of
    the Executable Form how they can obtain a copy of such Source Code
    Form by reasonable means in a timely manner, at a charge no more
    than the cost of distribution to the recipient; and

(b) You may distribute such Executable Form under the terms of this
    License, or sublicense it under different terms, provided that the
    license for the Executable Form does not attempt to limit or alter
    the recipients' rights in the Source Code Form under this License.

3.3. Distribution of a Larger Work

You may create and distribute a Larger Work under terms of Your choice,
provided that You also comply with the requirements of this License for
the Covered Software. If the Larger Work is a combination of Covered
Software with a work governed by one or more Secondary Licenses, and the
Covered Software is not Incompatible With Secondary Licenses, this
License permits You to additionally distribute such Covered Software
under the terms of such Secondary License(s), so that the recipient of
the Larger Work may, at their option, further distribute the Covered
Software under the terms of either this License or such Secondary
License(s).

3.4. Notices

You may not remove or alter the substance of any license notices
(including copyright notices, patent notices, disclaimers of warranty,
or limitations of liability) contained within the Source Code Form of
the Covered Software, except that You may alter any license notices to
the extent required to remedy known factual inaccuracies.

3.5. Application of Additional Terms

You may choose to offer, and to charge a fee for, warranty, support,
indemnity or liability obligations to one or more recipients of Covered
Software. However, You may do so only on Your own behalf, and not on
behalf of any Contributor. You must make it absolutely clear that any
such warranty, support, indemnity, or liability obligation is offered by
You alone, and You hereby agree to indemnify every Contributor for any
liability incurred by such Contributor as a result of warranty, support,
indemnity or liability terms You offer. You may include additional
disclaimers of warranty and limitations of liability specific to any
jurisdiction.

4. Inability to Comply Due to Statute or Regulation
---------------------------------------------------

If it is impossible for You to comply with any of the terms of this
License with respect to some or all of the Covered Software due to
statute, judicial order, or regulation then You must: (a) comply with
the terms of this License to the maximum extent possible; and (b)
describe the limitations and the code they affect. Such description must
be placed in a text file included with all distributions of the Covered
Software under this License. Except to the extent prohibited by statute
or regulation, such description must be sufficiently detailed for a
recipient of ordinary skill to be able to understand it.

5. Termination
--------------

5.1. The rights granted under this License will terminate automatically
if You fail to comply with any of its terms. However, if You become
compliant, then the rights granted under this License from a particular
Contributor are reinstated (a) provisionally, unless and until such
Contributor explicitly and finally terminates Your grants, and (b) on an
ongoing basis, if such Contributor fails to notify You of the
non-compliance by some reasonable means prior to 60 days after You have
come back into compliance. Moreover, Your grants from a particular
Contributor are reinstated on an ongoing basis if such Contributor
notifies You of the non-compliance by some reasonable means, this is the
first time You have received notice of non-compliance with this License
from such Contributor, and You become compliant prior to 30 days after
Your receipt of the notice.

5.2. If You initiate litigation against any entity by asserting a patent
infringement claim (excluding declaratory judgment actions,
counter-claims, and cross-claims) alleging that a Contributor Version
directly or indirectly infringes any patent, then the rights granted to
You by any and all Contributors for the Covered Software under Section
2.1 of this License shall terminate.

5.3. In the event of termination under Sections 5.1 or 5.2 above, all
end user license agreements (excluding distributors and resellers) which
have been validly granted by You or Your distributors under this License
prior to termination shall survive termination.

************************************************************************
*                                                                      *
*  6. Disclaimer of Warranty                                           *
*  -------------------------                                           *
*                                                                      *
*  Covered Software is provided under this License on an "as is"       *
*  basis, without warranty of any kind, either expressed, implied, or  *
*  statutory, including, without limitation, warranties that the       *
*  Covered Software is free of defects, merchantable, fit for a        *
*  particular purpose or non-infringing. The entire risk as to the     *
*  quality and performance of the Covered Software is with You.        *
*  Should any Covered Software prove defective in any respect, You     *
*  (not any Contributor) assume the cost of any necessary servicing,   *
*  repair, or correction. This disclaimer of warranty constitutes an   *
*  essential part of this License. No use of any Covered Software is   *
*  authorized under this License except under this disclaimer.         *
*                                                                      *
************************************************************************

************************************************************************
*                                                                      *
*  7. Limitation of Liability                                          *
*  --------------------------                                          *
*                                                                      *
*  Under no circumstances and under no legal theory, whether tort      *
*  (including negligence), contract, or otherwise, shall any           *
*  Contributor, or anyone who distributes Covered Software as          *
*  permitted above, be liable to You for any direct, indirect,         *
*  special, incidental, or consequential damages of any character      *
*  including, without limitation, damages for lost profits, loss of    *
*  goodwill, work stoppage, computer failure or malfunction, or any    *
*  and all other commercial damages or losses, even if such party      *
*  shall have been informed of the possibility of such damages. This   *
*  limitation of liability shall not apply to liability for death or   *
*  personal injury resulting from such party's negligence to the       *
*  extent applicable law prohibits such limitation. Some               *
*  jurisdictions do not allow the exclusion or limitation of           *
*  incidental or consequential damages, so this exclusion and          *
*  limitation may not apply to You.                                    *
*                                                                      *
************************************************************************

8. Litigation
-------------

Any litigation relating to this License may be brought only in the
courts of a jurisdiction where the defendant maintains its principal
place of business and such litigation shall be governed by laws of that
jurisdiction, without reference to its conflict-of-law provisions.
Nothing in this Section shall prevent a party's ability to bring
cross-claims or counter-claims.

9. Miscellaneous
----------------

This License represents the complete agreement concerning the subject
matter hereof. If any provision of this License is held to be
unenforceable, such provision shall be reformed only to the extent
necessary to make it enforceable. Any law or regulation which provides
that the language of a contract shall be construed against the drafter
shall not be used to construe this License against a Contributor.

10. Versions of the License
---------------------------

10.1. New Versions

Mozilla Foundation is the license steward. Except as provided in Section
10.3, no one other than the license steward has the right to modify or
publish new versions of this License. Each version will be given a
distinguishing version number.

10.2. Effect of New Versions

You may distribute the Covered Software under the terms of the version
of the License under which You originally received the Covered Software,
or under the terms of any subsequent version published by the license
steward.

10.3. Modified Versions

If you create software not governed by this License, and you want to
create a new license for such software, you may create and use a
modified version of this License if you rename the license and remove
any references to the name of the license steward (except to note that
such modified license differs from this License).

10.4. Distributing Source Code Form that is Incompatible With Secondary
Licenses

If You choose to distribute Source Code Form that is Incompatible With
Secondary Licenses under the terms of this version of the License, the
notice described in Exhibit B of this License must be attached.

Exhibit A - Source Code Form License Notice
-------------------------------------------

  This Source Code Form is subject to the terms of the Mozilla Public
  License, v. 2.0. If a copy of the MPL was not distributed with this
  file, You can obtain one at http://mozilla.org/MPL/2.0/.

If it is not possible or desirable to put the notice in a particular
file, then You may include the notice in a location (such as a LICENSE
file in a relevant directory) where a recipient would be likely to look
for such a notice.

You may add additional accurate notices of copyright ownership.

Exhibit B - "Incompatible With Secondary Licenses" Notice
---------------------------------------------------------

  This Source Code Form is "Incompatible With Secondary Licenses", as
  defined by the Mozilla Public License, v. 2.0.
```

#### OFL-1.1

```
Inter, OFL-1.1, https://github.com/rsms/inter
    Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter) Inter-Italic[opsz,wght].ttf: Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter)
    This Font Software is licensed under the SIL Open Font License, Version 1.1.
    This license is copied below, and is also available with a FAQ at:
    http://scripts.sil.org/OFL
JetBrains Mono, OFL-1.1, https://github.com/JetBrains/JetBrainsMono
    Copyright 2020 The JetBrains Mono Project Authors (https://github.com/JetBrains/JetBrainsMono) JetBrainsMono-Italic[wght].ttf: Copyright 2020 The JetBrains Mono Project Authors (https://github.com/JetBrains/JetBrainsMono)
    This Font Software is licensed under the SIL Open Font License, Version 1.1.
    This license is copied below, and is also available with a FAQ at:
    http://scripts.sil.org/OFL
VT323, OFL-1.1, https://github.com/phoikoi/VT323
    Copyright 2011, The VT323 Project Authors (peter.hull@oikoi.com)
    This Font Software is licensed under the SIL Open Font License, Version 1.1.
    This license is copied below, and is also available with a FAQ at:
    http://scripts.sil.org/OFL
```

```
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

#### Unicode-3.0

```
icu_collections 2.4.0, Unicode-3.0, https://github.com/unicode-org/icu4x
icu_locale_core 2.4.0, Unicode-3.0, https://github.com/unicode-org/icu4x
icu_normalizer 2.4.0, Unicode-3.0, https://github.com/unicode-org/icu4x
icu_normalizer_data 2.4.0, Unicode-3.0, https://github.com/unicode-org/icu4x
icu_properties 2.4.0, Unicode-3.0, https://github.com/unicode-org/icu4x
icu_properties_data 2.4.0, Unicode-3.0, https://github.com/unicode-org/icu4x
icu_provider 2.4.0, Unicode-3.0, https://github.com/unicode-org/icu4x
litemap 0.8.3, Unicode-3.0, https://github.com/unicode-org/icu4x
potential_utf 0.1.6, Unicode-3.0, https://github.com/unicode-org/icu4x
tinystr 0.8.5, Unicode-3.0, https://github.com/unicode-org/icu4x
writeable 0.6.4, Unicode-3.0, https://github.com/unicode-org/icu4x
yoke 0.8.4, Unicode-3.0, https://github.com/unicode-org/icu4x
yoke-derive 0.8.4, Unicode-3.0, https://github.com/unicode-org/icu4x
zerofrom 0.1.8, Unicode-3.0, https://github.com/unicode-org/icu4x
zerofrom-derive 0.1.8, Unicode-3.0, https://github.com/unicode-org/icu4x
zerotrie 0.2.5, Unicode-3.0, https://github.com/unicode-org/icu4x
zerovec 0.11.9, Unicode-3.0, https://github.com/unicode-org/icu4x
zerovec-derive 0.11.7, Unicode-3.0, https://github.com/unicode-org/icu4x
```

```
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 2020-2024 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0

—

Portions of ICU4X may have been adapted from ICU4C and/or ICU4J.
ICU 1.8.1 to ICU 57.1 © 1995-2016 International Business Machines Corporation and others.
```

#### Unicode-3.0, as worded by unicode-ident

```
unicode-ident 1.0.27, (MIT OR Apache-2.0) AND Unicode-3.0, https://github.com/dtolnay/unicode-ident
```

```
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2023 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```

#### Zlib

```
foldhash 0.1.5, Zlib, https://github.com/orlp/foldhash
    Copyright (c) 2024 Orson Peters
foldhash 0.2.0, Zlib, https://github.com/orlp/foldhash
    Copyright (c) 2024 Orson Peters
zlib-rs 0.6.9, Zlib, https://github.com/trifectatechfoundation/zlib-rs
    (C) 2024 Trifecta Tech Foundation
```

```
This software is provided 'as-is', without any express or implied warranty. In
no event will the authors be held liable for any damages arising from the use of
this software.

Permission is granted to anyone to use this software for any purpose, including
commercial applications, and to alter it and redistribute it freely, subject to
the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim
    that you wrote the original software. If you use this software in a product,
    an acknowledgment in the product documentation would be appreciated but is
    not required.

2. Altered source versions must be plainly marked as such, and must not be
    misrepresented as being the original software.

3. This notice may not be removed or altered from any source distribution.
```

#### The notice of aho-corasick

```
aho-corasick 1.1.5, Unlicense OR MIT, https://github.com/BurntSushi/aho-corasick
byteorder 1.5.1, Unlicense OR MIT, https://github.com/BurntSushi/byteorder
memchr 2.8.3, Unlicense OR MIT, https://github.com/BurntSushi/memchr
same-file 1.0.6, Unlicense/MIT, https://github.com/BurntSushi/same-file
termcolor 1.4.1, Unlicense OR MIT, https://github.com/BurntSushi/termcolor
walkdir 2.5.1, Unlicense/MIT, https://github.com/BurntSushi/walkdir
```

```
This project is dual-licensed under the Unlicense and MIT licenses.

You may use this code under the terms of either license.
```

#### The notice of chrono

```
chrono 0.4.46, MIT OR Apache-2.0, https://github.com/chronotope/chrono
```

```
Rust-chrono is dual-licensed under The MIT License [1] and
Apache 2.0 License [2]. Copyright (c) 2014--2026, Kang Seonghoon and
contributors.

Nota Bene: This is same as the Rust Project's own license.


[1]: <http://opensource.org/licenses/MIT>, which is reproduced below:

~~~~
The MIT License (MIT)

Copyright (c) 2014, Kang Seonghoon.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~


[2]: <http://www.apache.org/licenses/LICENSE-2.0>, which is reproduced below:

~~~~
                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~
```

#### The notice of core-graphics

```
core-graphics 0.25.0, MIT OR Apache-2.0, https://github.com/servo/core-foundation-rs
unicode-width 0.2.3, MIT OR Apache-2.0, https://github.com/unicode-rs/unicode-width
```

```
Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option. All files in the project carrying such notice may not be
copied, modified, or distributed except according to those terms.
```

#### The notice of crossbeam-channel

```
crossbeam-channel 0.5.17, MIT OR Apache-2.0, https://github.com/crossbeam-rs/crossbeam
```

```
===============================================================================

matching.go
https://creativecommons.org/licenses/by/3.0/legalcode

Creative Commons Legal Code

Attribution 3.0 Unported

    CREATIVE COMMONS CORPORATION IS NOT A LAW FIRM AND DOES NOT PROVIDE
    LEGAL SERVICES. DISTRIBUTION OF THIS LICENSE DOES NOT CREATE AN
    ATTORNEY-CLIENT RELATIONSHIP. CREATIVE COMMONS PROVIDES THIS
    INFORMATION ON AN "AS-IS" BASIS. CREATIVE COMMONS MAKES NO WARRANTIES
    REGARDING THE INFORMATION PROVIDED, AND DISCLAIMS LIABILITY FOR
    DAMAGES RESULTING FROM ITS USE.

License

THE WORK (AS DEFINED BELOW) IS PROVIDED UNDER THE TERMS OF THIS CREATIVE
COMMONS PUBLIC LICENSE ("CCPL" OR "LICENSE"). THE WORK IS PROTECTED BY
COPYRIGHT AND/OR OTHER APPLICABLE LAW. ANY USE OF THE WORK OTHER THAN AS
AUTHORIZED UNDER THIS LICENSE OR COPYRIGHT LAW IS PROHIBITED.

BY EXERCISING ANY RIGHTS TO THE WORK PROVIDED HERE, YOU ACCEPT AND AGREE
TO BE BOUND BY THE TERMS OF THIS LICENSE. TO THE EXTENT THIS LICENSE MAY
BE CONSIDERED TO BE A CONTRACT, THE LICENSOR GRANTS YOU THE RIGHTS
CONTAINED HERE IN CONSIDERATION OF YOUR ACCEPTANCE OF SUCH TERMS AND
CONDITIONS.

1. Definitions

 a. "Adaptation" means a work based upon the Work, or upon the Work and
    other pre-existing works, such as a translation, adaptation,
    derivative work, arrangement of music or other alterations of a
    literary or artistic work, or phonogram or performance and includes
    cinematographic adaptations or any other form in which the Work may be
    recast, transformed, or adapted including in any form recognizably
    derived from the original, except that a work that constitutes a
    Collection will not be considered an Adaptation for the purpose of
    this License. For the avoidance of doubt, where the Work is a musical
    work, performance or phonogram, the synchronization of the Work in
    timed-relation with a moving image ("synching") will be considered an
    Adaptation for the purpose of this License.
 b. "Collection" means a collection of literary or artistic works, such as
    encyclopedias and anthologies, or performances, phonograms or
    broadcasts, or other works or subject matter other than works listed
    in Section 1(f) below, which, by reason of the selection and
    arrangement of their contents, constitute intellectual creations, in
    which the Work is included in its entirety in unmodified form along
    with one or more other contributions, each constituting separate and
    independent works in themselves, which together are assembled into a
    collective whole. A work that constitutes a Collection will not be
    considered an Adaptation (as defined above) for the purposes of this
    License.
 c. "Distribute" means to make available to the public the original and
    copies of the Work or Adaptation, as appropriate, through sale or
    other transfer of ownership.
 d. "Licensor" means the individual, individuals, entity or entities that
    offer(s) the Work under the terms of this License.
 e. "Original Author" means, in the case of a literary or artistic work,
    the individual, individuals, entity or entities who created the Work
    or if no individual or entity can be identified, the publisher; and in
    addition (i) in the case of a performance the actors, singers,
    musicians, dancers, and other persons who act, sing, deliver, declaim,
    play in, interpret or otherwise perform literary or artistic works or
    expressions of folklore; (ii) in the case of a phonogram the producer
    being the person or legal entity who first fixes the sounds of a
    performance or other sounds; and, (iii) in the case of broadcasts, the
    organization that transmits the broadcast.
 f. "Work" means the literary and/or artistic work offered under the terms
    of this License including without limitation any production in the
    literary, scientific and artistic domain, whatever may be the mode or
    form of its expression including digital form, such as a book,
    pamphlet and other writing; a lecture, address, sermon or other work
    of the same nature; a dramatic or dramatico-musical work; a
    choreographic work or entertainment in dumb show; a musical
    composition with or without words; a cinematographic work to which are
    assimilated works expressed by a process analogous to cinematography;
    a work of drawing, painting, architecture, sculpture, engraving or
    lithography; a photographic work to which are assimilated works
    expressed by a process analogous to photography; a work of applied
    art; an illustration, map, plan, sketch or three-dimensional work
    relative to geography, topography, architecture or science; a
    performance; a broadcast; a phonogram; a compilation of data to the
    extent it is protected as a copyrightable work; or a work performed by
    a variety or circus performer to the extent it is not otherwise
    considered a literary or artistic work.
 g. "You" means an individual or entity exercising rights under this
    License who has not previously violated the terms of this License with
    respect to the Work, or who has received express permission from the
    Licensor to exercise rights under this License despite a previous
    violation.
 h. "Publicly Perform" means to perform public recitations of the Work and
    to communicate to the public those public recitations, by any means or
    process, including by wire or wireless means or public digital
    performances; to make available to the public Works in such a way that
    members of the public may access these Works from a place and at a
    place individually chosen by them; to perform the Work to the public
    by any means or process and the communication to the public of the
    performances of the Work, including by public digital performance; to
    broadcast and rebroadcast the Work by any means including signs,
    sounds or images.
 i. "Reproduce" means to make copies of the Work by any means including
    without limitation by sound or visual recordings and the right of
    fixation and reproducing fixations of the Work, including storage of a
    protected performance or phonogram in digital form or other electronic
    medium.

2. Fair Dealing Rights. Nothing in this License is intended to reduce,
limit, or restrict any uses free from copyright or rights arising from
limitations or exceptions that are provided for in connection with the
copyright protection under copyright law or other applicable laws.

3. License Grant. Subject to the terms and conditions of this License,
Licensor hereby grants You a worldwide, royalty-free, non-exclusive,
perpetual (for the duration of the applicable copyright) license to
exercise the rights in the Work as stated below:

 a. to Reproduce the Work, to incorporate the Work into one or more
    Collections, and to Reproduce the Work as incorporated in the
    Collections;
 b. to create and Reproduce Adaptations provided that any such Adaptation,
    including any translation in any medium, takes reasonable steps to
    clearly label, demarcate or otherwise identify that changes were made
    to the original Work. For example, a translation could be marked "The
    original work was translated from English to Spanish," or a
    modification could indicate "The original work has been modified.";
 c. to Distribute and Publicly Perform the Work including as incorporated
    in Collections; and,
 d. to Distribute and Publicly Perform Adaptations.
 e. For the avoidance of doubt:

     i. Non-waivable Compulsory License Schemes. In those jurisdictions in
        which the right to collect royalties through any statutory or
        compulsory licensing scheme cannot be waived, the Licensor
        reserves the exclusive right to collect such royalties for any
        exercise by You of the rights granted under this License;
    ii. Waivable Compulsory License Schemes. In those jurisdictions in
        which the right to collect royalties through any statutory or
        compulsory licensing scheme can be waived, the Licensor waives the
        exclusive right to collect such royalties for any exercise by You
        of the rights granted under this License; and,
   iii. Voluntary License Schemes. The Licensor waives the right to
        collect royalties, whether individually or, in the event that the
        Licensor is a member of a collecting society that administers
        voluntary licensing schemes, via that society, from any exercise
        by You of the rights granted under this License.

The above rights may be exercised in all media and formats whether now
known or hereafter devised. The above rights include the right to make
such modifications as are technically necessary to exercise the rights in
other media and formats. Subject to Section 8(f), all rights not expressly
granted by Licensor are hereby reserved.

4. Restrictions. The license granted in Section 3 above is expressly made
subject to and limited by the following restrictions:

 a. You may Distribute or Publicly Perform the Work only under the terms
    of this License. You must include a copy of, or the Uniform Resource
    Identifier (URI) for, this License with every copy of the Work You
    Distribute or Publicly Perform. You may not offer or impose any terms
    on the Work that restrict the terms of this License or the ability of
    the recipient of the Work to exercise the rights granted to that
    recipient under the terms of the License. You may not sublicense the
    Work. You must keep intact all notices that refer to this License and
    to the disclaimer of warranties with every copy of the Work You
    Distribute or Publicly Perform. When You Distribute or Publicly
    Perform the Work, You may not impose any effective technological
    measures on the Work that restrict the ability of a recipient of the
    Work from You to exercise the rights granted to that recipient under
    the terms of the License. This Section 4(a) applies to the Work as
    incorporated in a Collection, but this does not require the Collection
    apart from the Work itself to be made subject to the terms of this
    License. If You create a Collection, upon notice from any Licensor You
    must, to the extent practicable, remove from the Collection any credit
    as required by Section 4(b), as requested. If You create an
    Adaptation, upon notice from any Licensor You must, to the extent
    practicable, remove from the Adaptation any credit as required by
    Section 4(b), as requested.
 b. If You Distribute, or Publicly Perform the Work or any Adaptations or
    Collections, You must, unless a request has been made pursuant to
    Section 4(a), keep intact all copyright notices for the Work and
    provide, reasonable to the medium or means You are utilizing: (i) the
    name of the Original Author (or pseudonym, if applicable) if supplied,
    and/or if the Original Author and/or Licensor designate another party
    or parties (e.g., a sponsor institute, publishing entity, journal) for
    attribution ("Attribution Parties") in Licensor's copyright notice,
    terms of service or by other reasonable means, the name of such party
    or parties; (ii) the title of the Work if supplied; (iii) to the
    extent reasonably practicable, the URI, if any, that Licensor
    specifies to be associated with the Work, unless such URI does not
    refer to the copyright notice or licensing information for the Work;
    and (iv) , consistent with Section 3(b), in the case of an Adaptation,
    a credit identifying the use of the Work in the Adaptation (e.g.,
    "French translation of the Work by Original Author," or "Screenplay
    based on original Work by Original Author"). The credit required by
    this Section 4 (b) may be implemented in any reasonable manner;
    provided, however, that in the case of a Adaptation or Collection, at
    a minimum such credit will appear, if a credit for all contributing
    authors of the Adaptation or Collection appears, then as part of these
    credits and in a manner at least as prominent as the credits for the
    other contributing authors. For the avoidance of doubt, You may only
    use the credit required by this Section for the purpose of attribution
    in the manner set out above and, by exercising Your rights under this
    License, You may not implicitly or explicitly assert or imply any
    connection with, sponsorship or endorsement by the Original Author,
    Licensor and/or Attribution Parties, as appropriate, of You or Your
    use of the Work, without the separate, express prior written
    permission of the Original Author, Licensor and/or Attribution
    Parties.
 c. Except as otherwise agreed in writing by the Licensor or as may be
    otherwise permitted by applicable law, if You Reproduce, Distribute or
    Publicly Perform the Work either by itself or as part of any
    Adaptations or Collections, You must not distort, mutilate, modify or
    take other derogatory action in relation to the Work which would be
    prejudicial to the Original Author's honor or reputation. Licensor
    agrees that in those jurisdictions (e.g. Japan), in which any exercise
    of the right granted in Section 3(b) of this License (the right to
    make Adaptations) would be deemed to be a distortion, mutilation,
    modification or other derogatory action prejudicial to the Original
    Author's honor and reputation, the Licensor will waive or not assert,
    as appropriate, this Section, to the fullest extent permitted by the
    applicable national law, to enable You to reasonably exercise Your
    right under Section 3(b) of this License (right to make Adaptations)
    but not otherwise.

5. Representations, Warranties and Disclaimer

UNLESS OTHERWISE MUTUALLY AGREED TO BY THE PARTIES IN WRITING, LICENSOR
OFFERS THE WORK AS-IS AND MAKES NO REPRESENTATIONS OR WARRANTIES OF ANY
KIND CONCERNING THE WORK, EXPRESS, IMPLIED, STATUTORY OR OTHERWISE,
INCLUDING, WITHOUT LIMITATION, WARRANTIES OF TITLE, MERCHANTIBILITY,
FITNESS FOR A PARTICULAR PURPOSE, NONINFRINGEMENT, OR THE ABSENCE OF
LATENT OR OTHER DEFECTS, ACCURACY, OR THE PRESENCE OF ABSENCE OF ERRORS,
WHETHER OR NOT DISCOVERABLE. SOME JURISDICTIONS DO NOT ALLOW THE EXCLUSION
OF IMPLIED WARRANTIES, SO SUCH EXCLUSION MAY NOT APPLY TO YOU.

6. Limitation on Liability. EXCEPT TO THE EXTENT REQUIRED BY APPLICABLE
LAW, IN NO EVENT WILL LICENSOR BE LIABLE TO YOU ON ANY LEGAL THEORY FOR
ANY SPECIAL, INCIDENTAL, CONSEQUENTIAL, PUNITIVE OR EXEMPLARY DAMAGES
ARISING OUT OF THIS LICENSE OR THE USE OF THE WORK, EVEN IF LICENSOR HAS
BEEN ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.

7. Termination

 a. This License and the rights granted hereunder will terminate
    automatically upon any breach by You of the terms of this License.
    Individuals or entities who have received Adaptations or Collections
    from You under this License, however, will not have their licenses
    terminated provided such individuals or entities remain in full
    compliance with those licenses. Sections 1, 2, 5, 6, 7, and 8 will
    survive any termination of this License.
 b. Subject to the above terms and conditions, the license granted here is
    perpetual (for the duration of the applicable copyright in the Work).
    Notwithstanding the above, Licensor reserves the right to release the
    Work under different license terms or to stop distributing the Work at
    any time; provided, however that any such election will not serve to
    withdraw this License (or any other license that has been, or is
    required to be, granted under the terms of this License), and this
    License will continue in full force and effect unless terminated as
    stated above.

8. Miscellaneous

 a. Each time You Distribute or Publicly Perform the Work or a Collection,
    the Licensor offers to the recipient a license to the Work on the same
    terms and conditions as the license granted to You under this License.
 b. Each time You Distribute or Publicly Perform an Adaptation, Licensor
    offers to the recipient a license to the original Work on the same
    terms and conditions as the license granted to You under this License.
 c. If any provision of this License is invalid or unenforceable under
    applicable law, it shall not affect the validity or enforceability of
    the remainder of the terms of this License, and without further action
    by the parties to this agreement, such provision shall be reformed to
    the minimum extent necessary to make such provision valid and
    enforceable.
 d. No term or provision of this License shall be deemed waived and no
    breach consented to unless such waiver or consent shall be in writing
    and signed by the party to be charged with such waiver or consent.
 e. This License constitutes the entire agreement between the parties with
    respect to the Work licensed here. There are no understandings,
    agreements or representations with respect to the Work not specified
    here. Licensor shall not be bound by any additional provisions that
    may appear in any communication from You. This License may not be
    modified without the mutual written agreement of the Licensor and You.
 f. The rights granted under, and the subject matter referenced, in this
    License were drafted utilizing the terminology of the Berne Convention
    for the Protection of Literary and Artistic Works (as amended on
    September 28, 1979), the Rome Convention of 1961, the WIPO Copyright
    Treaty of 1996, the WIPO Performances and Phonograms Treaty of 1996
    and the Universal Copyright Convention (as revised on July 24, 1971).
    These rights and subject matter take effect in the relevant
    jurisdiction in which the License terms are sought to be enforced
    according to the corresponding provisions of the implementation of
    those treaty provisions in the applicable national law. If the
    standard suite of rights granted under applicable copyright law
    includes additional rights not granted under this License, such
    additional rights are deemed to be included in the License; this
    License is not intended to restrict the license of any rights under
    applicable law.


Creative Commons Notice

    Creative Commons is not a party to this License, and makes no warranty
    whatsoever in connection with the Work. Creative Commons will not be
    liable to You or any party on any legal theory for any damages
    whatsoever, including without limitation any general, special,
    incidental or consequential damages arising in connection to this
    license. Notwithstanding the foregoing two (2) sentences, if Creative
    Commons has expressly identified itself as the Licensor hereunder, it
    shall have all rights and obligations of Licensor.

    Except for the limited purpose of indicating to the public that the
    Work is licensed under the CCPL, Creative Commons does not authorize
    the use by either party of the trademark "Creative Commons" or any
    related trademark or logo of Creative Commons without the prior
    written consent of Creative Commons. Any permitted use will be in
    compliance with Creative Commons' then-current trademark usage
    guidelines, as may be published on its website or otherwise made
    available upon request from time to time. For the avoidance of doubt,
    this trademark restriction does not form part of this License.

    Creative Commons may be contacted at https://creativecommons.org/.

===============================================================================

The Go Programming Language
https://golang.org/LICENSE

Copyright (c) 2009 The Go Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

===============================================================================

The Rust Programming Language
https://github.com/rust-lang/rust/blob/master/LICENSE-MIT

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

===============================================================================

The Rust Programming Language
https://github.com/rust-lang/rust/blob/master/LICENSE-APACHE

                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

#### The notice of siphasher

```
siphasher 1.0.5, MIT OR Apache-2.0, https://github.com/jedisct1/rust-siphash
```

```
Copyright 2012-2016 The Rust Project Developers.
Copyright 2016-2026 Frank Denis.

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option.
```

#### The notice of typenum

```
typenum 1.20.1, MIT OR Apache-2.0, https://github.com/paholg/typenum
```

```
MIT OR Apache-2.0
```

#### The notice of utf8_iter

```
utf8_iter 1.1.0, Apache-2.0 OR MIT, https://github.com/hsivonen/utf8_iter
```

```
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).

--

The implementation for Utf8CharIndices was adapted from the
CharIndices implementation of the Rust standard library at revision
ab32548539ec38a939c1b58599249f3b54130026
(https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/library/core/src/str/iter.rs).

Excerpt from https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/COPYRIGHT ,
which refers to
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-APACHE
and
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-MIT
:

For full authorship information, see the version control history or
https://thanks.rust-lang.org

Except as otherwise noted (below and/or in individual files), Rust is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
```

#### The notice of utf_types

```
utf_types 1.0.0, Apache-2.0 OR MIT, https://github.com/hsivonen/utf_types
```

```
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).
```

#### The notice of @fortawesome/fontawesome-common-types

```
@fortawesome/fontawesome-common-types 7.3.1, MIT, https://fontawesome.com
@fortawesome/free-solid-svg-icons 7.3.1, (CC-BY-4.0 AND MIT), https://fontawesome.com
```

```
Fonticons, Inc. (https://fontawesome.com)

--------------------------------------------------------------------------------

Font Awesome Free License

Font Awesome Free is free, open source, and GPL friendly. You can use it for
commercial projects, open source projects, or really almost whatever you want.
Full Font Awesome Free license: https://fontawesome.com/license/free.

--------------------------------------------------------------------------------

# Icons: CC BY 4.0 License (https://creativecommons.org/licenses/by/4.0/)

The Font Awesome Free download is licensed under a Creative Commons
Attribution 4.0 International License and applies to all icons packaged
as SVG and JS file types.

--------------------------------------------------------------------------------

# Fonts: SIL OFL 1.1 License

In the Font Awesome Free download, the SIL OFL license applies to all icons
packaged as web and desktop font files.

Copyright (c) 2026 Fonticons, Inc. (https://fontawesome.com)
with Reserved Font Name: "Font Awesome".

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL

SIL OPEN FONT LICENSE
Version 1.1 - 26 February 2007

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting — in part or in whole — any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.

--------------------------------------------------------------------------------

# Code: MIT License (https://opensource.org/licenses/MIT)

In the Font Awesome Free download, the MIT license applies to all non-font and
non-icon files.

Copyright 2026 Fonticons, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in the
Software without restriction, including without limitation the rights to use, copy,
modify, merge, publish, distribute, sublicense, and/or sell copies of the Software,
and to permit persons to whom the Software is furnished to do so, subject to the
following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

--------------------------------------------------------------------------------

# Attribution

Attribution is required by MIT, SIL OFL, and CC BY licenses. Downloaded Font
Awesome Free files already contain embedded comments with sufficient
attribution, so you shouldn't need to do anything additional when using these
files normally.

We've kept attribution comments terse, so we ask that you do not actively work
to remove them from files, especially code. They're a great way for folks to
learn about Font Awesome.

--------------------------------------------------------------------------------

# Brand Icons

All brand icons are trademarks of their respective owners. The use of these
trademarks does not indicate endorsement of the trademark holder by Font
Awesome, nor vice versa. **Please do not use brand logos for any purpose except
to represent the company, product, or service to which they refer.**
```

<!-- The end of what make -f Makefile.dev build-notices writes. -->
