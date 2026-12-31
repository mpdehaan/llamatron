# Scales

Melodic patterns are written in scale degrees, and a scale says which notes
they play. Change a song's scale to move the whole song to another key or
mode.

## Choosing a Scale

Choose the song's scale on the [Song Settings](MODEL.md#song-settings) tab. A scene can use
another on its page, and a clip can use another on its page. The clip's is
used first, then the scene's, then the song's. Dragging a scale from the
sidebar onto a clip, a scene or Arrange's top left corner, which is the song's,
also sets its Scale.

By default, a new set has one scale, `scale-1`, which is C major. Change it on
the scale's page.

## Scales List

Click Scales in the top bar, or press `Ctrl+L`, to list the set's scales.

| Key | What it does |
| --- | --- |
| `ENTER` | Opens the scale. A click opens it also. |
| `Ctrl+N`, or the Add button under the list | Adds a C major scale and opens it |
| `N` | Renames it |
| `Ctrl+C` | Copies it |
| `Bksp` | Deletes it at once. A scale in use is refused, and the dialog lists its uses. |

The Copy button under a scale's page, or `Ctrl+C` there, copies the scale
shown.

## Scale Page

![A scale's page](screenshots/scale.png)

| Setting | What it does |
| --- | --- |
| Name | Renames the scale, with `ENTER` |
| Root | The note the scale starts on. `[` and `]` step through the notes, and `ENTER` opens a list. |
| Kind | Major, minor, a mode or a world scale. `[` and `]` step through the kinds, and `ENTER` opens a list. |

A scale named after its notes, such as `C_major`, is renamed when Root or Kind
changes. Any other name stays the same.

Under the settings, the page names the scale's notes, such as
`G major: G A B C D E F#`, and how many songs use it. `L`, or Play at the
top, plays the scale once on the way up.

## Scale Keyboard

The keyboard under the settings shows three octaves, each starting at C. The
notes of the scale are dark and go up from the root, which is in the middle
octave and has its name underlined. In G Major, the dark keys are G A B C D E
F#. A window too narrow for three octaves shows two, with the root in the
first.

A scale with a flat root is spelled with flats.

## Kinds

**Common**

| Group | Kinds |
| --- | --- |
| Modes | major, ionian, dorian, phrygian, lydian, mixolydian, minor, aeolian, natural minor, locrian |
| Minor & major | harmonic minor, melodic minor, harmonic major |
| Symmetric | chromatic, whole tone, whole half dim, half whole dim, augmented |
| Pentatonic & blues | major pentatonic, minor pentatonic, blues, major blues, egyptian |

**Jazz & world**

| Group | Kinds |
| --- | --- |
| Melodic minor | melodic minor, dorian flat2, lydian augmented, lydian dom, mixolydian flat6, locrian natural2, altered |
| Jazz | bebop dom, bebop major, prometheus |
| Middle East & Europe | phrygian dom, double harmonic, hungarian minor, hungarian major, ukrainian dorian, persian, neapolitan minor, neapolitan major, enigmatic |
| East Asia | hirajoshi, in sen, iwato, kumoi, yo, ryukyu |
| India | todi, marwa, purvi |

Ionian is the same as major. Aeolian and natural minor are the same as minor.
Ryukyu is the Okinawan scale. The Indian ragas are in their twelve-note
versions. "dim" is diminished and "dom" is dominant.
