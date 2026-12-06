# Song Wizard

The song wizard makes a whole song from a genre and a subgenre. The result is
an ordinary song, and every note can be edited on Arrange and in the pattern
editor.

Press `W` on the main screen to open the wizard. Nothing changes in the set
until Apply, and one undo removes the whole song.

## Wizard Layout

The wizard has three tabs: Genre, Composition and Apply. Press `PgUp` and
`PgDn` to change tabs. Every setting is filled in by default, so a song can be
applied without changing anything.

| Key | What it does |
| --- | --- |
| Up, Down | Moves between the settings of a column |
| Left, Right | Moves to the setting in the next column |
| `[`, `]` | Steps the setting under the cursor |
| `ENTER` | Opens a list of choices, types a number, or presses a button |
| `Bksp` | Gives a setting back to the subgenre |
| `N` | Renames the song |

## Genre

| Setting | What it does |
| --- | --- |
| Genre | The genre. Rock is the only genre so far. |
| Subgenre | The style within the genre. Arena rock is the only subgenre so far. |
| Scale | The scale the subgenre writes in |
| Key | The song's key |
| Tempo | The song's tempo, in beats a minute |
| Name | The new song's name |

By default, the subgenre chooses the key and the tempo, and the field shows
the value marked "(from subgenre)". Choose another key from the list, or step
the tempo with `[` and `]`, to set it for this song. Press `Bksp` to give the
value back to the subgenre. While the cursor is on Tempo, the bottom edge of
the box shows the subgenre's usual range of tempos.

By default, the song is named after its subgenre, such as "arena rock". Press
`N` or `ENTER` on Name to choose another name.

## Composition

The Composition tab lists the song's sections in order, each with its length
in bars. Press Another Take to write the whole song again, with new chords and
a new tune, from the same choices. A key or tempo left to the subgenre may
change with it.

## Apply

The Apply tab sums up the song: its name, genre, subgenre, key, tempo and its
sections in order. Press Apply to add the song to the set. The new song
becomes the current song, and Arrange opens on it.

The song has a muted CHORDS track that shows the chords, a tune, a guitar,
keys, a bass, and a drum kit split over several tracks. Each section is a
scene, marked with its kind of section.
