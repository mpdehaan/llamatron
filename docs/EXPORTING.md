# Exporting

Export a song as an Ableton Live set, as MIDI files, or as a WAV file.

## Tracker Export

Press `Ctrl+X` on any page and choose what to export. `MIDI …` opens a list of
four kinds. A set that has not been saved is saved first. The status line
shows where the export went.

The files are written beside the set's file. A song called `bar` in
`songs/foo.yml` exports as:

| Kind | File | What it is for |
| --- | --- | --- |
| Ableton Live set | `songs/foo_bar.als` | Finishing a song in Live. Each track is a MIDI track. Clips are in Session View, and the song is laid out in Arrangement View. |
| MIDI (Stems) | `songs/foo_bar_stem_001-lead.mid` and so on | One file per track, each as long as the song. |
| MIDI (Multitrack) | `songs/foo_bar.mid` | One file with every track, for importing into a DAW. It has no General MIDI sounds. |
| MIDI (Clips) | `songs/foo_bar_clip_s_002-chorus-t_001-lead.mid` and so on | One file per clip, for dragging into a project. |
| MIDI (General MIDI) | `songs/foo_bar_gm.mid` | One file for MuseScore, GarageBand, a phone or any General MIDI player. It includes each instrument's GM sound and Pan, with drums on channel 10. |
| WAV | `songs/foo_bar.wav` | The song as audio. Tracks on FluidSynth are silent if FluidSynth is not installed, and a message says so first. Sound still ringing at the song's end, such as a reverb's tail, plays on for at most ten seconds, fading slowly to nothing, and the file ends where it falls silent. |

## Export Contents

An export plays every scene once, from the top, with all generators and
grooves. Random choices are made again for every export.

| In an export | What happens |
| --- | --- |
| Muted tracks | Left out of MIDI and WAV, and switched off in a Live set |
| Follow action, Launch together, Live response | Ignored |
| An empty scene | Four beats of silence |
| Time signature | Included |
| Keyswitches | Included, except in General MIDI and WAV |
| [Tempo ramps](SCENES.md#tempo-ramps) | Included. In a Live set, they work in Arrangement View only. |

In Live's Session View, each scene launches at its first tempo. To hear tempo
ramps while launching scenes, play the song from llamatron into Live over MIDI
([MIDI Setup](MIDI_SETUP.md)).

## File Locations

Exporting a Live set over an earlier one asks first, once per session, because
changes saved in Live would be lost. Save a Live project under another name
before working on it. MIDI and WAV exports replace earlier ones without
asking.

In Live, add an instrument to each track to hear it. Live sets are made for
Ableton Live 12.3 and later.

## Command-Line Export

`--to` exports every song in a set without opening llamatron. By default it
writes Live sets. Name another kind with `ableton`, `midi` (MIDI
(Multitrack)), `stems`, `cliptree` (MIDI (Clips)), `gm` (MIDI (General MIDI))
or `wav`:

```
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to midi
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to wav --out exports
./llamatron.sh examples/by_genre/electronic/minimal_techno.yml --to ableton --replace
./llamatron.sh examples/learning/04_scale.yml --to --song scale
```

| Option | What it does |
| --- | --- |
| `--song` | Exports only the song with that name |
| `--out` | Writes the files into that folder |
| `--replace` | Removes each song's earlier export first |
| `--template` | Builds the Live set from another Live set, such as one with other devices and routing |
| `--force` | Exports a set that holds values llamatron cannot use. Each is replaced with the nearest allowed value or the default, and listed. Generators of an unknown kind are removed and listed. The set file does not change. Without `--force`, such a set is refused. |

## Batch Export Scripts

| Script | What it does |
| --- | --- |
| `sh user_scripts/demos_to_live_sets.sh` | Exports every demo as a Live set beside it |
| `sh user_scripts/demos_to_midi.sh` | Exports every demo as General MIDI, into `output/previews/` |
| `sh user_scripts/demos_to_wavs.sh` | Exports every demo as a WAV file through FluidSynth |
