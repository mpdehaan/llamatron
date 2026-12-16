# Arrange

Build the song on Arrange. Tracks are columns and scenes are rows. Each cell
can hold a clip, which plays a pattern. Scenes play from top to bottom.

![The Arrange page, showing the clip grid of
minimal_techno](screenshots/arrange.svg)

[Tracks](TRACKS.md), [Scenes](SCENES.md) and [Clips](CLIPS.md) describe the
settings of each. [Playing Live](PLAYING_LIVE.md) describes playing the song.

## Grid Layout

Press `A` on the main screen. Move the double-lined box with the arrows.

Melodic tracks come first, then drum tracks, with a green double line between
them. A drum track is either a drum voice track, which plays one drum, or a
drum kit track, which plays a whole kit. A track's kind is chosen when it is made, and cannot
be changed. A track plays only
[patterns of its kind](PATTERNS.md#pattern-kinds).

An empty cell shows `+` when the box reaches it. The bar under a scene shows
its length against the longest scene. The bar under a clip shows its length
against the scene.

## Adding Tracks and Scenes

Press `ENTER` on the `+` after the melodic tracks to add a melodic track. Press
`ENTER` on the `+` after the drum tracks to add a drum track, and choose Drum
voice or Drum kit. A new song has one melodic track and no drum tracks.

Press `I` on a track's name to add a track of its group after it. Press `I` on a
scene's row to add a scene after it.

By default, a new melodic track uses the Synth engine with the Basic
oscillators. A new drum track uses the Synth engine with MechaDrum, the drum
machine. MechaDrum is set to a kick drum on a drum voice track, and to a kit of
twelve drums on a drum kit track. Change the sound on the Instrument side of
the [track page](TRACKS.md#track-page).

Copying a track also copies its instrument settings. At most 15 unmuted
melodic tracks can play through FluidSynth. Pasting a copy past that opens the
dialog FluidSynth Limit Reached, and nothing is pasted.

A song needs at least one scene, so the last scene cannot be deleted.

## Keys

| Where | Key | What it does |
| --- | --- | --- |
| The top left corner | `Space` | Plays the song from the top, or stops it |
| The top left corner | `ENTER` | Opens the song page, where the tempo is set |
| A scene's name | `Space` | Plays the song from this scene, or stops it |
| A clip | `Space` | Plays this clip, or stops its track |
| The top left corner | `L` | Loops the song: it starts again from the top each time it ends |
| A scene's name | `L` | Loops this scene's clips, each on its track |
| A clip | `L` | Loops this clip on its own |

`L` (Loop) first stops whatever plays, and only one thing loops at a time. It
is for trying changes, such as a mixer's or an instrument's settings, while
the music keeps playing. While something loops, `Space` anywhere plays as
usual from there. A loop is not saved, and it does not change a clip's or a
scene's own settings.
| A track's name | `ENTER` | Opens the track page |
| A `+` column | `ENTER` | Adds a track there |
| A track's name | `I` | Adds a track after it |
| A track's name | `C` | Copies the track and its clips |
| A track's name | `X` | Cuts the track. `V` on another track of its kind pastes it after that track, and `ESC` cancels. |
| A track's name | `Bksp` | Deletes the track and its clips |
| A track's column | `M` | Mutes or unmutes the track. A muted track shows a red ban sign before its name. |
| A track's column | `S` | Solos the track, in playback and in exports, or ends its solo. It shows a green `S`. |
| A scene's name | `ENTER` | Opens the Scene page |
| A scene's row | `I` | Adds a scene after it |
| A scene's name | `C` | Copies the scene and its clips |
| A scene's name | `X` | Cuts the scene. `V` on another scene's name pastes it after that scene, and `ESC` cancels. |
| A scene's name | `W` | Opens [Scene View](#scene-view) |
| A scene's name | `Bksp` | Deletes the scene and its clips |
| An empty cell | `ENTER` | Adds a clip of a pattern chosen from a list |
| An empty cell | `P` | Adds a clip of a pattern chosen from a list, or of a new pattern, and stays on Arrange |
| An empty cell | `B` | Makes a blank pattern, adds a clip of it and opens it |
| A clip | `ENTER` | Opens the clip page |
| A clip | `J` | Opens the clip's pattern. When the clip has several, choose one from a list. |
| A clip | `C` | Copies the clip. `V` on another cell pastes it there. |
| A clip | `X` | Cuts the clip. `V` on an empty cell moves it there, and `ESC` cancels. |
| A clip | `Bksp` | Deletes the clip |
| Anywhere | `D` | Shows or hides [details](#details-view) |
| A track's name, a scene's name or a clip | `Tab` | Picks a line of its [details](#details-view) |
| Anywhere | `F` | Gives every clip its own pattern ([Fracture](#fracture)) |

Copying a track or a scene asks whether the copy plays the same patterns or
copies of them.

## Clip Marks

A clip's marks stand together at the right edge of its cell.

| Mark | Meaning |
| --- | --- |
| `×3` | Repeats 3 times |
| `∞` | Loops |
| `~` | Morphs to another pattern |
| `d` | Has its own play direction |
| `g` | Grabs notes from another track |

## Fracture

Clips that share a pattern all change when it is edited. Press `F` to give
every clip a pattern of its own, so that each can be edited separately. The
song sounds the same afterward.

The first clip to play a pattern keeps it, and later clips play numbered
copies. A pattern `bass` used by three clips becomes `bass`, `bass-2` and
`bass-3`. `Ctrl+Z` undoes it.

## Details View

Press `D` to show each cell's generators and any settings changed from their
defaults, such as `scale:`, `direction: pendulum` or `density: 25→100`. A cell
with none says `stock`.

![Arrange's details view of mainstreet_hoedown, showing each clip's
generators](screenshots/arrange_details.svg)

To edit the generators of one cell, press `Tab` on it. The cell's box turns green.

| Key | What it does |
| --- | --- |
| `↑↓` | Chooses a line |
| `ENTER` | Opens the generator, scale, instrument or groove on that line |
| `ENTER` on `+` | Adds a generator to this cell |
| `Bksp` on a `generator:` line | Removes the generator from this cell only |
| `Tab` or `ESC` | Leaves the cell |
| `D` | Closes the details |

![Locked into a clip's details, a generator
picked](screenshots/arrange_details_locked.svg)

## Scene View

Press `W` on a scene's name to see all its notes on one piano roll, with each
track in its own color. Drums are at the bottom, and the chord on each beat is
named at the top. The generators and settings of each track are at the right.

Scene View opens with a purple border and shows the patterns as written.

![Scene View of the intro of edm_density, as
written](screenshots/scene_view.svg)

Press `W` again to see the notes as they play, after every generator, groove
and draw. The border is then blue. Random parts show one possible take.

| Key | What it does |
| --- | --- |
| Arrows | Move the cursor. The line under the roll names the notes there. |
| `PgUp`, `PgDn` | Move a bar |
| `-`, `=` | Make steps narrower or wider |
| `[`, `]` | Scroll the tracks at the right |
| `ESC` | Closes Scene View |

Chords are named with a Roman numeral in the scene's scale. A chord that leads
to another chord is numbered by that chord. In C major, D7 is V7/V and E7 is
V7/vi. A chord borrowed from the minor key has a flat where needed, such as iv
for Fm and ♭VII for Bb.

![Scene View of the same scene, as played](screenshots/scene_view_played.svg)
