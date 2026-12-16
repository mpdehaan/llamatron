# User Scripts

Run these from the project folder. `make` alone lists them. A command's
options go in `OPTIONS=`, in any order, and a set in `SET=`.

## Installing

### `setup.sh`

Installs what llamatron needs and builds it, asking before each install. Run it
once after cloning ([Installing](INSTALLING.md)).

```
sh setup.sh
```

### `make build`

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

### `make install-fluidsynth`

Installs FluidSynth and its sounds, asking first. See
[FluidSynth](FLUIDSYNTH.md).

```
make install-fluidsynth
```

Set `SOUNDFONT_DIR` to download the sounds to another folder. llamatron looks
for them in `~/soundfonts`.

### `make install-blackhole`

Installs BlackHole 2ch for recording videos, asking first. See
[Recording](INSTALLING_RECORDING.md).

```
make install-blackhole
```

## Documentation

### `make serve-docs`

Opens this guide in the browser from this computer, building it if needed.
`Ctrl+C` stops it.

```
make serve-docs
make serve-docs OPTIONS="--port 8080 --no-browser"
```

| Option | What it does |
| --- | --- |
| `--port PORT` | The port to use. The default is 4173. |
| `--no-browser` | Does not open the browser |

## Listening to the Demos

### `make demos-midi`

Exports demos as General MIDI files in `output/previews/`. (not available in
the application yet, porting in progress)

### `make demos-wav`

Turns demos into WAV files in `output/previews/`, through FluidSynth. (not
available in the application yet, porting in progress)

### `make demos-live`

Exports every demo as an Ableton Live set beside it. (not available in the
application yet, porting in progress)

## The Corpus

### `make fetch-corpus`

Downloads public domain scores and tunes into `output/corpus/`, asking before
each category of collections. It needs `jq`, which `sh setup.sh` offers to
install. [Credits](CREDITS.md) lists the collections.

```
make fetch-corpus
make fetch-corpus OPTIONS="joplin thesession"
make fetch-corpus OPTIONS=--all
```

| Option | What it does |
| --- | --- |
| `COLLECTION ...` | The collections to download, such as `joplin` |
| `--all` | Downloads every collection without asking |

## Recording Videos

Set up recording first ([Recording](INSTALLING_RECORDING.md), under
Installing). [Recording](RECORDING.md) describes making videos.

### `make record`

Records a video of a set playing. (not available in the application yet,
porting in progress)
