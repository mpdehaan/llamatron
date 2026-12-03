# Song Wizard

The song wizard makes a whole song from a genre, a band, chords, tunes and a
form. The result is an ordinary song, and every note can be edited on Arrange
and in the pattern editor. The same choices make a different song each time.

The song wizard is coming back in a later version of llamatron. For now, `W` on
the main screen shows a message. This page describes the earlier wizard.

Nothing changes in the set until Apply. Undo removes the whole song.

## Wizard Layout

The tabs are Genre, Band, Composition, Form and Apply.

| Key | What it does |
| --- | --- |
| `Tab` | Moves between the tabs and the box below |
| `PgUp`, `PgDn` | Goes to the previous or next tab |
| Up, Down | Moves through a tab's parts, at the left of the box |
| `ENTER`, Right | Goes into the part's settings |
| `ESC`, Left | Goes back. From the list, `ESC` closes the wizard after asking. |
| `L` | Listens to the part, through FluidSynth |

A tab that needs a genre first is dim.

## Genre

Choose a genre and a subgenre. This sets a typical key, scale, tempo, meter,
band and form, and each can be changed. The panel shows the song's length.

Choosing another genre replaces those settings. The wizard asks first, and
lists what would be lost. Edited tunes are not lost.

![The song wizard's Genre panel](screenshots/wizard_genre.svg)

## Band

| Setting | What it does |
| --- | --- |
| Each player | Adds or removes the player |
| Sounds | The band's instrument sounds |
| Guitarists | One or two |
| Melody played by | Who plays the melody |
| Answered by | Who plays in the gaps between its lines |

![The song wizard's Band panel](screenshots/wizard_band.svg)

## Players

| Setting | What it does |
| --- | --- |
| Plays | The kind of part, such as a chiming arpeggio or strummed chords |
| Sound | The instrument |
| Comes in, Lays out | When the player joins and rests |
| Reacts | How much the player follows the rest of the band |
| Dynamics | How much the player follows the song's louds and softs |
| The gauges | How busy and varied the part is |
| Edit Player | Opens the player's [Musician](generators/MUSICIAN.md) generator. `Bksp` goes back to the genre's. The Electronic and Experimental genres do not have one. |

![The panel of one player, the rhythm guitar](screenshots/wizard_player.svg)

## Composition

### Chords

Choose a chord progression of the genre. Choose any to let the wizard decide.

![The song wizard's Chords panel](screenshots/wizard_chords.svg)

### Melody

These apply to every melody. By default, each uses the genre's value.

| Setting | What it does |
| --- | --- |
| Melody played by | Who plays the melodies |
| Busy | How many notes a line has |
| Range | How far it goes from its lowest note to its highest |
| Repeats | How much its lines repeat |
| Character | How it moves: by steps, in blues notes, by leaps, or as the genre does |
| Phrasing | Plays it in lines with a breath between, using the [Phrasing](generators/PHRASING.md) generator |

![The song wizard's Melody panel](screenshots/wizard_melody.svg)

### Melodies

This group contains Hook, then each kind of section with a melody, each solo,
and Intro. Open and close it with `←` and `→`.

### Hook

A hook is the short figure people remember. The main hook has the highest note
of the song's melodies. The picture shows the section's notes, with the hook's
bars framed.

| Setting | What it does |
| --- | --- |
| Sung in | The kind of section that has the hook |
| Hook bars | Which of its bars are the hook |
| Second hook | Adds a one-bar tag, the same each time |
| Tag sung in | Which section has the tag: the last line of the pre-chorus, a post-chorus or the outro |
| Edit Chorus Notes | Opens the section in the pattern editor |
| Regenerate | Writes another hook, after asking |
| Listen, Listen With Band | Plays the melody alone, or with everybody |
| New Second Hook | Writes another tag |

![The song wizard's Hook panel](screenshots/wizard_hooks.svg)

### Section Melodies

Each kind of section has a panel, such as Verse or Chorus.

| Setting | What it does |
| --- | --- |
| Height | High, middle or low, compared with the other melodies |
| Busy | How many notes, for this kind of section |
| Edit Notes | Opens the melody in the pattern editor. `Bksp` goes back to the wizard's notes. |
| Regenerate | Writes another melody, after asking |
| Listen, Listen With Band | Plays the melody alone, or with everybody |

The section that has the hook has Behavior and Placement in place of Height and
Busy.

| Behavior | What the hook does |
| --- | --- |
| chant | Stays on one note, with a strong rhythm |
| arch | Rises and comes back |
| leap and fall | Jumps up and walks down |
| call | Plays a short figure, waits, and repeats it |
| ladder | Climbs |

Its gauges go from 0 to 9. `Bksp` goes back to the genre's value. Only those
that affect the Behavior show.

| Gauge | At 0 | At 9 |
| --- | --- | --- |
| Catchiness | The answer is a plainer line | The answer repeats the figure, a note lower |
| Simplicity | Many short notes | Few long notes |
| Leap | The jump is a step | The jump is wide |
| Height | Low, close above the other melodies | At the top of the singer's range |
| Hold | The last note is short | The last note is long |
| Bounce | Every note on the beat | Notes off the beat |

| Placement | Where the hook is |
| --- | --- |
| first lines | The first three lines |
| last line | After three plainer lines |
| first and last | The first and last lines |

These gauges shape the other lines. Resolve and Call and answer show only when
they apply.

| Gauge | At 0 | At 9 |
| --- | --- | --- |
| Sameness | A plainer rhythm | The hook's rhythm |
| Space | A line runs to its end | A line ends in a long silence |
| Lift | Well under the hook | Just under the hook |
| Resolve | A line ends off the chord | A line ends on a note of the chord |
| Call and answer | A line that returns is new | A line that returns has the same notes and a settled ending |

![The panel of the chorus's melody](screenshots/wizard_section_melody.svg)

Each solo has a panel, such as Solo or Solo 2, with the same buttons.

An intro can have several parts, such as the drums alone and then the bass.
Starts with, on the Form tab, sets the parts. Add one with `A`, and delete one
with `Bksp` on its heading. `ENTER` on a heading shows its settings.

| Setting | What it does |
| --- | --- |
| Bars | How long the part is |
| Melody | Who plays the hook, before it is sung |
| Each player | Adds or removes the player |
| Fade in | Starts soft and grows to full loudness |
| Fade from | How loud the fade starts. The default is 0%. |
| Fade over | How many bars the fade takes. By default, it takes the whole part. |

The last section of a song has Fade out, Fade to and Fade over on its panel
under Form.

### Riffs

A riff is a figure of 1 or 2 bars that a player repeats in place of an
accompaniment. The panel lists them by player.

| Key | What it does |
| --- | --- |
| `A`, or `ENTER` on `+` | Writes a riff, after asking how |
| `ENTER` | Opens its notes in the pattern editor |
| `N` | Renames it |
| `C` | Copies it for another player |
| `R` | Writes other notes, after asking |
| `L` | Listens to it |
| `Bksp` | Deletes it, after asking |

![The song wizard's Riffs panel](screenshots/wizard_riffs.svg)

### Riff Assign

Choose which riffs each player can play. `A` on a player's heading adds another
player's riff, in the right octave. `Bksp` removes one from the player.

![The song wizard's Riff Assign panel](screenshots/wizard_riff_assign.svg)

### Section Players

Choose what each player plays in each kind of section: an accompaniment, the
melody or a riff. Only one player can have the melody.

![The song wizard's Section Players
panel](screenshots/wizard_section_players.svg)

## Form

| Setting | What it does |
| --- | --- |
| Starts with | The full band, the drums, one player, or players joining one at a time |
| Ends with | A held chord, slowing down, players leaving one at a time, or a repeat and fade |
| Form | The sections and their order |
| Song plan | How the song rises and falls. The list at the bottom shows the result. |
| Contrast | How different the loud and quiet sections are |

![The song wizard's Form panel](screenshots/wizard_form.svg)

## Sections

| Key | What it does |
| --- | --- |
| `I` | Inserts a section before this one |
| `A` | Adds a section at the end |
| `C` | Copies it |
| `Bksp` | Deletes it |
| `M` | Moves it |

Set each section's kind, bars and energy, and its tune, harmony, shape, players
and how it joins the next. More energy brings more players, fuller parts and
harder drumming.

![The panel of one section, the first verse](screenshots/wizard_section.svg)

## Apply

Check the summary, then press `ENTER` on the Apply button to make the song. It
opens on [Arrange](ARRANGE.md).

![The song wizard's Apply panel](screenshots/wizard_apply.svg)
