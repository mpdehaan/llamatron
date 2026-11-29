# Installing

llamatron runs in a terminal on a Mac, and on Linux for everything but
FluidSynth's installer. This page covers installing llamatron and one
optional component, FluidSynth, which plays every demo but the synth demos;
they and the built-in synths need nothing installed. [Getting Started](GETTING_STARTED.md) comes next.

## Requirements

- git
- Python 3, which macOS and most Linux systems include, for the small tools
  beside llamatron
- Rust, which the setup offers to install
- A terminal at least 80 columns wide and 24 rows tall. llamatron draws with
  bold, dim, reverse video and box characters, so it suits any color scheme.

## Installation

Clone the repository and run the setup script from the project folder:

```
git clone https://github.com/mpdehaan/llamatron.git
cd llamatron
sh setup.sh
```

The script offers to install `make`, through Homebrew on a Mac or on Linux,
where it is missing, makes a small Python environment in the folder `.venv`
for the development tools, then builds llamatron with `make build`, which checks for
Rust and offers to install it first, installing nothing without a yes
([Building llamatron](BUILDING_THE_BACKEND.md)). After a `git pull`, run
`make build` again.

To install Rust before running the setup, use rustup, the Rust project's own
installer, which puts Rust in the home folder and needs no password:

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then open a new terminal, so that it finds `cargo`, and run `sh setup.sh`.

From the project folder, `./llamatron.sh` runs llamatron, the scripts in
`user_scripts/` run from there too, and `make` lists the everyday tasks of
working on llamatron.

## FluidSynth (Optional)

FluidSynth is a free software synthesizer. With it, every demo plays with no
other synthesizer, no DAW and no MIDI setup. Install it to hear every demo at
once; skip it where everything plays on the built-in synths or through other
instruments. On a Mac, from the project folder:

```
sh user_scripts/install_fluidsynth.sh
```

[FluidSynth](FLUIDSYNTH.md) describes what the script installs, how the
tracker uses FluidSynth, and when to use other instruments instead. To check
that it works, open a demo and play it:

```
./llamatron.sh examples/learning/02_pachelbel.yml
```

Press `A` for Arrange, move to the top left corner with the arrows, where
`▶ song` shows, and press `Space`.
