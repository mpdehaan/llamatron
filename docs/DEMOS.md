# About Demos

The demo songs show what llamatron can do, and are starting points for new
songs. They are in `examples/`.

| Folder | What it contains |
| --- | --- |
| `learning/` | Demos that each teach one feature, numbered in the order to learn them |
| `mashups/` | Well-known tunes played by bands of another genre |
| `by_genre/` | Every other song, by genre |
| `midi/` | MIDI files for trying the import |

## Opening a Demo

Press `Ctrl+O`, or click Open at the top, and choose a file in `examples/`.
A demo can also be opened from the command line:

```
./llamatron.sh examples/learning/11_sailor_arpeggiator.yml
```

llamatron opens on Arrange. Put the cursor on the top left corner and press
`Space`, or click Play at the top, to play.

The synth demos need nothing installed. The others use FluidSynth, which is
installed with `make install-fluidsynth`. FluidSynth's sounds are
basic, so try the built-in synths or other instruments on the tracks.

Each demo has notes that explain it. Click the gear at the top, and press
`ENTER` on Notes on the Set tab.

The demos are protected, so `Ctrl+S` offers to save a copy under another name.
Protected, on the Set tab, turns this off.

The videos may show older versions of the songs or of llamatron.

## Exporting a Demo to Live

Open the demo, click Export at the top and choose Ableton Live set. Open the
result in Live and add an instrument to each track. Launch the scenes from the
top. Exporting from the command line: (not available in the application yet,
porting in progress)

A track with SILENT in its name is muted. Other tracks grab notes from it.
Turn it on to hear it.

## Exporting Every Demo

Exporting every demo as General MIDI with `make demos-midi`, or as WAV files
with `make demos-wav`: (not available in the application yet, porting in
progress) See [User Scripts](USER_SCRIPTS.md#listening-to-the-demos).

## MIDI Files for Import

These public domain tunes are in `examples/midi/`:

- `entertainer.mid`: The Entertainer, from the Mutopia Project, with its
  LilyPond source `entertainer.ly`.
- `wellerman.mid`: The Wellerman, exported from a demo.
- `pachelbel_canon.mid`: Pachelbel's Canon, exported from a demo.

## Tune Sources

Every tune is in the public domain. Each demo's notes name its source.

| Tune | Source |
| --- | --- |
| Drunken Sailor, Simple Gifts, Ode to Joy, In the Hall of the Mountain King and Pachelbel's Canon | [flutetunes.com](https://www.flutetunes.com), with its tempos |
| The Wellerman | [The Session](https://thesession.org/tunes/20383) (setting 8). The tempo is an estimate. |
| Für Elise | Written from the well-known opening |
| The groove demo's shuffle | Written for llamatron |
| The Entertainer | The [Mutopia Project](https://www.mutopiaproject.org)'s typesetting of the 1902 edition, which its typesetter placed in the public domain, at its tempo of 72 |
