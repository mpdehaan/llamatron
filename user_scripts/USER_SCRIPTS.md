# User Scripts

Every script in this folder, what it is for, and how to run it. Run them from
the project's top folder with `sh`, as shown. Each has a `make` command that
runs it, and `make` alone lists them all. Each script also says what it
does in its own `# What it does:` line. The scripts for developing llamatron
are in `development/scripts/`, and `make -f Makefile.dev` lists the commands
that run them.

| To | Run |
| --- | --- |
| Set up llamatron | `setup.sh`, `make build`, `install_fluidsynth.sh`, `install_blackhole.sh` |
| Read the documentation | `launch_docs.sh` |
| Hear the demos | `demos_to_wavs.sh` |
| Take the demos elsewhere | `demos_to_midi.sh`, `demos_to_live_sets.sh` |
| Record a video | `record.sh` |

## Setting Up

### `setup.sh`

Installs what llamatron needs, asking nothing, then builds llamatron with
`make build`. Run it once, before anything else.

```
sh setup.sh
```

### `make build`

Builds llamatron, which `./llamatron.sh` opens. Run it after updating. Where
something it needs is missing, it says to run `sh setup.sh`.

```
make build
```

### `install_fluidsynth.sh`

Installs FluidSynth and the free GeneralUser GS SoundFont on a Mac, offering
Homebrew first, so that every example plays with no synthesizer of your own.
It installs nothing without a yes.

```
sh user_scripts/install_fluidsynth.sh
```

### `install_blackhole.sh`

Installs BlackHole 2ch, the loopback audio device the recorder records the
sound from. Needed only for recording videos.

```
sh user_scripts/install_blackhole.sh
```

## Documentation

### `launch_docs.sh`

Serves the documentation website, already built, on this computer and opens it
in the browser. Ctrl+C stops it.

```
sh user_scripts/launch_docs.sh
sh user_scripts/launch_docs.sh --port 5000 --no-browser
```

## Hearing the Demos

### `demos_to_wavs.sh`

Turns every demo into a WAV file in `output/previews/`, in one go: it makes the
General MIDI previews first, plays each through FluidSynth (installing it the
first time), and evens out the loudness. Run it once, and again after the
demos change. It says how many files are done, and Ctrl+C cancels it, leaving
no part of a file.

```
sh user_scripts/demos_to_wavs.sh
sh user_scripts/demos_to_wavs.sh output/previews/entertainer.mid      # only the previews named, not made afresh
```

## Taking the Demos Elsewhere

### `demos_to_midi.sh`

Exports every demo as one General MIDI file in `output/previews/`, for any MIDI
player. `demos_to_wavs.sh` runs it for you.

```
sh user_scripts/demos_to_midi.sh
sh user_scripts/demos_to_midi.sh examples/by_genre/ragtime/entertainer.yml
```

### `demos_to_live_sets.sh`

Exports every demo as an Ableton Live set beside it, replacing earlier
exports.

```
sh user_scripts/demos_to_live_sets.sh
```

## Recording Videos

These need the setup `docs/INSTALLING_RECORDING.md` describes.
`docs/RECORDING.md` describes the takes.

### `record.sh`

Records a video of llamatron's window playing a set on Arrange. `--sound own`
plays the set's own instruments. llamatron opens on Arrange without the
startup animation, the song starts a second after the recorder does, and the
take ends as llamatron quits once the music has rung out. `--go` starts
without asking for ENTER first. With `--interactive` nothing plays until Space
is pressed on Arrange's corner, and stopping there, or leaving Arrange, ends
the take.

`--sound daw`, `--announce`, `--detail`, `--scroll-text` and `--window-id` are
not back yet. The script takes `--announce`, `--detail`, `--scroll-text` and
`--window-id` and records the take without them.

```
sh user_scripts/record.sh examples/learning/01_hello_world.yml --sound own
sh user_scripts/record.sh examples/learning/01_hello_world.yml --sound own --go
sh user_scripts/record.sh examples/learning/01_hello_world.yml --sound own --interactive
```
