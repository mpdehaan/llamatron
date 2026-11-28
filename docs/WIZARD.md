# Song Wizard

The song wizard makes a whole song from a few choices: a genre, a band,
chords, tunes and a form, as a songwriter decides what kind of song it is, who
plays, what the chords are and which section follows which before anyone
plays a note. From those decisions the wizard writes the patterns, tracks,
scenes and clips a band of that genre would play, and the result is an
ordinary song of the set, every note editable on Arrange and in the pattern
editor.

The song wizard returns in a later version of llamatron; until then `W` on the
main screen says so, and this page describes the wizard as it was. Nothing in
the set changes until Apply, and undo then takes the whole song away. Each run
makes a different song from the same choices.

The wizard is in progress: its panels change from version to version, and
this page shows what each holds now. How to work through a song with the
wizard will get a page of its own.

## Wizard Layout

The wizard is a row of tabs, Genre, Band, Composition, Form and Apply, over a
box holding the tab chosen, with `< Back` and `Next >` buttons at its foot
opening the tab before and after; the Apply tab has its own Apply button,
after its summary. Tab goes between the row of tabs and the box, and `PgUp`
and `PgDn` choose the tab before or after. A tab with parts lists them at the
left of the box, its own settings first: Up and Down move through the list,
`ENTER` or Right moves into the settings of the part under the cursor, at the
right, and `ESC` or Left moves back. A tab waiting for the genre and subgenre
is dim and says so. `L` (listen) plays what the part under the cursor would
make, a tune, a hook, a player or a section, through FluidSynth. `ESC` outside
the settings closes the wizard, asking first.

## Genre

The Genre tab comes first, since every other tab starts from what the genre
usually does. Choosing a genre and then a subgenre fills in the key, scale,
tempo, meter, band and form that kind of song usually has. Each can then be
changed, and the panel shows how long the song will play.

Another genre brings another band and form, so choosing one after settings
were changed by hand first asks, in a Change Genre question that counts what
would be lost, such as band settings and new takes of tunes, and what is
kept: a tune whose notes were edited stays as written through any change of
genre.

