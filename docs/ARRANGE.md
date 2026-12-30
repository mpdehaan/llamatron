# Arrange

Build the song on Arrange. Tracks are columns and scenes are rows. Each cell
can hold a clip, which plays a pattern. Scenes play from top to bottom.

![The Arrange page, showing the clip grid of a song](screenshots/arrange.png)

[Tracks](TRACKS.md), [Scenes](SCENES.md) and [Clips](CLIPS.md) describe the
settings of each. [Playing Live](PLAYING_LIVE.md) describes playing the song.

## Grid Layout

llamatron opens on Arrange, and the llama's button, or `Ctrl+A`, comes back to
it from any page. Move the cursor with the arrows, or click a place to put
the cursor there. The place the cursor is on is lighter, with a heavy outline. A
scene or a clip that plays is lighter too, with a white glow around it, and so
is the top left corner while the song plays.

The top left corner is the song's. It has a play button, the song's name and
tempo, and eighth notes, which open the song's page. Each track's header is at
the top of its column. It shows the track's light, its name, its instrument's
name and a symbol of its kind, and opens the Track page
([Track Page](TRACKS.md#track-page)). A track's header has a heavy bottom edge,
and a scene's a heavy right edge.
Each scene's row starts with its play button, its number, its name and how
long it lasts. A scene whose clips all loop shows how long its longest clip lasts
played once ([Scene Length](SCENES.md#scene-length)). While a scene plays, this
time counts down to 0:00, and a scene that loops counts down again from its
length.

Melodic tracks come first, then drum tracks, and each group ends in a `+`
column that adds a track of its kind. A line parts the drum tracks from the
melodic tracks. A drum track is either a drum voice
track, which plays one drum, or a drum kit track, which plays a whole kit. A
track's kind is chosen when it is made, and cannot be changed. A track plays
only [patterns of its kind](PATTERNS.md#pattern-kinds). The row after the last
scene adds a scene.

A clip shows its play button, the name of its pattern, its
[marks](#clip-marks) and a picture of the pattern, so that you can tell clips
apart without opening them. The picture of a melodic pattern shows its notes,
higher notes higher up and longer notes longer. The picture of a drum pattern
shows a box for each step, dark where a drum is struck and taller where it is
struck harder, with a row for each drum.
A picture shows a pattern's first four bars at most. A clip of several patterns
shows its first one's. An empty cell is a dashed box, with a `+` while the
cursor is on it.

## Lights

The play button of the song, a scene or a clip shows whether it plays.

| Play button | Meaning |
| --- | --- |
| Dark triangle | Stopped |
| Green square | Playing |
| Green square, with `↻` on the scene or the clip | Looping, after `L` |
| Green triangle, blinking | Waiting to start |
| Amber square, blinking | Waiting to stop |

A track's light shows whether the track is heard.

| Light | Meaning |
| --- | --- |
| Green | A note of the track sounds |
| Dark | Nothing sounds |
| Red ban sign | The track is muted |
| Blue | The track is soloed |

A bright outline lights the playing scene's name and each playing clip until
they stop. A glowing line sweeps across the playing scene's name from left to
right, showing how far through it the music is, as on the piano roll. On each
playing clip, the line sweeps across the picture once for each time the clip
plays. A clip that repeats 2 to 16 times shows a box for each repeat under its
picture, filled as that repeat starts.

## Adding Tracks and Scenes

Each `+` column runs down every row, and Right from any scene's row reaches
it. Press `ENTER` on the `+` column after the melodic tracks to add a melodic
track. Press `ENTER` on the `+` column after the drum tracks to add a drum
track, and choose Drum voice or Drum kit. Press `I` on a track's name to add
a track of its group after it.

Press `ENTER` on the row after the last scene to add a scene at the end.
Press `I` on a scene's row to add a scene after it.

By default, a new melodic track uses the Synth engine with the Basic
oscillators. A new drum track uses the Synth engine with MechaDrum, the drum
machine. MechaDrum is set to a kick drum on a drum voice track, and to a kit of
twelve drums on a drum kit track. Change the sound on the track's
[Instrument page](INSTRUMENTS.md).

Copying a track also copies its instrument settings. At most 15 unmuted
melodic tracks can play through FluidSynth. Pasting a copy past that opens
the dialog FluidSynth Limit Reached, and nothing is pasted.

A song needs at least one scene, so the last scene cannot be deleted.

## Keys

| Where | Key | What it does |
| --- | --- | --- |
| The top left corner, a track's name | `Space` | Plays the song from the first scene, or stops it |
| A scene's name | `Space` | Plays the song from this scene, or stops it |
| A clip | `Space` | Plays this clip once on its own, or stops it |
| A scene's name | `L` | Loops every clip of the scene together until stopped |
| A clip | `L` | Loops this clip on its own until stopped |
| The top left corner | `L` | Loops the song, starting over each time it ends |
| Anywhere, while something plays | `L` | Stops it. Press `L` again to loop what the cursor is on. |
| The top left corner | `ENTER` | Opens the song's page, whose Song Settings tab has the tempo |
| A track's name | `ENTER` | Opens the Track page |
| A `+` column | `ENTER` or `Ctrl+N` | Adds a track there |
| A track's name | `I` or `Ctrl+N` | Adds a track after it |
| The top left corner | `N` | Renames the song |
| A track's name | `N` | Renames the track |
| A track's name | `Ctrl+C` | Copies the track and its clips |
| A track's name | `Ctrl+X` | Cuts the track. `Ctrl+V` on another track of its kind pastes it. |
| A track's name | `Bksp` | Deletes the track. If it has clips, or if clips grab from it, a dialog asks first and says how many. |
| A track's column | `M` | Mutes or unmutes the track |
| A track's column | `S` | Solos the track, in playback and in exports, or ends its solo |
| A scene's name | `ENTER` | Opens the Scene page |
| A scene's row | `I` | Adds a scene after it |
| A scene's name, a clip | `Ctrl+N` | Adds a scene after it, as `I` does |
| A scene's name | `N` | Renames the scene |
| A scene's name | `Ctrl+C` | Copies the scene and its clips |
| A scene's name | `Ctrl+X` | Cuts the scene. `Ctrl+V` on another scene's name pastes it. |
| A scene's name | `Bksp` | Deletes the scene. If it has clips, a dialog asks first and says how many. |
| The row after the scenes | `ENTER` or `Ctrl+N` | Adds a scene at the end |
| An empty cell | `ENTER` or `Ctrl+N` | Adds a clip of a pattern chosen from a list, or of a new blank pattern, which then opens |
| A clip | `ENTER` | Opens the clip page |
| A clip | `N` | Renames this clip alone. With an empty name it shows the name of its pattern again. |
| A clip | `J` | Opens the clip's pattern. When the clip plays several, opens the clip page. |
| A clip | `Ctrl+C` | Copies the clip. `Ctrl+V` on another cell pastes it there. |
| A clip | `Ctrl+X` | Cuts the clip. `Ctrl+V` on another cell moves it there. |
| A clip | `Bksp` | Deletes the clip |
| A clip, a scene's or a track's name, the corner | `F` | Gives the clip, the scene's clips, the track's clips or every clip its own pattern ([Fracture](#fracture)) |

## Mouse

| Where | Click | What it does |
| --- | --- | --- |
| Anything | Click | Puts the cursor there |
| An empty cell where the cursor is | Click | Adds a clip, as `ENTER` does |
| A clip, a track's or a scene's name, the corner | Double click | Opens its page, as `ENTER` does |
| A scene's or a clip's play button | Click | Plays it, as `Space` does there, or stops it while it plays |
| The play button in the corner | Click | Plays the song from the first scene, or stops it while it plays |
| The eighth notes in the corner | Click | Opens the song's page |
| A scene's name | Drag onto another scene | Moves the scene to that place |
| A track's name | Drag onto another track of its kind | Moves the track to that place |
| A clip | Drag onto an empty cell of a track of its kind | Moves the clip there |
| A pattern in the sidebar | Drag onto a cell | Puts a clip of the pattern in an empty cell, or has the cell's clip play it |
| A pattern in the sidebar | Drag onto a `+` column's cell | Adds a track of the pattern's kind there, its clip in that scene playing the pattern |
| A pattern in the sidebar | Drag onto the row under the `+` that adds a scene | Adds a scene, its clip under the column playing the pattern; under a `+` column, a track too |
| A scale in the sidebar | Drag onto a clip, a scene or the corner | Sets the Scale of what it lands on |
| A groove in the sidebar | Drag onto a scene, a track or the corner | Sets the Groove of what it lands on |

While a drag moves, a block as large as the item follows the pointer: a scene's
or a track's name or a clip as Arrange shows it, and a pattern, a scale or a
groove as a clip with its name. The place the item came from is drawn dashed and
dim. A heavy bar between two scenes or two tracks shows where a moved scene or
track would land. A heavy outline shows the place a clip, a pattern, a scale or a
groove would be dropped on.
Where the item cannot land, nothing is drawn and the pointer shows it cannot.
`ESC` puts the item back.

## Clip Marks

A clip's marks are together at the top right of its cell.

| Mark | Meaning |
| --- | --- |
| `×3` | Repeats 3 times. While it plays, the repeats left. |
| `∞` | Loops |
| `~` | Morphs to another pattern |
| `g` | Grabs notes from another track |

## Fracture

Clips that share a pattern all change when it is edited. Fracture gives clips
patterns of their own, so that each can be edited separately. The song sounds
the same afterward.

Press `F` where the cursor stands to choose the clips:

| Cursor on | Clips given their own patterns |
| --- | --- |
| A clip | That clip |
| A scene's name | Every clip of the scene |
| A track's name | Every clip of the track |
| The corner | Every clip of the song |

Fracture acts at once on one clip and asks first for a scene, a track or the
song. The question is "Uniqueify patterns in indicated clips (3)?", where the
number counts the clips that would play copies. A message at the foot of the page
then says how many patterns were copied. `Ctrl+Z` undoes it.

Every clip outside the ones chosen keeps the pattern it plays, and each chosen
clip that shares a pattern with one of them plays a numbered copy. Where chosen
clips share a pattern that no other clip plays, the first keeps it and the
others play copies. Clips are counted from the top scene down. A pattern
`bass` used by three clips of a track becomes `bass`, `bass-2` and `bass-3`
when `F` is pressed on the track's name.

## Details View

The details view, which shows each cell's generators and changed settings on
Arrange, is not built yet.

## Scene View

Scene View, which shows all of a scene's notes on one piano roll, is not built
yet.
