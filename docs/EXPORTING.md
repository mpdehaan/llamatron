# Exporting

Exporting is how a song leaves llamatron, and there are two reasons to do it.
A WAV export is the finished song as sound, ready to listen to anywhere or to
send to someone. A MIDI export is the song as notes, for going
on working in a digital audio workstation (DAW): every note that llamatron
would play, with the generators and grooves already worked out, arrives there
on its own track, to be given other instruments, recorded over and
mixed.

## Export Dialog

Click Export in the top bar, or press `Ctrl+E`, choose a kind of export, and
then a folder or a file name. It is the current song that is exported.

![The Export dialog](screenshots/export_dialog.png)

There are three kinds of MIDI export, because programs differ in what they
want. As an example, a song called `bar` in a set saved as `foo.yml` exports
as:

| Kind | File | What it is for |
| --- | --- | --- |
| Stems, a file for each track | `foo_bar_stem_001-lead.mid` and so on | One MIDI file for each track, each as long as the song, to load into a DAW track by track |
| Multitrack, one file | `foo_bar.mid` | One MIDI file with every track, for a DAW |
| General MIDI, one file with sounds | `foo_bar_gm.mid` | One file for any program or device that plays General MIDI, such as MuseScore, GarageBand or a phone. It has each instrument's General MIDI sound and Pan, with drums on channel 10. |
| WAV | `foo_bar.wav` | The song as audio |

## Export Contents

An export is the song played straight through: every scene once, from the top,
each for its own repeats, with all generators and grooves. Whatever was done by
hand while playing live has no part in it. A few things are treated in ways
that may not be expected:

| In an export | What happens |
| --- | --- |
| Muted tracks | Left out |
| Follow action, Launch together, Live response | Ignored |
| An empty scene | Four beats of silence |
| A scene whose clips all loop | Refused, since it never ends. The dialog names the scene. |
| Time signature, tempo [fades](SCENES.md#fades) | Included |
| Volume fades and effects | In WAV only |
| Keyswitches | In the MIDI of tracks on a MIDI device or a VST3 plugin, but not in General MIDI |
| A track on a [plugin](INSTRUMENTS.md#plugin-instruments) | In WAV, its sound. In MIDI, its notes. |

> [!NOTE]
> Random choices are made again for every export, and the built-in synths
> vary a little each time they play. Two exports of a song are never exactly
> alike.

## WAV Exports

A WAV export is the song as it sounds in llamatron, with its synths, its
effects and its mix. It is worked out faster than the song plays, so it
usually takes only a few seconds, and it does not stop dead at the last note:
sound that is still ringing there, such as a reverb's tail, is included, for
up to ten seconds.

What a WAV file can contain depends on where each track's sound comes from:

- Tracks that play through FluidSynth need it installed. If it is not, nothing
  is exported, and llamatron says how many tracks need it.
- A track on a MIDI device is silent, since llamatron never hears it, unless
  the device has an [audio input](HARDWARE_SYNTHS.md#exporting-to-wav). A song
  with such a device is recorded as it plays, so its export takes as long as
  the song.
- A mix [so loud that the output is silenced](SYNTHS.md#how-the-sound-is-made)
  is not exported. Turn it down first.

## Command-Line Export

A whole set can be exported from a terminal without opening llamatron, which
is useful for exporting many songs at once or from a script. `--to` exports
every song of the set, as WAV unless another kind is named, into the folder
of the set.

```
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to midi
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to wav --out exports
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to stems --replace
```

| Option | What it does |
| --- | --- |
| `--to KIND` | Exports every song of the set as `stems`, `midi`, `gm` or `wav` |
| `--out FOLDER` | Writes the files into that folder, making it if needed |
| `--replace` | Writes over an earlier export. Without it, llamatron stops before writing anything when a song's export is already there. |

`Ctrl+C` cancels. The song being written leaves no file, and the songs already
written are not deleted.

## Batch Export Scripts

| Command | What it does |
| --- | --- |
| `make demos-midi` | Exports every demo as General MIDI, into `output/previews/` |
| `make demos-wav` | Turns every demo into a WAV file through FluidSynth, into `output/previews/` |

[User Scripts](USER_SCRIPTS.md#listening-to-the-demos) gives their options.
