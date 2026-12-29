# llamatron

llamatron composes and plays electronic music. Build songs from patterns,
scales and generators, arrange them in scenes, and edit them as they play.
Play through the built-in synths, MIDI hardware, a DAW, or FluidSynth. Export
a finished song as an Ableton Live set, MIDI files or WAV audio.

One file can have several songs, called a set. The songs share patterns,
scales, generators and grooves. Each song has its own tempo, scale,
groove, tracks, instruments, draws and scenes.

![Arrange, the grid of scenes and tracks, with the patterns listed at the
left](screenshots/arrange.png)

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
| [Getting Started](GETTING_STARTED.md) | Starting llamatron, the layout of the screen, the basic keys and clicks, opening and saving, and a first song. |

### Credits

| Page | What it covers |
| --- | --- |
| [Credits](CREDITS.md) | The open source work and the public domain music llamatron has benefitted from, with links and licenses. |

## Demo Songs

**[▶ See every demo song](DEMOS.md)**, with lengths and the features each
uses. To play one, open it with the Open button at the top, and press `Space`
on Arrange. The synth demos use the built-in synths, and the others use
FluidSynth.

| Page | What it covers |
| --- | --- |
| [About Demos](DEMOS.md) | Opening and playing the example sets, and the pages that describe them. |
| [Tutorial Demos](demos/TUTORIAL.md) | The learning demos, in the order to learn them. |
| [Blues](demos/BLUES.md) | The blues demo songs. |
| [Children's](demos/CHILDRENS.md) | The children's demo songs. |
| [Classical](demos/CLASSICAL.md) | The classical demo songs. |
| [Country](demos/COUNTRY.md) | The country demo songs. |
| [Electronic](demos/ELECTRONIC.md) | The electronic demo songs. |
| [Folk](demos/FOLK.md) | The folk demo songs. |
| [Gospel](demos/GOSPEL.md) | The gospel demo songs. |
| [Mashups](demos/MASHUPS.md) | Well-known tunes played by bands of another genre. |
| [Metal](demos/METAL.md) | The metal demo songs. |
| [Pop](demos/POP.md) | The pop demo songs. |
| [Ragtime](demos/RAGTIME.md) | The ragtime demo songs. |
| [Rock](demos/ROCK.md) | The rock demo songs. |
| [Soundtrack](demos/SOUNDTRACK.md) | The soundtrack demo songs. |
| [TV Theme](demos/TV_THEME.md) | The TV theme demo songs. |
| [Video Game](demos/VIDEO_GAME.md) | The video game demo songs. |

## Model

Press `F1`, or click the `?` button at the top, for the keys of the page
shown.

| Object | Where to find it | Page |
| --- | --- | --- |
| Sets and songs | The gear in Arrange's top left corner, and the song's name at the top | [Model](MODEL.md) |
| Where the sound comes out | The gear in Arrange's top left corner, on the Global tab | [Audio Output](MODEL.md#audio-output) |
| The arrangement | Arrange, the page llamatron opens on | [Arrange](ARRANGE.md) |
| Patterns | The sidebar's Patterns tag, `Ctrl+P` | [Patterns](PATTERNS.md) |
| Scenes | A scene's name on Arrange | [Scenes](SCENES.md) |
| Tracks | A track's name on Arrange | [Tracks](TRACKS.md) |
| Instruments | A track's Instrument page | [Instruments](INSTRUMENTS.md) |
| Clips | A clip on Arrange | [Clips](CLIPS.md) |
| Scales | The sidebar's Scales tag, `Ctrl+L` | [Scales](SCALES.md) |
| Draws | The sidebar's Draws tag, `Ctrl+D` | [Draws](DRAWS.md) |
| Grooves | The sidebar's Grooves tag, `Ctrl+R` | [Grooves](GROOVES.md) |
| Mixers | The sidebar's Mixers tag, `Ctrl+M` | [Mixers](MIXERS.md) |

## Generators

A generator changes how a clip plays without changing its pattern.

| What it covers | Page |
| --- | --- |
| Using generators | [Generators](GENERATORS.md) |
| Turning chords into a guitar, keyboard or band part | [Accompaniment](generators/ACCOMPANIMENT.md) |
| Playing a chord one note at a time | [Arpeggiator](generators/ARPEGGIATOR.md) |
| Moving a figure through chords, and voicing them | [Chords](generators/CHORDS.md) |
| Sharing a melody among tracks | [Hocket](generators/HOCKET.md) |
| Playing a part as a player in a band would | [Musician](generators/MUSICIAN.md) |
| Playing a tune in lines, with breaths, rises and falls | [Phrasing](generators/PHRASING.md) |
| Changing how many notes play, how loud and how long, over a section | [Shapes](generators/SHAPES.md) |
| Playing chosen steps early, late, short or sliding | [Timing](generators/TIMING.md) |

## Synthesizers

llamatron's built-in synthesizers.

| Page | What it covers |
| --- | --- |
| [Synthesizers](SYNTHS.md) | Choosing a synth, and what each tile of its page does. |
| [Mod Matrix](synths/MOD_MATRIX.md) | Connecting modulators, envelopes and controllers to settings. |

### Oscillators

| Page | What it covers |
| --- | --- |
| [Oscillators](synths/OSCILLATORS.md) | Every type of oscillators, voices and glide. |
| [Asheville](synths/oscillators/ASHEVILLE.md) | Three oscillators and a ladder filter. |
| [Basic](synths/oscillators/BASIC.md) | One plain oscillator. |
| [Drone](synths/oscillators/DRONE.md) | A held note that keeps moving by itself. |
| [Glitch Computer](synths/oscillators/GLITCH_COMPUTER.md) | Digital tones from patterns of bits. |
| [Glitch1](synths/oscillators/GLITCH1.md) | Six tones struck together or one after another, for kicks, toms, rolls and metal. |
| [Growl](synths/oscillators/GROWL.md) | Two raw analog oscillators that drive the filter hard. |
| [Guitar](synths/oscillators/GUITAR.md) | A clean electric guitar, each note on a string and a fret. |
| [MechaDrum](synths/oscillators/MECHADRUM.md) | A drum machine of eight drums, as one drum or a whole kit. |
| [Oh3](synths/oscillators/OH3.md) | An acid bass. |
| [Organ](synths/oscillators/ORGAN.md) | The tonewheel organ and its drawbars. |
| [Pocket](synths/oscillators/POCKET.md) | A 4-bit chip's pulse, drawn wave and noise. |
| [PowerCart](synths/oscillators/POWERCART.md) | An early home console's pulse, triangle and noise. |
| [SID](synths/oscillators/SID.md) | An 8-bit sound chip's voice. |
| [Speech](synths/oscillators/SPEECH.md) | Words said one line each time a pattern plays, or one word to a note, in a talking toy's voice. |
| [Stringy](synths/oscillators/STRINGY.md) | The 1970s divide-down string ensemble. |
| [Ultrasawrus](synths/oscillators/ULTRASAWRUS.md) | Up to 64 stacked saws in stereo. |

### Envelopes

| Page | What it covers |
| --- | --- |
| [Envelopes](synths/ENVELOPES.md) | How a note rises and falls, and every type of envelope. |
| [Acid Gate](synths/envelopes/ACID_GATE.md) | The envelope of an acid bass. |
| [AD](synths/envelopes/AD.md) | Attack and decay, for struck sounds. |
| [ADSR](synths/envelopes/ADSR.md) | Attack, decay, sustain and release. |
| [AR](synths/envelopes/AR.md) | Attack, sustain and release, for organs. |
| [Chip Fall](synths/envelopes/CHIP_FALL.md) | The volume envelope of an early home console. |
| [Chip Steps](synths/envelopes/CHIP_STEPS.md) | The volume envelope of a 4-bit chip. |
| [SID ADSR](synths/envelopes/SID_ADSR.md) | The ADSR of an 8-bit sound chip. |
| [Vactrol](synths/envelopes/VACTROL.md) | The light and sensor of a modular synth's low-pass gate. |

### Modulators

| Page | What it covers |
| --- | --- |
| [Modulators](synths/MODULATORS.md) | The Modulators tile and every type of modulator. |
| [LFO](synths/modulators/LFO.md) | Moves a setting up and down repeatedly. |
| [Snail](synths/modulators/SNAIL.md) | Moves a setting slowly and unpredictably. |

### Filters

| Page | What it covers |
| --- | --- |
| [Filters](synths/FILTERS.md) | Darker or brighter, and every type of filter. |
| [Diode](synths/filters/DIODE.md) | The squelchy filter of acid bass lines. |
| [Growl](synths/filters/GROWL.md) | An aggressive two-pole filter that tears loud notes. |
| [Ladder](synths/filters/LADDER.md) | The warm filter of classic monosynths. |
| [Multimode](synths/filters/MULTIMODE.md) | Low-pass, high-pass, band-pass or notch. |

### Amp

| Page | What it covers |
| --- | --- |
| [Amp](synths/AMP.md) | Loudness and its character, and every type of Amp. |
| [Clean](synths/amp/CLEAN.md) | No color. |
| [OTA](synths/amp/OTA.md) | The amp of polysynths and modular synths. |
| [Transistor](synths/amp/TRANSISTOR.md) | The amp of classic monosynths. |

### Effects

| Page | What it covers |
| --- | --- |
| [Effects](synths/EFFECTS.md) | The four FX tiles and every effect. |
| [Amplifier](synths/effects/AMPLIFIER.md) | A guitar amplifier with its speaker. |
| [Bitcrush](synths/effects/BITCRUSH.md) | Makes a sound lo-fi. |
| [Chorus](synths/effects/CHORUS.md) | Thickens a sound with copies whose delays sway. |
| [Cut Filter](synths/effects/CUT_FILTER.md) | Takes away rumble and treble. |
| [Drive](synths/effects/DRIVE.md) | Distorts the sound. |
| [MultiTap](synths/effects/MULTITAP.md) | A delay with four echoes. |
| [Program EQ](synths/effects/PROGRAM_EQ.md) | A passive program equalizer. |
| [Reverb 1](synths/effects/REVERB1.md) | Halls, rooms and plates with a dark tail. |
| [Reverb 2](synths/effects/REVERB2.md) | A dense, smooth room or plate. |
| [Rotary](synths/effects/ROTARY.md) | A rotating speaker cabinet. |
| [Shelf EQ](synths/effects/SHELF_EQ.md) | Lifts or cuts the bass and the treble. |
| [Tape](synths/effects/TAPE.md) | A reel-to-reel tape machine. |
| [Texture Space](synths/effects/TEXTURE_SPACE.md) | An enormous space that swells, shimmers and holds. |
| [Tilt EQ](synths/effects/TILT_EQ.md) | Tips the whole sound around a center. |
| [Wow & Flutter](synths/effects/WOW_FLUTTER.md) | Bends the pitch as an unsteady tape machine does. |

## File Operations

| Page | What it covers |
| --- | --- |
| [Importing](IMPORTING.md) | Importing a MIDI file as a new song. |
| [Exporting](EXPORTING.md) | Exporting Ableton Live sets, MIDI files and WAV audio. |

## MIDI & Performance

| Page | What it covers |
| --- | --- |
| [MIDI Output](MIDI_OUTPUT.md) | Playing a synthesizer or Ableton Live from a Mac, and what to do when nothing sounds. |
| [Hardware Synths](HARDWARE_SYNTHS.md) | Setting up a hardware synth as a device, and playing it through effects and into WAV exports with an audio input. |
| [MIDI Input](MIDI_INPUT.md) | Step recording into patterns from a MIDI keyboard, and trying instruments from its keys. |
| [Playing Live](PLAYING_LIVE.md) | Launching scenes and clips, and editing as a song plays. |

## Advanced

| Page | What it covers |
| --- | --- |
| [User Scripts](USER_SCRIPTS.md) | The `make` commands for installing, exporting every demo, recording and the website, and their options. |
| [Recording](RECORDING.md) | Making videos of a set playing. |
| [Architecture](../development/developer_docs/ARCHITECTURE.md) | How the code is organized, how the sound engine works, and how to change it. |

## Trademarks

Ableton and Ableton Live are trademarks of Ableton AG. Elektron and
Monomachine are trademarks of Elektron Music Machines MAV AB. Sequentix and
Cirklon are trademarks of Sequentix Music Systems Ltd. SINE is a trademark of
Schwarzer & Mantik GmbH. Omnisphere and Keyscape are trademarks of
Spectrasonics, Inc. Softube is a trademark of Softube AB. Kontakt is a
trademark of Native Instruments. DUNE is a trademark of Synapse Audio. Seventh
Heaven and Cinematic Rooms are trademarks of LiquidSonics. Apple and macOS are
trademarks of Apple Inc., registered in the U.S. and other countries. YouTube
is a trademark of Google LLC. GitHub is a trademark of GitHub, Inc. Linux is
the registered trademark of Linus Torvalds in the U.S. and other countries.
All other trademarks are the property of their respective owners. llamatron is
an independent project, not affiliated with, sponsored by or endorsed by any
of these companies; their names are used only to describe compatibility,
inspiration and comparison.
