# User Scripts

Run these from the project folder. Options can be in any order.

## Installing

### `setup.sh`

Installs what llamatron needs and builds it, asking before each install. Run it
once after cloning ([Installing](INSTALLING.md)).

```
sh setup.sh
```

### `build.sh`

Builds llamatron. Run it after cloning or updating ([Building
llamatron](BUILDING_THE_BACKEND.md)).

```
make build
```

### Cleaning

Removes what the builds and the tools make and can make again: the build
folder, the tools' caches and compiled files. The build folder grows with
every build until it is cleaned. Files in `output/` stay. The next build
starts from nothing and takes a few minutes longer.

```
make clean
```

### `install_fluidsynth.sh`

Installs FluidSynth and its sounds, asking first. See
[FluidSynth](FLUIDSYNTH.md).

```
sh user_scripts/install_fluidsynth.sh
```

Set `SOUNDFONT_DIR` to download the sounds to another folder. llamatron looks
for them in `~/soundfonts`.

### `install_blackhole.sh`

Installs BlackHole 2ch for recording videos, asking first. See
[Recording](INSTALLING_RECORDING.md).

```
sh user_scripts/install_blackhole.sh
```

## Documentation

### `launch_docs.sh`

Opens this guide in the browser from this computer, building it if needed.
`Ctrl+C` stops it.

```
sh user_scripts/launch_docs.sh
sh user_scripts/launch_docs.sh --port 8080 --no-browser
```

| Option | What it does |
| --- | --- |
| `--port PORT` | The port to use. The default is 4173. |
| `--no-browser` | Does not open the browser |

## Listening to the Demos

### `demos_to_midi.sh`

Exports demos as General MIDI files in `output/previews/`. With no set named,
it exports every demo.

```
sh user_scripts/demos_to_midi.sh
sh user_scripts/demos_to_midi.sh examples/learning/02_pachelbel.yml
```

### `demos_to_wavs.sh`

Turns demos into WAV files in `output/previews/`, through FluidSynth. With no
preview named, it makes every demo. The synth demos also use FluidSynth's
sounds here. To hear them on the built-in synths, export them with `--to wav`.

```
sh user_scripts/demos_to_wavs.sh
sh user_scripts/demos_to_wavs.sh output/previews/pachelbel.mid
```

### `demos_to_live_sets.sh`

Exports every demo as an Ableton Live set beside it, replacing earlier
exports.

```
sh user_scripts/demos_to_live_sets.sh
```

## The Corpus

### `fetch_corpus.sh`

Downloads public domain scores and tunes into `output/corpus/`, asking before
each category of collections. It needs `jq`, which `sh setup.sh` offers to
install. [Credits](CREDITS.md) lists the collections.

```
sh user_scripts/fetch_corpus.sh
sh user_scripts/fetch_corpus.sh joplin thesession
sh user_scripts/fetch_corpus.sh --all
```

| Option | What it does |
| --- | --- |
| `COLLECTION ...` | The collections to download, such as `joplin` |
| `--all` | Downloads every collection without asking |

## Recording Videos

Set up recording first ([Recording](INSTALLING_RECORDING.md), under
Installing). [Recording](RECORDING.md) describes making videos.

### `record.sh`

Records a video of a set playing.

```
sh user_scripts/record.sh examples/learning/01_hello_world.yml --sound own
sh user_scripts/record.sh examples/learning/01_hello_world.yml --sound own --visualizer plasma --go
sh user_scripts/record.sh examples/learning/01_hello_world.yml --sound own --interactive
sh user_scripts/record.sh my_set.yml --use-driver "My Synth" --track-assign 1,1,2 --max-seconds 60
```

| Option | What it does |
| --- | --- |
| `--sound SOUND` | `daw` plays through a DAW over MIDI, and is the default. `own` plays the set's own instruments. |
| `--interactive` | Performs the take by hand |
| `--visualizer MODE` | Records a visualizer: `lava_lamp`, `piano_roll`, `spectrum`, `plasma` or `cycle` |
| `--clips` | Records the clips without asking |
| `--detail` | Records the clips with Details View open |
| `--audio-device DEVICE` | The audio input to record |
| `--max-seconds SECONDS` | The longest the take can be |
| `--window-id ID` | The window to record |
| `--go` | Starts at once, without waiting for `ENTER` |
| `--use-driver PORT` | With `daw`, the MIDI port to use |
| `--track-assign-auto` | With `daw`, the first track on channel 1, the second on 2 and so on. This is the default. |
| `--track-assign CHANNELS` | With `daw`, a channel for each track, such as `1,1,2` |
| `--sound-output DEVICE` | With `own`, the audio output to play to |

### `record_all.sh`

Records every demo. It is coming back in a later version.
