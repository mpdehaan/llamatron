# Exporting

Export a song as an Ableton Live set, as MIDI files, or as a WAV file, to
finish it in a DAW or to share it.

## Export Dialog

Click Export at the top, or press `Ctrl+X`. A list titled Export offers each
kind of export.
Choose one with the arrow keys and `ENTER`, or by clicking it, and then choose
the folder the files go to. `ESC` closes the list without exporting.

![The Export dialog over Arrange, listing each kind of export](screenshots/export_dialog.png)

The current song is exported into that folder, and a file of the same name
there is replaced. An Ableton Live set there may hold your own work, so a
dialog asks before replacing it, once for each Live set until llamatron is
closed. The message above the page then names the kind and the folder, such
as `exported Live set to /Users/me/exports`. The kinds are named `Live set`,
`stems`, `MIDI file`, `clips`, `General MIDI file` and `WAV file`. A song with
no track or no scene is not exported, and a dialog titled Cannot export says
why.

A WAV file takes a few seconds or more. A dialog titled Export WAV shows how
much of it is done, as a time, a gauge and a percentage. Press `ESC` or click
Cancel to cancel the export: no file is written, and an earlier file of that
name stays as it was. Cancelling also does what `Ctrl+T` does: it stops what
plays and silences stuck notes.

A song that plays a hardware synth through an audio input is recorded in real
time, and you hear it. See
[Hardware Synths](HARDWARE_SYNTHS.md#exporting-to-wav).

A song called `bar` in a set saved as `foo.yml` exports as:

| Kind | File | What it is for |
| --- | --- | --- |
| Ableton Live set | `foo_bar.als` | Finishing a song in Live. Each track is a MIDI track. Clips are in Session View, and the song is laid out in Arrangement View. |
| Stems, a file for each track | `foo_bar_stem_001-lead.mid` and so on | One MIDI file per track, each as long as the song. |
| Multitrack, one file | `foo_bar.mid` | One MIDI file with every track, for importing into a DAW. It has no General MIDI sounds. |
| Clips, a file for each clip | `foo_bar_clip_s_002-chorus-t_001-lead.mid` and so on | One MIDI file per clip, for dragging into a project. |
| General MIDI, one file with sounds | `foo_bar_gm.mid` | One file for any program or device that plays General MIDI, such as MuseScore, GarageBand, most DAWs or a phone. It includes each instrument's General MIDI sound and Pan, with drums on channel 10. |
| WAV | `foo_bar.wav` | The song as audio. If tracks play through FluidSynth and it is not installed, nothing is exported, and a dialog says how many tracks need it. Tracks on MIDI devices with no [audio input](HARDWARE_SYNTHS.md) are silent, and a song that plays only on those is not exported. A mix [so loud that the output is silenced](SYNTHS.md#how-the-sound-is-made) is not exported either: turn it down first. A built-in synth plays at most 64 notes at once, and a song's built-in synths 512 together, notes still ringing included: where a song needs more, nothing is exported, and a dialog says how many notes would be missing. Shorten the synth's Release first. Sound still ringing at the song's end, such as a reverb's tail, plays on for at most ten seconds, fading slowly to nothing, and the file ends where it falls silent. |

A space, `/`, `\` or `*` in a name is written as `_` in the file's name, so a
song called `verse a/b` exports as `foo_verse_a_b.als`.

In Live, add an instrument to each track to hear it. Live sets are made for
Ableton Live 12.3 and later. Save a Live project under another name before
working on it, so that a later export does not replace it.

## Export Contents

An export plays every scene once, from the top, with all generators and
grooves. Random choices are made again for every export. The built-in synths'
small variations, such as where each oscillator starts a note and how it
drifts, also come out differently each time, as they do each time a song
plays, so two WAV exports of a song never sound exactly alike.

| In an export | What happens |
| --- | --- |
| Muted tracks | Left out of MIDI and WAV, and switched off in a Live set |
| Follow action, Launch together, Live response | Ignored |
| An empty scene | Four beats of silence |
| Time signature | Included |
| Keyswitches | Included for tracks on a MIDI device or a VST3 plugin, except in General MIDI. In WAV, a plugin track's plugin plays them. A built-in synth's tracks include none. |
| [Tempo ramps](SCENES.md#tempo-ramps) | Included. In a Live set, they work in Arrangement View only. |
| A track on a [plugin](INSTRUMENTS.md#plugin-instruments) | In WAV, its sound, through its effects and submixer, in time with the other tracks. In MIDI, its notes. A song with one cannot be exported as a Live set, muted or not: the export is refused with "Songs with VST plugins cannot be exported to Live Sets at this time". Change the track to another Engine to export the Live set. |
| A [plugin effect](synths/EFFECTS.md#plugin-vst3) in an effect slot | In WAV, its sound, in its place among the effects, in time with the other tracks. A MIDI file and a Live set have the notes only, as with every effect. |

In Live's Session View, each scene launches at its first tempo. To hear tempo
ramps while launching scenes, play the song from llamatron into Live over MIDI
([MIDI Output](MIDI_OUTPUT.md)).

## Command-Line Export

`--to` exports every song of a set without opening llamatron. Each song's
files are named as in the Export dialog, and a line says where each went, such
as `wrote midi output for song (tie) to examples/learning/08_tie_tie.mid`. By
default the files go beside the set and the kind is a Live set. Name another
kind after `--to`:

| Kind | In the Export dialog |
| --- | --- |
| `ableton` | Ableton Live set |
| `stems` | Stems, a file for each track |
| `midi` | Multitrack, one file |
| `cliptree` | Clips, a file for each clip |
| `gm` | General MIDI, one file with sounds |
| `wav` | WAV |

```
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to midi
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to wav --out exports
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to ableton --replace
```

| Option | What it does |
| --- | --- |
| `--to KIND` | Exports every song of the set as that kind |
| `--out FOLDER` | Writes the files into that folder, making it if needed |
| `--replace` | Writes over an earlier export. Without it, llamatron stops before writing anything when a song's export is already there. |

In a terminal, a WAV export shows how much of each song is done as a
percentage, such as `writing wav output for song (tie): 39%`. `Ctrl+C` cancels
it: the song being written leaves no file, stuck notes are silenced, and the
songs already written stay.

`--sound-output`, which chooses where llamatron plays for one run
([Starting llamatron](GETTING_STARTED.md#starting-llamatron)), is refused
beside `--to`.

## Batch Export Scripts

| Command | What it does |
| --- | --- |
| `make demos-live` | Exports every demo as a Live set beside it, replacing earlier exports |
| `make demos-midi` | Exports every demo as General MIDI, into `output/previews/` |
| `make demos-wav` | Turns every demo into a WAV file through FluidSynth, into `output/previews/` |

[User Scripts](USER_SCRIPTS.md#listening-to-the-demos) gives their options.
