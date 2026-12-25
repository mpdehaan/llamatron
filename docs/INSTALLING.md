# Installing

llamatron is an application for a Mac or for Linux, built from its source and
started from a terminal. Most demos play through FluidSynth, a free
synthesizer that is installed separately. The synth demos and the built-in
synths need nothing else.

## What Each System Supports

| Feature | Mac | Linux |
| --- | --- | --- |
| Built-in synths, FluidSynth, MIDI devices, every export | Yes | Yes |
| [VST3 synths](INSTRUMENTS.md#plugin-instruments) on a track, the Plugin (VST3) Engine | Yes | No: the Engine field does not offer Plugin (VST3) |

## Requirements

- git
- Rust, which the setup offers to install
- Node.js, whose `npm` installs the packages the application's screen is
  built from

## Installation

Clone the repository and run the setup script from the project folder:

```
git clone https://github.com/mpdehaan/llamatron.git
cd llamatron
sh setup.sh
```

The script checks for `make`, Rust and the screen's packages, and offers to
install whichever is missing. It installs nothing without a yes. It then
builds llamatron. See
[Building llamatron](BUILDING_THE_BACKEND.md) if the build stops with a
message.

Run llamatron from the project folder:

```
./llamatron.sh
```

After a `git pull`, run `make build` before starting llamatron again.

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
