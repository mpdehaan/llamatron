# Installing

llamatron runs in a terminal on a Mac or on Linux. Most demos play through
FluidSynth, a free synthesizer that is installed separately. The synth demos
and the built-in synths need nothing else.

## Requirements

- git
- Python 3, which macOS and most Linux systems include
- Rust, which the setup offers to install
- A terminal at least 80 columns wide and 24 rows tall

llamatron works with any terminal color scheme.

## Installation

Clone the repository and run the setup script from the project folder:

```
git clone https://github.com/mpdehaan/llamatron.git
cd llamatron
sh setup.sh
```

The script checks for `make` and Rust, and offers to install whichever is
missing. It installs nothing without a yes. It then builds llamatron. See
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
sh user_scripts/install_fluidsynth.sh
```

To check that it works, open a demo:

```
./llamatron.sh examples/learning/02_pachelbel.yml
```

Press `A` for Arrange. Move to the top left corner with the arrows, where
`▶ song` shows, and press `Space`.

[FluidSynth](FLUIDSYNTH.md) describes what the script installs and what to do
when nothing sounds.

[Getting Started](GETTING_STARTED.md) comes next.
