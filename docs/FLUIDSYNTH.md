# FluidSynth

FluidSynth is a free software synthesizer. llamatron uses it to play a set
with no other synthesizer, no DAW and no MIDI setup: every demo plays through
FluidSynth as it comes, and the WAV export renders through FluidSynth. This
page covers installing FluidSynth, how the tracker uses it, and what to do
when nothing sounds.

## When to Use FluidSynth

FluidSynth plays General MIDI sounds, one basic sound for each of 128
instruments, enough to compose with and to share a song as audio. For other
sounds, play the tracks on llamatron's [built-in synths](SYNTHS.md), through
other synthesizers or a DAW ([MIDI Setup](MIDI_SETUP.md)), or export a Live
set and give each track an instrument there. A set can mix them, some tracks
through FluidSynth, others on the built-in synths and others through MIDI
ports.

## Installation

On a Mac, from the project folder:

```
sh user_scripts/install_fluidsynth.sh
```

The script needs Homebrew, the Mac's package manager, and offers to install it
if it isn't there, installing nothing without a yes. It then installs
FluidSynth with Homebrew and downloads the free GeneralUser GS SoundFont, the
sounds FluidSynth plays, into `~/soundfonts`. On an Apple Silicon Mac it uses
only the Apple Silicon Homebrew in `/opt/homebrew`, never an Intel copy in
`/usr/local`. Running it again does nothing that's already done.

## Tracker Integration

- **Instruments.** An instrument whose Engine is Sampled (FluidSynth) plays
  through FluidSynth; [Instruments](INSTRUMENTS.md) describes the setting, its
  automatic channels and its General MIDI sound. Every demo's instruments play
  this way.
- **Starting and stopping.** llamatron's [backend](BACKEND.md) plays
  FluidSynth itself, loading FluidSynth's library and the SoundFont as it
  starts, so that FluidSynth and the built-in synths share one sound stream
  and land together to the sample. Only the WAV export runs FluidSynth's own
  program.
- **Where the tracker looks.** For FluidSynth in `/opt/homebrew`, then
  `/usr/local`, then the folders on the PATH, and for the SoundFont in
  `~/soundfonts`, where the install script puts them.
- **Sound.** FluidSynth plays to the Mac's default audio output, at a level
  set so that the loudest demo peaks just below full scale.
- **When FluidSynth isn't installed.** Opening a set whose tracks play through
  FluidSynth says so in a dialog, and playing says to run the install script.
- **Turning FluidSynth off.** Starting llamatron with `NO_FLUIDSYNTH=1` turns
  it off, installed or not: nothing plays or exports through it, and playing a
  track through it says so.

```
NO_FLUIDSYNTH=1 ./llamatron.sh
```

## WAV Files

The WAV (FluidSynth) export renders a song's FluidSynth tracks to a WAV file
faster than real time ([Exporting](EXPORTING.md)), and
`sh user_scripts/demos_to_wavs.sh` turns every demo into WAV files the same
way ([User Scripts](USER_SCRIPTS.md#listening-to-the-demos)).
