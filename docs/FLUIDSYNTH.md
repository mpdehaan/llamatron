# FluidSynth

FluidSynth is a free synthesizer that plays General MIDI sounds, one basic
sound for each of 128 instruments. Use it to hear most demos, to compose with
familiar sounds, or to share a song as audio with no other equipment.

For other sounds, use the [built-in synths](SYNTHS.md) or play tracks through
MIDI devices and DAWs ([MIDI Output](MIDI_OUTPUT.md)). One set can use all of
these on different tracks.

## Installation

On a Mac, from the project folder:

```
make install-fluidsynth
```

The script installs FluidSynth with Homebrew, the Mac's package manager, and
offers to install Homebrew if it is missing. It also downloads the free
GeneralUser GS SoundFont, the set of sounds FluidSynth plays, into
`~/soundfonts`. It installs nothing without a yes, and running it again is
harmless.

## Playing a Track Through FluidSynth

Set the Engine field on a track's Instrument page to Sampled
(FluidSynth), and choose a GM sound on the FLUIDSYNTH tile.
[Instruments](INSTRUMENTS.md) describes both settings.

FluidSynth plays through the same output as everything else. See
[Audio Output](MODEL.md#audio-output) to change it.

On Linux, install FluidSynth and a General MIDI SoundFont with the
distribution's package manager, such as `fluidsynth` and `fluid-soundfont-gm`
on Debian and Ubuntu.

## Where llamatron Finds FluidSynth

llamatron plays FluidSynth through its library, which it looks for each time
a song starts. It looks in this order:

1. The file that `LLAMATRON_FLUIDSYNTH_LIBRARY` names, if it is set. Nothing
   else is tried.
2. The copy inside the llamatron app, if the app has one.
3. The `lib` folder beside the folder that the `fluidsynth` program is in.
4. `/opt/homebrew/lib`, `/usr/local/lib`, `/usr/lib/x86_64-linux-gnu`,
   `/usr/lib/aarch64-linux-gnu`, `/usr/lib64` and `/usr/lib`.
5. Wherever the system finds the library by its name. On Linux that includes
   the folders in `LD_LIBRARY_PATH`, and on a Mac the folders in
   `DYLD_LIBRARY_PATH`.

Without the library or the SoundFont, tracks on FluidSynth cannot play, and
a WAV export with such tracks fails. A dialog says how many tracks need
FluidSynth when a set opens and when a WAV export fails.

The SoundFont is the one inside the llamatron app, if the app has one, and
otherwise `~/soundfonts/GeneralUser-GS.sf2`. Set
`LLAMATRON_SOUNDFONT` to use another, such as the one a Linux package installs:

```
LLAMATRON_SOUNDFONT=/usr/share/sounds/sf2/FluidR3_GM.sf2 ./llamatron.sh
```

## Turning FluidSynth Off

Start llamatron with `NO_FLUIDSYNTH=1` to play without FluidSynth, even when
it is installed:

```
NO_FLUIDSYNTH=1 ./llamatron.sh
```

## Problems

| What happens | What to do |
| --- | --- |
| A dialog says FluidSynth is not installed. | Run the install script above. |
| A message says `NO_FLUIDSYNTH=1` turns FluidSynth off. | Start llamatron without it. |
| FluidSynth is installed, but llamatron does not find it. | See [Where llamatron Finds FluidSynth](#where-llamatron-finds-fluidsynth). Set `LLAMATRON_FLUIDSYNTH_LIBRARY` to the library's file and `LLAMATRON_SOUNDFONT` to the SoundFont's file, or run the install script to put both in place. |
| The script installs a second Homebrew on an Apple Silicon Mac. | FluidSynth has to be an Apple Silicon build, so the script uses the Homebrew in `/opt/homebrew`. An Intel Homebrew in `/usr/local` is left alone. |

## WAV Files

The WAV export includes the tracks that play through FluidSynth, and is faster
than real time ([Exporting](EXPORTING.md)). To turn every demo into WAV files,
run `make demos-wav`
([User Scripts](USER_SCRIPTS.md#listening-to-the-demos)).
