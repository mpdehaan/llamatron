# Scales

Melodic patterns are written in scale degrees, and a scale says which notes
they play. Change a song's scale to move the whole song to another key or
mode.

## Choosing a Scale

Choose the song's scale on the Song page. A scene can use another on its page,
and a clip can use another on its page. The clip's is used first, then the
scene's, then the song's.

By default, a new set has one scale, `scale-1`, which is C major. Change it on
the Scale page.

## Scales Page

Press `Z` on the main screen.

![The Scales page](screenshots/scales.svg)

| Key | What it does |
| --- | --- |
| `A` | Adds a C major scale and opens it |
| `ENTER` | Opens the scale |
| `N` | Renames it |
| `C` | Copies it |
| `M` | Moves it. `↑↓` carry it and `ENTER` drops it. |
| `S` | Sorts the scales by name |
| `Bksp` | Deletes it, once nothing uses it |

## Scale Page

![A scale's page](screenshots/scale.svg)

| Setting | What it does |
| --- | --- |
| Name | Renames the scale, with `ENTER` |
| Root | The note the scale starts on. `[` and `]` step through the notes, and `ENTER` opens a keyboard. |
| Kind | Major, minor, a mode or a world scale. `[` and `]` step through the kinds, and `ENTER` opens a list. |

A scale named after its notes, such as `C_major`, is renamed when Root or Kind
changes. Any other name stays the same.

## Scale Keyboard

The keyboard under the settings shows three octaves, each starting at C. The
notes of the scale show as `███` in the middle octave only. The root is in
brackets, once, in the middle octave. F major shows as follows.

```
      ░░░ ░░░     ░░░ ░░░ ░░░     ░░░ ░░░     ░░░ ░░░ ███     ░░░ ░░░     ░░░ ░░░ ░░░
    ░░░ ░░░ ░░░ ░░░ ░░░ ░░░ ░░░ ███ ███ ███ ███ ███ ███ ░░░ ░░░ ░░░ ░░░ ░░░ ░░░ ░░░ ░░░
     C   D   E   F   G   A   B   C   D   E  [F]  G   A   B   C   D   E   F   G   A   B
```

## Root Picker

Left and Right move along the keys. Up and Down switch between a sharp and its
flat. A scale with a flat root is spelled with flats.

```
 C   C#   D   D#   E   F   F#   G   G#   A   A#   B
     Db       Eb           Gb       Ab       Bb
```

## Kind Picker

Move with the arrows, and change page with `Tab` and `Shift+Tab`. The line at
the bottom shows the notes of the kind under the cursor.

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
