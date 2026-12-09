# llamatron

llamatron is a tracker for the terminal. Build songs from patterns, scales and
generators, arrange them in scenes, and edit them as they play. Play through
the built-in synths, MIDI hardware, a DAW, or FluidSynth. Export a finished song
as an Ableton Live set, MIDI files or WAV audio.

One file can have several songs, called a set. The songs share patterns,
scales, generators, chains and grooves. Each song has its own tempo, scale,
groove, tracks, instruments, draws and scenes.

## Intro

### Why llamatron

| Page | What it covers |
| --- | --- |
| [Why llamatron](WHY_LLAMATRON.md) | What llamatron takes from Ableton Live, the Cirklon and the Monomachine, and where it goes its own way. |

### Installing

| Page | What it covers |
| --- | --- |
| [Installing](INSTALLING.md) | Installing llamatron, and why and when to install FluidSynth. |
| [FluidSynth](FLUIDSYNTH.md) | Installing the software synthesizer that plays General MIDI sounds. |
| [Recording](INSTALLING_RECORDING.md) | Setting up a Mac to record videos. |
| [Building llamatron](BUILDING_THE_BACKEND.md) | Building llamatron from its source. |

### Getting Started

| Page | What it covers |
| --- | --- |
| [Getting Started](GETTING_STARTED.md) | Starting llamatron, the layout of every screen, the basic keys, opening and saving, and a first song. |
| [Hotkeys](HOTKEYS.md) | Every key: the keys that work on every page, lists, settings pages and dialogs. |

### Credits

| Page | What it covers |
| --- | --- |
| [Credits](CREDITS.md) | The open source work and the public domain music llamatron has benefitted from, with links and licenses, and how to download the corpus. |

## Demo Songs

**[▶ See every demo song](DEMOS.md)**, with videos, lengths and the features
each uses. To play one, open it, press `A` for Arrange, move to the top left
corner and press `Space`. The synth demos use the built-in synths, and the
others use FluidSynth.

