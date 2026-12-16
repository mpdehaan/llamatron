# Exporting

Export a song as an Ableton Live set, as MIDI files, or as a WAV file, to
finish it in a DAW or to share it. (not available in the application yet,
porting in progress)

## Export Dialog

Click Export at the top. A list titled Export offers each kind of export.
Choose one with the arrow keys and `ENTER`, or by clicking it, and then choose
the folder the files go to. `ESC` closes the list without exporting.

A song called `bar` in a set saved as `foo.yml` exports as:

| Kind | File | What it is for |
| --- | --- | --- |
| Ableton Live set | `foo_bar.als` | Finishing a song in Live. Each track is a MIDI track. Clips are in Session View, and the song is laid out in Arrangement View. |
| Stems, a file for each track | `foo_bar_stem_001-lead.mid` and so on | One MIDI file per track, each as long as the song. |
| Multitrack, one file | `foo_bar.mid` | One MIDI file with every track, for importing into a DAW. It has no General MIDI sounds. |
| Clips, a file for each clip | `foo_bar_clip_s_002-chorus-t_001-lead.mid` and so on | One MIDI file per clip, for dragging into a project. |
| General MIDI, one file with sounds | `foo_bar_gm.mid` | One file for any program or device that plays General MIDI, such as MuseScore, GarageBand, most DAWs or a phone. It includes each instrument's General MIDI sound and Pan, with drums on channel 10. |
| WAV | `foo_bar.wav` | The song as audio. Tracks on FluidSynth are silent if FluidSynth is not installed. Sound still ringing at the song's end, such as a reverb's tail, plays on for at most ten seconds, fading slowly to nothing, and the file ends where it falls silent. |

In Live, add an instrument to each track to hear it. Live sets are made for
Ableton Live 12.3 and later. Save a Live project under another name before
working on it, so that a later export does not replace it.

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

## Command-Line Export

Exporting every song of a set without opening llamatron, with `--to`, `--out`
and `--replace`: (not available in the application yet, porting in progress)

## Batch Export Scripts

`make demos-live`, `make demos-midi` and `make demos-wav` export every demo as
a Live set, as General MIDI or as a WAV file. (not available in the
application yet, porting in progress)
