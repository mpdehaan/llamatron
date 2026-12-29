# Installing

llamatron is an application for a Mac or for Linux, built from its source and
started from a terminal. Most demos play through FluidSynth, a free
synthesizer that is installed separately. The synth demos and the built-in
synths need nothing else.

## What Each System Supports

| Feature | Mac | Linux |
| --- | --- | --- |
| Built-in synths and FluidSynth | Yes | Yes |
| Exporting WAV and MIDI files | Yes | Yes |
| [MIDI devices](MIDI_OUTPUT.md), [MIDI keyboards](MIDI_INPUT.md) and [audio inputs](HARDWARE_SYNTHS.md) | Yes | No |
| [VST3 synths](INSTRUMENTS.md#plugin-instruments) and effects | Yes | No |
| [Recording a video](RECORDING.md) | Yes | No |

## Requirements

- git
- Rust, which the setup installs
- Node.js, whose `npm` installs the packages the application's screen is
  built from, and which the setup installs with
  [Homebrew](https://brew.sh)

## Installation

Clone the repository and run the setup script from the project folder:

```
git clone https://github.com/mpdehaan/llamatron.git
cd llamatron
sh setup.sh
```

The script checks for Apple's command line tools on a Mac, `make`, jq, Node.js,
Rust and the tools that check a change to llamatron's code, and installs
whichever is missing, asking nothing. Apple's own installer opens a window that
asks you to confirm. When it has finished, run `sh setup.sh` again. The script
then builds llamatron. See [Building llamatron](BUILDING_THE_BACKEND.md) if the
build stops with a message.

On Linux, `make`, jq and Node.js are installed with
[Homebrew](https://brew.sh). Without Homebrew, install them with your system's
packages first, such as `sudo apt install make jq nodejs npm`.

Run llamatron from the project folder:

```
./llamatron.sh
```

After a `git pull`, run `make build` before starting llamatron again. `make`
alone lists every command.

To install Rust before running the setup, use rustup, the Rust project's own
installer. It needs no password:

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Open a new terminal afterward, then run `sh setup.sh`.

## FluidSynth (Optional)

FluidSynth plays General MIDI sounds, so most demos can be heard with no
other synthesizer, DAW or MIDI setup. Skip it when every track will use the
built-in synths or MIDI instruments.

On a Mac, install it from the project folder:

```
make install-fluidsynth
```

To check that it works, open a demo:

```
./llamatron.sh examples/learning/02_pachelbel.yml
```

llamatron opens on Arrange. Press `Space`, or click Play at the top.

[FluidSynth](FLUIDSYNTH.md) describes what the script installs and what to do
when nothing sounds.

[Getting Started](GETTING_STARTED.md) comes next.