[![The Density demo, edm_density.yml, on
YouTube](https://img.youtube.com/vi/68vSj5sSW3c/hqdefault.jpg)](https://www.youtube.com/watch?v=68vSj5sSW3c)

| Page | What it covers |
| --- | --- |
| [About Demos](DEMOS.md) | Opening and playing the example sets, and the pages that describe them. |
| [Tutorial Demos](demos/TUTORIAL.md) | The learning demos, in the order to learn them. |
| [Blues](demos/BLUES.md) | The blues demo songs. |
| [Children's](demos/CHILDRENS.md) | The children's demo songs. |
| [Classical](demos/CLASSICAL.md) | The classical demo songs. |
| [Country](demos/COUNTRY.md) | The country demo songs. |
| [Electronic](demos/ELECTRONIC.md) | The electronic demo songs. |
| [Exercise](demos/EXERCISE.md) | The exercise demo songs. |
| [Folk](demos/FOLK.md) | The folk demo songs. |
| [Gospel](demos/GOSPEL.md) | The gospel demo songs. |
| [Metal](demos/METAL.md) | The metal demo songs. |
| [Pop](demos/POP.md) | The pop demo songs. |
| [Ragtime](demos/RAGTIME.md) | The ragtime demo songs. |
| [Rock](demos/ROCK.md) | The rock demo songs. |
| [Soundtrack](demos/SOUNDTRACK.md) | The soundtrack demo songs. |
| [TV Theme](demos/TV_THEME.md) | The TV theme demo songs. |
| [Video Game](demos/VIDEO_GAME.md) | The video game demo songs. |

## Demos (Synth)

The demo songs played wholly on llamatron's built-in synths.

| Page | What it covers |
| --- | --- |
| [Synth](demos/SYNTH.md) | The demo songs on the built-in synths. |

## Mashup Demos

| Page | What it covers |
| --- | --- |
| [Blues](demos/BLUES_MASHUP.md) | Well-known tunes played by blues bands. |
| [Electronic](demos/ELECTRONIC_MASHUP.md) | Well-known tunes played by electronic bands. |
| [Funk](demos/FUNK_MASHUP.md) | Well-known tunes played by funk bands. |
| [Jazz](demos/JAZZ_MASHUP.md) | Well-known tunes played by jazz bands. |
| [Metal](demos/METAL_MASHUP.md) | Well-known tunes played by metal bands. |
| [Rock](demos/ROCK_MASHUP.md) | Well-known tunes played by rock bands. |
| [World](demos/WORLD_MASHUP.md) | Well-known tunes played by world bands. |

## Model

Press `F1` on any page of the tracker for its keys.

| Object | Key on the main screen | Page |
| --- | --- | --- |
| Sets and songs | `F`, `S` | [Model](MODEL.md) |
| Patterns | `P` | [Patterns](PATTERNS.md) |
| Scenes | `A`, then a scene's name | [Scenes](SCENES.md) |
| Tracks | `A`, then a track's name | [Tracks](TRACKS.md) |
| Instruments | `A`, then a track's name, then `I` | [Instruments](INSTRUMENTS.md) |
| Mixers | `M` | [Mixers](MIXERS.md) |
| The arrangement | `A` | [Arrange](ARRANGE.md) |
| Clips | `A`, then a clip | [Clips](CLIPS.md) |
| Scales | `Z` | [Scales](SCALES.md) |
| Draws | `D` | [Draws](DRAWS.md) |
| Grooves | `V` | [Grooves](GROOVES.md) |

## Generators

A generator changes how a clip plays without changing its pattern.

| What it covers | Page |
| --- | --- |
| Using generators | [Generators](GENERATORS.md) |
| Turning chords into a guitar, keyboard or band part | [Accompaniment](generators/ACCOMPANIMENT.md) |
| Playing a chord one note at a time | [Arpeggiator](generators/ARPEGGIATOR.md) |
| Using several generators in order | [Chain](generators/CHAIN.md) |
| Moving a figure through chords, and voicing them | [Chords](generators/CHORDS.md) |
| One slow change over a whole song | [Drift](generators/DRIFT.md) |
| Sharing a melody among tracks | [Hocket](generators/HOCKET.md) |
| Playing a part as a player in a band would | [Musician](generators/MUSICIAN.md) |
| Playing a tune in lines, with breaths, rises and falls | [Phrasing](generators/PHRASING.md) |
| Changing how many notes play, how loud and how long, over a section | [Shapes](generators/SHAPES.md) |
| Playing chosen steps early, late, short or sliding | [Timing](generators/TIMING.md) |

## Synthesizers

llamatron's built-in synthesizers.

| Page | What it covers |
| --- | --- |
| [Synthesizers](SYNTHS.md) | Choosing a synth, and what each tab does. |
| [Mod Matrix](synths/MOD_MATRIX.md) | Connecting modulators, envelopes and controllers to settings. |

### Oscillators

| Page | What it covers |
| --- | --- |
| [Oscillators](synths/OSCILLATORS.md) | Every type of oscillators, voices and glide. |
| [Basic](synths/oscillators/BASIC.md) | One plain oscillator. |
| [Oh3](synths/oscillators/OH3.md) | An acid bass. |
| [Asheville](synths/oscillators/ASHEVILLE.md) | Three oscillators and a ladder filter. |
| [Ultrasawrus](synths/oscillators/ULTRASAWRUS.md) | Up to 64 stacked saws in stereo. |
| [SID](synths/oscillators/SID.md) | An 8-bit sound chip's voice. |
| [Pocket](synths/oscillators/POCKET.md) | A 4-bit chip's pulse, drawn wave and noise. |
| [PowerCart](synths/oscillators/POWERCART.md) | An early home console's pulse, triangle and noise. |
| [Glitch Computer](synths/oscillators/GLITCH_COMPUTER.md) | Digital tones from patterns of bits. |
| [MechaDrum](synths/oscillators/MECHADRUM.md) | A drum machine of eight drums, as one drum or a whole kit. |
| [Glitch1](synths/oscillators/GLITCH1.md) | Six tones struck together, for kicks, toms and metal. |

### Envelopes

| Page | What it covers |
| --- | --- |
| [Envelopes](synths/ENVELOPES.md) | How a note rises and falls, and every type of envelope. |
| [ADSR](synths/envelopes/ADSR.md) | Attack, decay, sustain and release. |
| [AR](synths/envelopes/AR.md) | Attack and release, for struck sounds. |
| [ASR](synths/envelopes/ASR.md) | Attack, sustain and release, for organs. |
| [SID ADSR](synths/envelopes/SID_ADSR.md) | The ADSR of an 8-bit sound chip. |
| [Vactrol](synths/envelopes/VACTROL.md) | The light and sensor of a low-pass gate. |
| [Acid Gate](synths/envelopes/ACID_GATE.md) | The envelope of an acid bass. |
| [Chip Steps](synths/envelopes/CHIP_STEPS.md) | The volume envelope of a 4-bit chip. |
| [Chip Fall](synths/envelopes/CHIP_FALL.md) | The volume envelope of an early home console. |

### Modulators

| Page | What it covers |
| --- | --- |
| [Modulators](synths/MODULATORS.md) | The Modulators tab and every type of modulator. |
| [LFO](synths/modulators/LFO.md) | Moves a setting up and down repeatedly. |
| [Snail](synths/modulators/SNAIL.md) | Moves a setting slowly and unpredictably. |

### Filters

| Page | What it covers |
| --- | --- |
| [Filters](synths/FILTERS.md) | Darker or brighter, and every type of filter. |
| [Ladder](synths/filters/LADDER.md) | The warm filter of classic monosynths. |
| [Multimode](synths/filters/MULTIMODE.md) | Low-pass, high-pass, band-pass or notch. |
| [Diode](synths/filters/DIODE.md) | The squelchy filter of acid bass lines. |
| [Low-pass Gate](synths/filters/LOW_PASS_GATE.md) | A filter and an amp in one. |

### Amp

| Page | What it covers |
| --- | --- |
| [Amp](synths/AMP.md) | Loudness and its character, and every type of Amp. |
| [Clean](synths/amp/CLEAN.md) | No color. |
| [Transistor](synths/amp/TRANSISTOR.md) | The amp of classic monosynths. |
| [OTA](synths/amp/OTA.md) | The amp of polysynths and modular synths. |
| [Low-pass Gate](synths/amp/LOW_PASS_GATE.md) | Closes and darkens the sound together. |

### Effects

| Page | What it covers |
| --- | --- |
| [Effects](synths/EFFECTS.md) | The FX tab and every effect. |
| [Drive](synths/effects/DRIVE.md) | Distorts the sound. |
| [Bitcrush](synths/effects/BITCRUSH.md) | Makes a sound lo-fi. |
| [Cut Filter](synths/effects/CUT_FILTER.md) | Takes away rumble and treble. |
| [Tilt EQ](synths/effects/TILT_EQ.md) | Tips the whole sound around a center. |
| [Shelf EQ](synths/effects/SHELF_EQ.md) | Lifts or cuts the bass and the treble. |
| [Program EQ](synths/effects/PROGRAM_EQ.md) | A passive program equalizer. |
| [MultiTap](synths/effects/MULTITAP.md) | A delay with four echoes. |
| [Reverb 1](synths/effects/REVERB1.md) | Halls, rooms and plates with a dark tail. |
| [Reverb 2](synths/effects/REVERB2.md) | A dense, smooth room or plate. |
| [Rotary](synths/effects/ROTARY.md) | A rotating speaker cabinet. |
| [Tape](synths/effects/TAPE.md) | A reel-to-reel tape machine. |
| [Wow & Flutter](synths/effects/WOW_FLUTTER.md) | Bends the pitch as an unsteady tape machine does. |

## File Operations

| Page | What it covers |
| --- | --- |
| [Importing](IMPORTING.md) | Importing a MIDI file as a new song. |
| [Exporting](EXPORTING.md) | Exporting Ableton Live sets, MIDI files and WAV audio. |

## MIDI & Performance

| Page | What it covers |
| --- | --- |
| [MIDI Setup](MIDI_SETUP.md) | Playing a synthesizer or Ableton Live from a Mac, and what to do when nothing sounds. |
| [Playing Live](PLAYING_LIVE.md) | Launching scenes and clips, and editing as a song plays. |
| [Visualizers](VISUALIZERS.md) | Moving pictures that follow the music. |

## Advanced

| Page | What it covers |
| --- | --- |
| [User Scripts](USER_SCRIPTS.md) | The scripts in `user_scripts/` and their options. |
| [Recording](RECORDING.md) | Making videos of a set playing. |
| [Architecture](../development/developer_docs/ARCHITECTURE.md) | How the code is organized. |
| [Backend](BACKEND.md) | How the sound engine works, and how to change it. |

[![llamatron's visualizers, on
YouTube](https://img.youtube.com/vi/yt9NffJ1HF4/hqdefault.jpg)](https://www.youtube.com/watch?v=yt9NffJ1HF4)

## Trademarks

Ableton and Ableton Live are trademarks of Ableton AG. Elektron and
Monomachine are trademarks of Elektron Music Machines MAV AB. Sequentix and
Cirklon are trademarks of Sequentix Music Systems Ltd. Apple and macOS are
trademarks of Apple Inc., registered in the U.S. and other countries. YouTube
is a trademark of Google LLC. GitHub is a trademark of GitHub, Inc. Linux is
the registered trademark of Linus Torvalds in the U.S. and other countries.
All other trademarks are the property of their respective owners. llamatron is
an independent project, not affiliated with, sponsored by or endorsed by any
of these companies; their names are used only to describe compatibility and
inspiration.
