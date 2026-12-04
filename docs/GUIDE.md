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
| [Getting Started](GETTING_STARTED.md) | Starting llamatron, the layout of every screen, keyboard control, opening and saving, and a first song. |

### Concepts

| Page | What it covers |
| --- | --- |
| [Concepts](CONCEPTS.md) | Sound, chord progressions, shaping sections, randomness, hockets, performing, recording and exporting. |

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

## Objects

Press `F1` on any page of the tracker for its keys.

| Object | Key on the main screen | Page |
| --- | --- | --- |
| Sets and songs | `F`, `S` | [Object Model](OBJECT_MODEL.md) |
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
| Playing a chord one note at a time | [Arpeggiator](generators/ARPEGGIATOR.md) |
| Using several generators in order | [Chain](generators/CHAIN.md) |
| Moving a figure through chords, and voicing them | [Chords](generators/CHORDS.md) |
| One slow change over a whole song | [Drift](generators/DRIFT.md) |
| Playing chords and notes as a guitarist does | [Guitarify](generators/GUITARIFY.md) |
| Sharing a melody among tracks | [Hocket](generators/HOCKET.md) |
| Playing a part as a player in a band would | [Musician](generators/MUSICIAN.md) |
| Playing a tune in lines, with breaths, rises and falls | [Phrasing](generators/PHRASING.md) |
| Changing how many notes play, how loud and how long, over a section | [Shapes](generators/SHAPES.md) |
| Playing chosen steps early, late, short or sliding | [Timing](generators/TIMING.md) |

## Song Wizard

| Page | What it covers |
| --- | --- |
| [Song Wizard](WIZARD.md) | Making a whole song from a few choices. |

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

## Synths

llamatron's built-in synths.

| Page | What it covers |
| --- | --- |
| [Synths](SYNTHS.md) | Choosing a synth, and what each tab does. |
| [Oscillators](synths/OSCILLATORS.md) | The synths, voices and glide. |
| [Envelopes](synths/ENVELOPES.md) | How a note rises and falls. |
| [LFOs](synths/LFOS.md) | LFOs and slow random movement, on the Modulators tab. |
| [Filters](synths/FILTERS.md) | The filters and the low-pass gate. |
| [Amp](synths/AMP.md) | Loudness and its character. |
| [Effects](synths/EFFECTS.md) | Drive, Bitcrush, the equalizers, MultiTap, Reverb 1 and 2, Rotary, Tape, and Wow & Flutter. |
| [Mod Matrix](synths/MOD_MATRIX.md) | Connecting LFOs, envelopes and controllers to settings. |

### Standard Engines

#### Basic

| Page | What it covers |
| --- | --- |
| [Basic](synths/engines/BASIC.md) | One plain oscillator. |

#### Analog Mono

| Page | What it covers |
| --- | --- |
| [Oh3](synths/engines/OH3.md) | An acid bass. |
| [Asheville](synths/engines/ASHEVILLE.md) | Three oscillators and a ladder filter. |

#### Analog Poly

| Page | What it covers |
| --- | --- |
| [Ultrasawrus](synths/engines/ULTRASAWRUS.md) | Up to 64 stacked saws in stereo. |

#### Chip

| Page | What it covers |
| --- | --- |
| [SID](synths/engines/SID.md) | An 8-bit sound chip's voice. |
| [Pocket](synths/engines/POCKET.md) | A 4-bit chip's pulse, drawn wave and noise. |
| [PowerCart](synths/engines/POWERCART.md) | An early home console's pulse, triangle and noise. |

#### Noise and Glitch

| Page | What it covers |
| --- | --- |
| [Glitch Computer](synths/engines/GLITCH_COMPUTER.md) | Digital tones from patterns of bits. |
| [Glitch Saw](synths/engines/GLITCH_SAW.md) | Six saws, or other waves, for aggressive basses. |

### Drum Engines

#### Classic

| Page | What it covers |
| --- | --- |
| [MechaDrum](synths/engines/MECHADRUM.md) | A drum machine of eight drums, several of them in more than one version. |

#### Noise

| Page | What it covers |
| --- | --- |
| [Glitch1](synths/engines/GLITCH1.md) | Six tones struck together, for kicks, toms and metal. |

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
