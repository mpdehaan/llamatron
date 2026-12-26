# Credits

llamatron is Copyright (C) 2026 Michael DeHaan, released under the GNU General
Public License, version 3 or later. It has benefited from the open source
projects and public domain music below.

## Code llamatron Uses

The built-in synths follow these open source projects, whose licenses are
compatible with llamatron's. The implementations are llamatron's own. In the
code, a comment above each algorithm names the work it follows and its
license.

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
| [Ardour](https://github.com/Ardour/ardour) | Paul Davis, Robin Gareus and the Ardour contributors | GPL-2.0-or-later | How a VST3 plugin is hosted: its bundle opened and its factory read, a synth told from an effect by its "Instrument" sub-category, the order its sound engine and controls are made, connected, set up and started, its saved state's two blocks, the host's own objects it calls, its controllers through its MIDI mapping, and its own window (`src/plugin_host/src/found.rs`, `src/plugin_host/src/hosting/`) |
| [rust-vst3-host](https://github.com/HelgeSverre/rust-vst3-host) | Helge Sverre | MIT | Two ideas, no code: a plugin's slow commands sent over a pipe apart from its sound (`src/plugin_host/src/commands.rs`), and a plugin's moduleinfo.json read once its comments and trailing commas are taken out (`src/plugin_host/src/found.rs`) |
| [Pink Trombone](https://dood.al/pinktrombone/), as the [Faust libraries](https://github.com/grame-cncm/faustlibraries)' `pinktrombone.lib` holds it | Neil Thapen | MIT | The Computer mode's LF glottal pulse from Rd (`src/synthesis/src/synth/oscillators/speech/glottal.rs`) |

Speech also follows these papers: D. H. Klatt, "Software for a
cascade/parallel formant synthesizer", JASA 67(3), 1980, for each speech
sound's formants, levels and resonators; H. Fujisaki and K. Hirose, "Analysis
of voice fundamental frequency contours for declarative sentences of
Japanese", 1984, for the Spoken pitch of a line; and G. Fant, *Acoustic
Theory of Speech Production*, 1960, for the formants of the weak vowel; and C. F.
Sacia and C. J. Beck, "The power of fundamental speech sounds", *Bell System
Technical Journal* 5(3), 1926, for how loud each sound stands against the
others.

Guitar follows these papers: J. Bensa, S. Bilbao, R. Kronland-Martinet and J.
O. Smith, "The simulation of piano string vibration: from physical models to
finite difference schemes and digital waveguides", *JASA* 114(2), 2003, for the
stiff, damped string's equation that each string's partials are worked out
from; N. H. Fletcher and T. D. Rossing, *The Physics of Musical Instruments*,
1998, for a stiff string's partials; C. Valette, "The mechanics of vibrating
strings", in *Mechanics of Musical Instruments*, 1995, for how fast each
partial dies away; A. Paté, J.-L. Le Carrou and B. Fabre, "Predicting the
decay time of solid body electric guitar tones", *JASA* 135(5), 2014, for that
loss law's form and constants; T. Jungmann, "Theoretical and practical studies
on the behaviour of electric guitar pickups", thesis, Helsinki University of
Technology, 1994, and R. Paiva, J. Pakarinen and V. Välimäki, "Acoustics and
modeling of pickups", *Journal of the Audio Engineering Society* 60(10), 2012,
for the pickups' circuit and how a pickup hears a string. Its Bass mode also
follows M. van Walstijn, J. Bridges and S. Mehes, "A real-time synthesis
oriented tanpura model", *Proceedings of the International Conference on
Digital Audio Effects (DAFx-16)*, 2016, for the fretless's fingertip and
fingerboard and the frets under a slapped string, as patches acting on the
string's partials; and C. Issanchou, V. Acary, F. Pérignon, C. Touzé and
J.-L. Le Carrou, "Nonsmooth contact dynamics for the numerical simulation of
collisions in musical string instruments", *JASA* 143(5), 2018, for a bass
string's measured mass, tension and loss.

The CMU Pronouncing Dictionary is built into the program under this notice:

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
| [cpal](https://github.com/RustAudio/cpal) | the RustAudio contributors | Apache-2.0 | The stream of sound to the computer's sound output (`src/backend/src/audio/player.rs`) |
| [rtrb](https://github.com/mgeier/rtrb) | Stjepan Glavina and Matthias Geier | MIT or Apache-2.0 | The queues between the audio thread and the other threads, which take no lock (`src/backend/src/engine/events.rs`) |
| [midir](https://github.com/Boddlnagg/midir) | Patrick Reisert | MIT | The computer's MIDI inputs (`src/backend/src/midi_input.rs`), and its MIDI outputs where CoreMIDI is not (`src/backend/src/sender/outputs.rs`) |
| [coremidi](https://github.com/chris-zen/coremidi) | Christian Perez-Llamas | MIT | The MIDI outputs on macOS (`src/backend/src/sender/coremidi.rs`) |
| [libloading](https://github.com/nagisa/rust_libloading) | Simonas Kazlauskas | ISC | Loading the FluidSynth library while the program runs (`src/backend/src/fluid/mod.rs`) |
| [libc](https://github.com/rust-lang/libc) | the Rust Project's contributors | MIT or Apache-2.0 | The system's clock that notes are timed on (`src/backend/src/audio/clock.rs`), and the audio threads' priority (`src/backend/src/engine/workers.rs`); the memory and pipes shared with a plugin's process (`src/plugin_host/src/shared_block.rs`) |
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

llamatron plays General MIDI sounds through these, which are installed
separately ([Installing](INSTALLING.md)) and are not part of the program:

| Work | Author | License | What llamatron uses |
| --- | --- | --- | --- |
| [FluidSynth](https://github.com/FluidSynth/fluidsynth) | Peter Hanappe and others | LGPL-2.1-or-later | The sampler that plays General MIDI sounds: its library loaded while the program runs (`src/backend/src/fluid/mod.rs`), and its program for the WAV export |
| [GeneralUser GS](https://github.com/mrbumpy409/GeneralUser-GS) | S. Christian Collins | the GeneralUser GS license, version 2.0 | The SoundFont that FluidSynth plays, downloaded by `make install-fluidsynth` (`user_scripts/install_fluidsynth.sh`) |

The application's page is built, and llamatron is checked and its website
made, with these tools, none of which is part of the program:

| Work | Author | License | What llamatron uses |
| --- | --- | --- | --- |
| [Vite](https://github.com/vitejs/vite) | Evan You and the Vite contributors | MIT | Building the page into the files the program embeds |
| [@preact/preset-vite](https://github.com/preactjs/preset-vite) | the Preact Team | MIT | Building the page's Preact code |
| [TypeScript](https://github.com/microsoft/TypeScript) | the TypeScript authors | Apache-2.0 | Checking the page's types |
| [ESLint](https://github.com/eslint/eslint), with its rules (@eslint/js) | the OpenJS Foundation and the ESLint contributors | MIT | Linting the page's code (`src/ux/tauri/web/eslint.config.js`) |
| [typescript-eslint](https://github.com/typescript-eslint/typescript-eslint) | the typescript-eslint contributors | MIT | ESLint's rules for the page's TypeScript, which read its types |
| [Prettier](https://github.com/prettier/prettier) | James Long and the Prettier contributors | MIT | The layout of the page's code and style sheets (`src/ux/tauri/web/.prettierrc.json`) |
| [Lightning CSS](https://github.com/parcel-bundler/lightningcss) | Devon Govett and the Parcel contributors | MPL-2.0 | Vite's reading of the page's style sheets |
| [Tauri's command-line tool](https://github.com/tauri-apps/tauri) | the Tauri Programme within The Commons Conservancy | MIT or Apache-2.0 | Packaging the application as a Mac app (`make build-app`) |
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
| [VitePress](https://github.com/vuejs/vitepress) | Evan You | MIT | Building the documentation website from these pages (`make site`) |
| [Mermaid](https://github.com/mermaid-js/mermaid), with [vitepress-plugin-mermaid](https://github.com/emersonbottero/vitepress-plugin-mermaid) | the Mermaid contributors; the plugin by Emerson Bottero | MIT | Drawing the website's diagrams |

JetBrains Mono is a trademark of JetBrains s.r.o. Font Awesome is a trademark
of Fonticons, Inc.

## Research Consulted

These projects were read to check how sounds behave and to choose designs.
Those whose algorithms are used are in the table above.

| Project | License | What was read |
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

## Public Domain Music

The song wizard's music theory was measured from these collections of public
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

### Downloading the Corpus

Download the collections for study into `output/corpus/`. From the project
folder:

```
make fetch-corpus                # asks collection by collection, with each one's size and terms
make fetch-corpus OPTIONS="joplin thesession"   # only the named collections
```

Use the folder names in the table above. See [User Scripts](USER_SCRIPTS.md).

## Trademarks

Ableton and Ableton Live are trademarks of Ableton AG. Monomachine is a
trademark of Elektron Music Machines MAV AB. Cirklon is a trademark of
Sequentix. GarageBand is a trademark of Apple Inc. VST is a registered
trademark of Steinberg Media Technologies GmbH.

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
