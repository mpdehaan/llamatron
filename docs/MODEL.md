# Model

A set is one file that can hold several songs. The songs share patterns,
scales, generators, chains and grooves. This page covers the settings of the
set and of each song.

## File/Global Page

Press `F` on the main screen for the set's title, notes and defaults.

![The File/Global page](screenshots/file.svg)

**General**

| Setting | What it does |
| --- | --- |
| Title, Author | The set's name, and who wrote it. `Bksp` clears either. |
| Description, Notes | A one-line description, and longer notes. See [Description and Notes](#description-and-notes). |
| Protected | Prevents the file from being saved over. The demos are protected. Saving one offers an unprotected copy instead. It is off by default for a new set. |
| Octave labels | How octaves are numbered on screen. See [Octave Numbering](#octave-numbering). |
| Visualizer | The visualizer that Arrange shows first. A song can choose its own. |
| Hide Visualizers | Visualizers that Arrange skips. `ENTER` opens a list, `Space` picks each one, and `ENTER` accepts. |

**Defaults**

| Setting | What it does |
| --- | --- |
| Follow action | What happens after a clip plays live, unless the clip sets its own. The choices are "With Scene", "Next" and "Off". Exports ignore it. |
| Drum octave | The octave a new drum note goes in. |
| Octave | The octave a new note goes in. |
| Step size | How long a step is, from 1/64 to a whole note. Change it for one pattern with `R` (Reconfigure) in the pattern editor. |

Move down from the last setting to reach the buttons **New**, **Open**,
**Save** and **Save As**. See
[Opening and Saving](GETTING_STARTED.md#opening-and-saving). The page also
shows where the set is saved and where the current song exports.

### Description and Notes

The Description is one line, such as `The Wellerman`. Press `ENTER` to type
it. The Notes can be any length. Press `ENTER` on Notes to open them.

### Notes Page

Type to add text. `ENTER` starts a new line and `Bksp` erases. Press `Tab` to
reach the Save and CANCEL buttons, and `Tab` again to return to the text.
CANCEL or `ESC` discards what was typed.

After that, the page shows the notes for reading. Up and Down scroll, `E`
edits, `Bksp` clears all the notes after asking, and `ESC` goes back. The
notes of a protected set cannot be edited until Protected is turned off.

### Octave Numbering

By default, octaves are numbered as in Live, where middle C is C3 and octaves
run from -2 to 8. The other choice numbers them from 0, where middle C is C5.
Change it with Octave labels on the File/Global page. It changes only what is
shown.

## Songs Page

Press `S` on the main screen. `●` marks the current song, which Draws and
Arrange edit and `Ctrl+X` exports.

![The Songs page](screenshots/songs.svg)

| Key | What it does |
| --- | --- |
| `Space` | Makes the song current |
| `ENTER` | Makes it current and opens its settings |
| `A` | Adds a song named `song-1` and makes it current. `N` renames it. |
| `N` | Renames it |
| `C` | Copies it, with its tracks, scenes and draws. A copy of `verse` is named `verse-2`. |
| `M` | Moves it. `↑↓` carry it and `ENTER` drops it. |
| `S` | Sorts the list by name |
| `Bksp` | Deletes it, after asking. A set needs at least one song. |

### Song Page

Press `ENTER` on a song, or on the top left corner of Arrange. The settings
that change the music stand in the left column, and Genre and Subgenre,
which describe it, in the right.

![The Song page](screenshots/song.svg)

| Setting | What it does |
| --- | --- |
| Name | The song's name. `ENTER` renames it. |
| Tempo | Beats per minute, from 10 to 999. A scene can set its own. |
| Time signature | The beats in a bar, 4/4 by default. `[` and `]` step through common ones, and `ENTER` types another, such as 7/8. It sets where bars fall on screen, in live launches and in exports, and does not move any notes. A pattern can set its own with `R` (Reconfigure). |
| Entry size | How long a note placed on the piano roll is. By default it is `(one step)`. A pattern can set its own. |
| Scale | The song's scale. A scene or a clip can use another. Patterns that use degrees need a scale to play. `Bksp` sets none. |
| Groove | The groove every clip plays with, unless its scene or track sets another. The default, `none`, plays straight. |
| Genre, Subgenre | What kind of music the song is. [About Demos](DEMOS.md) groups the demos by genre. |
| Live response | When an edit is heard during playback. "next bar" is the default, "clip restart" waits for each clip to start again, and "ASAP" is immediate. |
| Visualizer | The visualizer that Arrange shows first for this song. |
| Default Preview Instrument | The track whose sound Listen uses for a pattern that no track plays. By default it is `(Basic)`, which uses the Basic oscillators, a MechaDrum kick or a MechaDrum kit, by the pattern's kind. A pattern needs a track of its kind here. |
| Export | Exports this song, as `Ctrl+X` does. |

## File/Globals

Sets are saved as YAML, a text format that works well with version control.
The files in `examples/` show every part of it. Any setting can be left out of
a file, and its default is used.