![The song wizard's Genre panel](screenshots/wizard_genre.svg)

## Band

The Band panel chooses who is in the band. Each player is switched in or out,
Sounds chooses the band's set of instrument sounds, Guitarists one guitar or
two, Melody played by the player who carries the melody, and Answered by the
player who answers the tune in the gaps between its lines.

![The song wizard's Band panel](screenshots/wizard_band.svg)

## Players

Each player has a row in the Band tab's list. Plays chooses the kind of part,
such as a chiming arpeggio or strummed chords, and Sound the instrument. Comes
in and Lays out say when the player joins and rests, as a real player waits
for the second verse or drops out before a chorus. Reacts and Dynamics set how
much the player follows the rest of the band and the song's louds and softs,
and the gauges below set how busy and varied the part is.

Edit Player opens the player's [Musician](generators/MUSICIAN.md), the
generator that plays the part as a player of that instrument would in a band:
softer under the tune, an organ holding each chord, and differently in each
kind of section. Changes on the Musician's page are kept for the player, the
button then reading "Edit Player (your own)", and `Bksp` on the button gives
back the genre's Musician. Songs of the Electronic and Experimental genres
have no Musicians.

![The panel of one player, the rhythm guitar](screenshots/wizard_player.svg)

## Composition

Composition holds the panels of what the song is made of: its chords,
melodies, hooks, riffs and what each player plays in each kind of section.

### Chords

The Chords panel chooses the chord progression: one of the genre's by name,
or any, leaving the choice to the wizard when the song is made.

![The song wizard's Chords panel](screenshots/wizard_chords.svg)

### Melody

A song has several melodies: the verses share one, the choruses another, and
a bridge has its own. The Melody panel holds what they have in common. Melody
played by chooses the player who carries them. Busy chooses how many notes a
line holds, Range how far a melody travels from its lowest note to its
highest, and Repeats how much a section's lines repeat one another. Character
chooses how a melody moves: by steps, in the notes of the blues, by leaps, or
as the genre writes it. Each field starts at the genre's value, which its list
marks. A singer or horn player delivers a melody in lines, with a breath after
each and a rise toward the line's main note, and the Phrasing switch has the
melody's player do the same, through a [Phrasing](generators/PHRASING.md)
generator every clip of the melody runs.

![The song wizard's Melody panel](screenshots/wizard_melody.svg)

### Melodies

Melodies, under Composition, is a group that opens and closes with `←` and
`→`. It holds the Hook panel first, then a panel for each kind of section
that has a melody, a panel for each solo, and the Intro panel last.

### Hook

A hook is the few notes a listener goes away humming. The main hook is the
chorus's returning line, and its top note is the song's highest: every other
melody stays under it, so the chorus arrives as the song's high point. The
wizard writes a hook of two bars, a figure and an answer, and the Hook panel
holds the song's hooks under two headings.

Under Main Hook, Sung in names the kind of section that carries the hook and
Hook bars which of its bars are the hook. The hook is part of that section's
melody, so how it is written is on that section's panel, the Chorus panel in
most genres, under the heading Hook (Section Melodies, below).

Under Second Hook, the Second hook switch gives the song a short tag: one bar
of a few short notes, unlike the main hook and under its top, said the same
every time. Tag sung in chooses the section that sings it: the last line of
the pre-chorus, a post-chorus or the outro, as the form has them.

Edit Chorus Notes, named for the section that carries the hook, opens that
whole section in the pattern editor, since the hook's notes are its notes.
Regenerate writes another hook with the behavior and gauges as they stand,
after asking; Listen plays the melody's player alone in the section that
carries the hook under the cursor's heading, Listen With Band plays that
section with everybody, and New Second Hook draws another tag. The picture
under the fields shows the whole section's notes, the hook's bars framed.

![The song wizard's Hook panel](screenshots/wizard_hooks.svg)

### Section Melodies

Each kind of section with a melody has a panel under Hook, named for the kind,
such as Verse or Chorus. Height sets the melody high, middle or low against
the song's other melodies, since a chorus usually sits above its verse. Busy
gives the kind of section its own value in place of the song's. Each list
marks the value the genre or song already gives, and choosing it gives the
field back. Edit Notes opens the melody in the pattern editor for editing by
hand, and `Bksp` on Edit Notes gives edited notes back to the wizard.
Regenerate writes another melody for that kind of section after asking,
keeping nothing of the old. Listen plays the melody alone, as `L` (listen)
does, and Listen With Band plays the first section of the kind with
everybody. The line under the buttons says whether the notes are the wizard's
or edited by hand.

The kind of section that carries the hook, the chorus in most genres, is
written around it, and its panel has other fields in place of Height and Busy.
Under the heading Hook, Behavior chooses the hook's figure: "chant" stays on
one note and lives by its rhythm, "arch" rises to its top and comes back,
"leap and fall" jumps up and walks down, "call" says a short cell, waits and
says it again, and "ladder" climbs to its top. Under Behavior are its gauges,
each 0 to 9 and the genre's until moved; `Bksp` gives a moved gauge back:

| Gauge | At 0 | At 9 |
| --- | --- | --- |
| Catchiness | The answer is a plainer line of its own | The answer is the figure again, a note lower |
| Simplicity | Many short notes | Few long notes |
| Leap | The jump is a step | The jump is wide |
| Height | The hook sits low, close over the other melodies | The hook sits at the top of the singer's range |
| Hold | The last note is short | The last note is held |
| Bounce | Every note on the beat | Notes off the beat |

A behavior shows only the gauges that change its hook: a chant has no Leap,
and a ladder's Leap is the size of each rung.

Placement chooses where the hook sits among the four lines: "first lines"
says the hook three times and closes, "last line" leads to it with three
plainer lines, and "first and last" opens and closes the chorus with it. The
gauges under Placement shape the lines that are not the hook, each 0 to 9 and
the genre's until moved:

| Gauge | At 0 | At 9 |
| --- | --- | --- |
| Sameness | The lines have a plainer rhythm of their own | The lines take the hook's rhythm |
| Space | A line runs to its end | A line ends in a long silence |
| Lift | The lines sit well under the hook | The lines sit just under the hook |
| Resolve | A line ends off the chord, left open | A line ends on a note of the chord |
| Call and answer | A line that returns is written anew | A line that returns keeps its notes and settles its ending |

A line leading into the hook always ends open, and the section's last line
always ends on a note of the home chord, so Resolve shows only where another
line's ending is free, and Call and answer only where a line returns.

![The panel of the chorus's melody](screenshots/wizard_section_melody.svg)

Each solo has a panel, named Solo, Solo 2 and so on in the order the song
plays them, since no two solos are alike. The panel names the soloist and the
section that holds the solo. Edit Notes opens its notes in the pattern
editor, Regenerate writes another for that solo after asking, Listen plays the
soloist alone, and Listen With Band plays the solo with everybody.

The Intro panel comes last, since an intro's melody is made from the hook. An
intro may be one part or several, as a band starts with the drums alone, then
adds the bass, then the guitar. Starts with chooses how the song starts, which
makes the parts, and each part's heading says its bars, who plays and who
plays its melody. `ENTER` on a heading opens the part's fields: Bars, Melody,
which chooses a player to play the hook in that part before anybody sings it,
Fade in, and a switch for each player. `Bksp` on a heading deletes the part
after asking, and Add Part, or `A` (add), adds one at the end. The buttons act
on the part the cursor was last in, which the line under them names: Edit
Notes opens that part's melody in the pattern editor, Listen plays the
melody's player alone, and Listen With Band plays the part with everybody.
Where the part has no melody, the line says to choose a player in Melody.

A part with Fade in on starts soft and grows to full loudness. Fade from is
the percentage of each note's velocity the fade starts at, 0% until changed,
and Fade over the number of bars it takes, the whole part until changed. A
section that closes the song has Fade out, Fade to and Fade over on its own
panel under Form: the fade takes the section's last bars, the whole section
until Fade over is changed, and runs to its end. No other section fades.

### Riffs

A riff is a figure of 1 or 2 bars a player repeats in place of the
accompaniment, as a guitar and a bass play one under a verse. The Riffs panel
lists the song's riffs under a heading for each player a riff can be written
for, with each riff's bars and the kinds of section that use it. `A` (add) on
a heading, or `ENTER` on its `+` row, opens the New Riff dialog, which asks
the riff's bars, whether it is notes or notes and chords, whether it follows
the chords, and what fills the gaps between the accents, then writes it. On a
riff, `ENTER` opens its notes in the pattern editor, `N` (rename) names it,
`C` (copy) copies it for a player, in that player's octave, `R` (regenerate)
writes other notes after asking, `L` (listen) plays it alone, and `Bksp`
(delete) deletes it after saying where it is used. A riff exists once written,
whether or not anybody plays it, and a genre built on a riff arrives with it
written.

![The song wizard's Riffs panel](screenshots/wizard_riffs.svg)

### Riff Assign

The Riff Assign panel chooses the riffs each player knows: those written for
the player, and any written for another that `A` (add) on the player's heading
gives, played in the player's own octave. `Bksp` (delete) on a riff takes it
from the player and leaves it in the song.

![The song wizard's Riff Assign panel](screenshots/wizard_riff_assign.svg)

### Section Players

The Section Players panel chooses what each player plays in each kind of
section. Under each kind's heading, each player with a choice there has a
field: accompaniment, the part the genre writes; melody, for a player who can
carry it; or a riff the player knows. A player given the melody takes it from
whoever had it in that kind of section.

![The song wizard's Section Players
panel](screenshots/wizard_section_players.svg)

## Form

The Form panel chooses the song's sections and their order. Starts with and
Ends with come first, as a band settles how to get into and out of a song
before arranging the middle: a song can start with the full band, the drums
or one player alone, or in layers, a player joining with each section, and
can end on a held chord, slow down, strip down a player at a time, or repeat
and fade. Choosing another form keeps how the song starts and ends. Song plan
gives every section a place in a rise and fall across the song, and Contrast
sets how far the loud sections stand from the quiet ones. The list at the
bottom says what the plan gives each section.

![The song wizard's Form panel](screenshots/wizard_form.svg)

## Sections

Each section has a row in the Form tab's list. On a section, `I` (insert)
adds a section before it, `A` (add) one at the end, `C` (copy) copies it,
`Bksp` (delete) removes it and `M` (move) carries it elsewhere. The section's
settings choose its kind, bars and energy, and its headings open its tune,
harmony, shape, how it joins the next section, and who plays in it.

A section with more energy is lifted several ways at once: more players come
in, parts grow fuller and the drummer plays harder. So that it doesn't arrive
too loud, a player whose part grows much denser plays each note a little
softer, as a guitarist strumming full chords hits each string less hard; a
player who comes in, and whoever carries the melody, are left alone. A section
that builds, such as a pre-chorus, ends its climb at the loudness of the
section it leads to.

![The panel of one section, the first verse](screenshots/wizard_section.svg)

## Apply

The Apply panel sums up the song's genre, key, tempo, form and length, and
`ENTER` on the Apply button makes the song and shows it on
[Arrange](ARRANGE.md).

![The song wizard's Apply panel](screenshots/wizard_apply.svg)
